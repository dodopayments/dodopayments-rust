use std::fmt;
use std::time::{Duration, Instant, SystemTime};

use super::rfc3339::parse_rfc3339;
use super::sources::env_value;
use super::{redact, SubjectTokenSource, WorkloadIdentity};
use crate::client::Client;
use crate::error::{Error, Result};

const GRANT_TYPE: &str = "urn:ietf:params:oauth:grant-type:token-exchange";
const SUBJECT_TOKEN_TYPE: &str = "urn:ietf:params:oauth:token-type:jwt";
/// The client gets a new access token when this much time or less remains.
const REFRESH_MARGIN: Duration = Duration::from_secs(300);

#[derive(serde::Serialize)]
struct ExchangeRequest<'a> {
    grant_type: &'a str,
    subject_token_type: &'a str,
    subject_token: &'a str,
    identity_provider_id: &'a str,
}

#[derive(serde::Deserialize)]
struct ExchangeResponse {
    access_token: String,
    expires_in: Option<u64>,
    expires_at: Option<String>,
}

#[derive(serde::Deserialize)]
struct OAuthError {
    error: String,
    error_description: Option<String>,
}

struct CachedToken {
    access_token: String,
    refresh_at: Instant,
}

impl CachedToken {
    fn is_fresh(&self) -> bool {
        Instant::now() < self.refresh_at
    }
}

/// The access token cache of one client and its clones.
pub(crate) struct TokenCache {
    identity_provider_id: String,
    provider: SubjectTokenSource,
    // A tokio mutex holds concurrent requests while one exchange runs.
    token: tokio::sync::Mutex<Option<CachedToken>>,
}

impl fmt::Debug for TokenCache {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("TokenCache")
            .field("identity_provider_id", &self.identity_provider_id)
            .field("provider", &self.provider)
            .finish_non_exhaustive()
    }
}

impl TokenCache {
    pub(crate) fn new(workload_identity: &WorkloadIdentity) -> Result<Self> {
        let identity_provider_id = workload_identity
            .identity_provider_id
            .clone()
            .filter(|value| !value.is_empty())
            .or_else(|| env_value(crate::IDENTITY_PROVIDER_ID_ENV))
            .ok_or_else(|| {
                Error::Config(format!(
                    "missing identity provider ID: set it on WorkloadIdentity or in the {} environment variable",
                    crate::IDENTITY_PROVIDER_ID_ENV
                ))
            })?;
        Ok(Self {
            identity_provider_id,
            provider: workload_identity.provider.clone(),
            token: tokio::sync::Mutex::new(None),
        })
    }

    pub(crate) async fn access_token(&self, client: &Client) -> Result<String> {
        let mut slot = self.token.lock().await;
        if let Some(cached) = slot.as_ref().filter(|cached| cached.is_fresh()) {
            return Ok(cached.access_token.clone());
        }
        let fresh = self.exchange(client).await?;
        let access_token = fresh.access_token.clone();
        *slot = Some(fresh);
        Ok(access_token)
    }

    /// Gets a new token after the API refused `rejected`, unless a concurrent request already did.
    pub(crate) async fn refresh_after_unauthorized(
        &self,
        client: &Client,
        rejected: &str,
    ) -> Result<String> {
        let mut slot = self.token.lock().await;
        if let Some(cached) = slot
            .as_ref()
            .filter(|cached| cached.access_token != rejected && cached.is_fresh())
        {
            return Ok(cached.access_token.clone());
        }
        *slot = None;
        let fresh = self.exchange(client).await?;
        let access_token = fresh.access_token.clone();
        *slot = Some(fresh);
        Ok(access_token)
    }

    /// Keeps the token when the revoke fails, so that the caller can revoke it again.
    pub(crate) async fn revoke(&self, client: &Client) -> Result<()> {
        let mut slot = self.token.lock().await;
        let Some(cached) = slot.as_ref() else {
            return Ok(());
        };
        let request = client
            .token_request(crate::WORKLOAD_IDENTITY_REVOKE_PATH)
            .bearer_auth(&cached.access_token);
        let result = client
            .send_token_request(request, |response| async {
                if response.status().is_success() {
                    return Ok(Ok(()));
                }
                Ok(Err(
                    token_endpoint_error(response, &cached.access_token).await
                ))
            })
            .await?;
        // After a 401 the token is not valid, so there is nothing to revoke again.
        if matches!(result, Ok(()) | Err(Error::Api { status: 401, .. })) {
            *slot = None;
        }
        result
    }

    async fn exchange(&self, client: &Client) -> Result<CachedToken> {
        let context = client.subject_token_context();
        let subject_token = self.provider.subject_token(context).await?;
        let request = client
            .token_request(crate::WORKLOAD_IDENTITY_TOKEN_PATH)
            .json(&ExchangeRequest {
                grant_type: GRANT_TYPE,
                subject_token_type: SUBJECT_TOKEN_TYPE,
                subject_token: &subject_token,
                identity_provider_id: &self.identity_provider_id,
            });
        let body = client
            .send_token_request(request, |response| async {
                if !response.status().is_success() {
                    return Ok(Err(token_endpoint_error(response, &subject_token).await));
                }
                // The body contains the token, so the error does not hold it.
                let body = response.bytes().await?;
                Ok(serde_json::from_slice::<ExchangeResponse>(&body).map_err(Error::from))
            })
            .await??;
        let lifetime = body
            .expires_at
            .as_deref()
            .and_then(parse_rfc3339)
            .map(|expires_at| {
                expires_at
                    .duration_since(SystemTime::now())
                    .unwrap_or(Duration::ZERO)
            })
            .or(body.expires_in.map(Duration::from_secs))
            .unwrap_or(Duration::ZERO);
        Ok(CachedToken {
            access_token: body.access_token,
            refresh_at: Instant::now()
                .checked_add(lifetime.saturating_sub(REFRESH_MARGIN))
                .unwrap_or_else(Instant::now),
        })
    }
}

/// Converts an RFC 6749 error response to [`Error::Api`] with `error: error_description`.
/// The message does not show `token`, also when the response repeats it.
async fn token_endpoint_error(response: reqwest::Response, token: &str) -> Error {
    let status = response.status().as_u16();
    let headers = Box::new(response.headers().clone());
    let body = redact(&response.text().await.unwrap_or_default(), token);
    let message = match serde_json::from_str::<OAuthError>(&body) {
        Ok(OAuthError {
            error,
            error_description: Some(description),
        }) => format!("{error}: {description}"),
        Ok(OAuthError { error, .. }) => error,
        Err(_) => body.clone(),
    };
    Error::Api {
        status,
        code: None,
        message,
        headers,
        body,
    }
}
