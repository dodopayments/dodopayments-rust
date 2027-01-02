//! Workload identity federation.
//!
//! The client exchanges a short-lived OIDC token from the platform that runs your code
//! (GitHub Actions, GitLab CI, Terraform Cloud, GCP, Vercel, Kubernetes, AWS) for an access
//! token, and refreshes it before it expires. The client never logs either token.

mod rfc3339;
mod sources;
mod token_cache;

use std::fmt;
use std::future::Future;
use std::sync::Arc;
use std::time::Duration;

use futures::future::BoxFuture;

use crate::error::Result;

pub use sources::{
    auto, aws, file, gcp, github_actions, gitlab, kubernetes, static_token, terraform_cloud,
    vercel, vercel_with_audience,
};
pub(crate) use token_cache::TokenCache;

/// Workload identity settings for [`crate::ClientConfig::with_workload_identity`].
#[derive(Clone, Debug)]
pub struct WorkloadIdentity {
    identity_provider_id: Option<String>,
    provider: SubjectTokenSource,
}

impl WorkloadIdentity {
    /// Uses `provider` for the subject token. The identity provider ID comes from the
    /// `DODO_PAYMENTS_IDENTITY_PROVIDER_ID` environment variable unless you set it.
    pub fn new(provider: SubjectTokenSource) -> Self {
        Self {
            identity_provider_id: None,
            provider,
        }
    }

    pub fn with_identity_provider_id(mut self, identity_provider_id: impl Into<String>) -> Self {
        self.identity_provider_id = Some(identity_provider_id.into());
        self
    }
}

/// The data that a subject token source gets for each exchange.
#[derive(Clone)]
pub struct SubjectTokenContext {
    pub(crate) base_url: String,
    pub(crate) http: reqwest::Client,
    pub(crate) timeout: Duration,
}

impl SubjectTokenContext {
    pub fn base_url(&self) -> &str {
        &self.base_url
    }

    /// The HTTP client of the SDK client. If you set your own, it has only the timeout that you gave it.
    pub fn http_client(&self) -> &reqwest::Client {
        &self.http
    }

    /// The origin of the base URL, for example `https://live.dodopayments.com`.
    pub fn default_audience(&self) -> String {
        reqwest::Url::parse(&self.base_url)
            .map(|url| url.origin().ascii_serialization())
            .unwrap_or_else(|_| self.base_url.trim_end_matches('/').to_string())
    }
}

/// Gives the subject token (a JWT) for one exchange.
pub trait SubjectTokenProvider: Send + Sync {
    fn subject_token(&self, context: SubjectTokenContext) -> BoxFuture<'_, Result<String>>;
}

struct FnProvider<F>(F);

impl<F, Fut> SubjectTokenProvider for FnProvider<F>
where
    F: Fn(SubjectTokenContext) -> Fut + Send + Sync,
    Fut: Future<Output = Result<String>> + Send + 'static,
{
    fn subject_token(&self, context: SubjectTokenContext) -> BoxFuture<'_, Result<String>> {
        Box::pin((self.0)(context))
    }
}

/// A shared subject token source. Make one with the functions in this module.
#[derive(Clone)]
pub struct SubjectTokenSource {
    kind: &'static str,
    provider: Arc<dyn SubjectTokenProvider>,
}

impl SubjectTokenSource {
    pub fn new(provider: impl SubjectTokenProvider + 'static) -> Self {
        Self {
            kind: "custom",
            provider: Arc::new(provider),
        }
    }

    /// Calls `f` for each exchange.
    pub fn from_fn<F, Fut>(f: F) -> Self
    where
        F: Fn() -> Fut + Send + Sync + 'static,
        Fut: Future<Output = Result<String>> + Send + 'static,
    {
        Self::with_context("custom", move |_| f())
    }

    fn with_context<F, Fut>(kind: &'static str, f: F) -> Self
    where
        F: Fn(SubjectTokenContext) -> Fut + Send + Sync + 'static,
        Fut: Future<Output = Result<String>> + Send + 'static,
    {
        Self {
            kind,
            provider: Arc::new(FnProvider(f)),
        }
    }

    async fn subject_token(&self, context: SubjectTokenContext) -> Result<String> {
        self.provider.subject_token(context).await
    }
}

impl fmt::Debug for SubjectTokenSource {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SubjectTokenSource")
            .field("kind", &self.kind)
            .finish()
    }
}

fn redact(text: &str, secret: &str) -> String {
    if secret.is_empty() {
        return text.to_string();
    }
    text.replace(secret, "[redacted]")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_audience_is_the_base_url_origin() {
        let context = SubjectTokenContext {
            base_url: "https://test.dodopayments.com/".to_string(),
            http: reqwest::Client::new(),
            timeout: Duration::from_secs(1),
        };
        assert_eq!(context.default_audience(), "https://test.dodopayments.com");
    }
}
