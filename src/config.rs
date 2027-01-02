use std::fmt;
use std::time::Duration;

use crate::redaction::hide_password;
use crate::workload_identity::WorkloadIdentity;

/// Connection settings for the [`crate::Client`].
#[derive(Clone)]
#[non_exhaustive]
pub struct ClientConfig {
    pub base_url: String,
    pub api_key: Option<String>,
    /// Exchange a workload OIDC token for an access token. Do not set together with `api_key`.
    pub workload_identity: Option<WorkloadIdentity>,
    pub timeout: Duration,
    pub max_retries: u32,
    /// Sends the requests. `None` gives a client with the TLS feature of this crate.
    pub http_client: Option<reqwest::Client>,
}

impl fmt::Debug for ClientConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Self {
            base_url,
            api_key,
            workload_identity,
            timeout,
            max_retries,
            http_client,
        } = self;
        f.debug_struct("ClientConfig")
            .field("base_url", &hide_password(base_url))
            .field("api_key", &api_key.as_ref().map(|_| "[REDACTED]"))
            .field("workload_identity", workload_identity)
            .field("timeout", timeout)
            .field("max_retries", max_retries)
            // Its own debug output shows its default headers, which can contain a secret.
            .field("http_client", &http_client.as_ref().map(|_| "custom"))
            .finish()
    }
}

impl ClientConfig {
    pub fn new(base_url: impl Into<String>) -> Self {
        Self {
            base_url: base_url.into(),
            api_key: None,
            workload_identity: None,
            timeout: crate::DEFAULT_TIMEOUT,
            max_retries: 2,
            http_client: None,
        }
    }

    pub fn from_environment(environment: crate::Environment) -> Self {
        Self::new(environment.base_url())
    }

    /// Reads the API key from the environment. If the API key is not set and the identity
    /// provider ID is set, uses workload identity with the detected subject token source.
    pub fn from_env() -> crate::error::Result<Self> {
        let base_url =
            env_value(crate::BASE_URL_ENV).unwrap_or_else(|| crate::DEFAULT_BASE_URL.to_string());
        if let Some(api_key) = env_value(crate::API_KEY_ENV) {
            return Ok(Self::new(base_url).with_api_key(api_key));
        }
        if env_value(crate::IDENTITY_PROVIDER_ID_ENV).is_none() {
            return Err(crate::error::Error::Config(format!(
                "missing {} environment variable",
                crate::API_KEY_ENV
            )));
        }
        let source = crate::workload_identity::auto().ok_or_else(|| {
            crate::error::Error::Config(format!(
                "{} is set, but no identity token was found for GitHub Actions, Terraform Cloud or \
                 Kubernetes: set {}, or choose a source with ClientConfig::with_workload_identity",
                crate::IDENTITY_PROVIDER_ID_ENV,
                crate::IDENTITY_TOKEN_FILE_ENV
            ))
        })?;
        Ok(Self::new(base_url).with_workload_identity(WorkloadIdentity::new(source)))
    }

    pub fn with_api_key(mut self, api_key: impl Into<String>) -> Self {
        self.api_key = Some(api_key.into());
        self
    }

    pub fn with_workload_identity(mut self, workload_identity: WorkloadIdentity) -> Self {
        self.workload_identity = Some(workload_identity);
        self
    }

    pub fn with_environment(mut self, environment: crate::Environment) -> Self {
        self.base_url = environment.base_url().to_string();
        self
    }

    pub fn with_timeout(mut self, timeout: Duration) -> Self {
        self.timeout = timeout;
        self
    }

    pub fn with_max_retries(mut self, max_retries: u32) -> Self {
        self.max_retries = max_retries;
        self
    }

    /// Sends the requests with your own client, for example to trust the certificate of a proxy. The
    /// `timeout` of this config applies to each request, in place of the timeout of `http_client`.
    pub fn with_http_client(mut self, http_client: reqwest::Client) -> Self {
        self.http_client = Some(http_client);
        self
    }
}

/// The value of an environment variable. An empty variable counts as not set.
pub(crate) fn env_value(name: &str) -> Option<String> {
    std::env::var(name).ok().filter(|value| !value.is_empty())
}
