use std::future::Future;
use std::sync::Arc;

use crate::config::ClientConfig;
use crate::error::{Error, Result};
use crate::transport;
use crate::workload_identity::TokenCache;

/// The top-level API client. Resource methods are generated onto this type.
#[derive(Clone, Debug)]
pub struct Client {
    config: ClientConfig,
    http: reqwest::Client,
    workload_identity: Option<Arc<TokenCache>>,
}

impl Client {
    pub fn new(config: ClientConfig) -> Result<Self> {
        if config.api_key.is_some() && config.workload_identity.is_some() {
            return Err(Error::Config(
                "set api_key or workload_identity, not both".to_string(),
            ));
        }
        let http = reqwest::Client::builder().timeout(config.timeout).build()?;
        let workload_identity = config
            .workload_identity
            .as_ref()
            .map(TokenCache::new)
            .transpose()?
            .map(Arc::new);
        Ok(Self {
            config,
            http,
            workload_identity,
        })
    }

    pub fn from_env() -> Result<Self> {
        Self::new(ClientConfig::from_env()?)
    }

    pub fn base_url(&self) -> &str {
        &self.config.base_url
    }

    /// Low-level escape hatch: build a request to an arbitrary path with auth applied.
    /// With workload identity, send the request with [`Client::send`] to add the access token.
    pub fn request(&self, method: reqwest::Method, path: &str) -> reqwest::RequestBuilder {
        let req = self.http.request(method, self.url(path));
        match &self.config.api_key {
            Some(api_key) => req.bearer_auth(api_key),
            None => req,
        }
    }

    /// Sends a request from [`Client::request`] with the retry policy and the
    /// workload identity access token.
    pub async fn send(&self, req: reqwest::RequestBuilder) -> Result<reqwest::Response> {
        self.call(req, |response| std::future::ready(Ok(response)))
            .await
    }

    /// Revokes the cached workload identity access token and clears the cache.
    /// Does nothing if no token is cached.
    pub async fn revoke_workload_identity(&self) -> Result<()> {
        match &self.workload_identity {
            Some(cache) => cache.revoke(self).await,
            None => Ok(()),
        }
    }

    pub(crate) fn url(&self, path: &str) -> String {
        format!(
            "{}/{}",
            self.config.base_url.trim_end_matches('/'),
            path.trim_start_matches('/')
        )
    }

    pub(crate) fn http_client(&self) -> &reqwest::Client {
        &self.http
    }

    /// Sends a token endpoint request with the retry policy of each other request.
    pub(crate) async fn send_token_request<T, F, Fut>(
        &self,
        req: reqwest::RequestBuilder,
        read: F,
    ) -> Result<T>
    where
        F: Fn(reqwest::Response) -> Fut,
        Fut: Future<Output = reqwest::Result<T>>,
    {
        transport::send(req, self.config.max_retries, read).await
    }

    pub(crate) async fn handle_response<T: serde::de::DeserializeOwned>(
        &self,
        req: reqwest::RequestBuilder,
    ) -> Result<T> {
        self.call(req, transport::json).await?
    }

    pub(crate) async fn handle_empty(&self, req: reqwest::RequestBuilder) -> Result<()> {
        self.call(req, transport::empty).await?
    }

    pub(crate) async fn handle_bytes(&self, req: reqwest::RequestBuilder) -> Result<Vec<u8>> {
        self.call(req, transport::bytes).await?
    }

    /// Sends `req` with the retry policy and one idempotency key for all attempts.
    async fn call<T, F, Fut>(&self, req: reqwest::RequestBuilder, read: F) -> Result<T>
    where
        F: Fn(reqwest::Response) -> Fut,
        Fut: Future<Output = reqwest::Result<T>>,
    {
        let req = transport::with_idempotency_key(req)?;
        let max_retries = self.config.max_retries;
        let Some(cache) = &self.workload_identity else {
            return transport::send(req, max_retries, read).await;
        };
        let access_token = cache.access_token(self).await?;
        let Some(replay) = req.try_clone() else {
            return transport::send(req.bearer_auth(access_token), max_retries, read).await;
        };
        let read = &read;
        let first = transport::send(
            req.bearer_auth(&access_token),
            max_retries,
            |response| async {
                if response.status() == reqwest::StatusCode::UNAUTHORIZED {
                    return Ok(None);
                }
                read(response).await.map(Some)
            },
        );
        if let Some(value) = first.await? {
            return Ok(value);
        }
        let access_token = cache
            .refresh_after_unauthorized(self, &access_token)
            .await?;
        transport::send(replay.bearer_auth(access_token), max_retries, read).await
    }
}
