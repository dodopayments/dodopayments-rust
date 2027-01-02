use std::fmt;

use reqwest::header::HeaderMap;
use reqwest::StatusCode;
use serde_json::{Map, Value};
use thiserror::Error;

/// Convenience alias for results returned by this SDK.
pub type Result<T> = std::result::Result<T, Error>;

/// Errors returned by the SDK client.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum Error {
    /// The request failed, or its response did not arrive.
    #[error("HTTP request failed: {0}")]
    Http(#[from] reqwest::Error),

    #[error("failed to (de)serialize JSON: {0}")]
    Json(#[from] serde_json::Error),

    /// The API returned a status that is not a success.
    #[error("API returned status {status}{}: {message}", .code.as_ref().map(|code| format!(" ({code})")).unwrap_or_default())]
    #[non_exhaustive]
    Api {
        status: u16,
        /// The `code` of the response, for example `NOT_FOUND`, or `None` if it has none.
        code: Option<String>,
        /// The `message` of the response, or its body if it has none.
        message: String,
        headers: Box<HeaderMap>,
        /// The body of the response as it arrived.
        body: String,
    },

    /// The API returned a success response that does not fit its model.
    #[error(transparent)]
    Decode(#[from] DecodeError),

    #[error("configuration error: {0}")]
    Config(String),

    /// The signature, the timestamp or a header of a webhook is not valid.
    #[error("the webhook is not valid: {0}")]
    Webhook(String),

    #[error("missing required path parameter `{param}` for operation `{operation}`")]
    MissingPathParam {
        operation: &'static str,
        param: &'static str,
    },

    #[error("missing required body for operation `{operation}`")]
    MissingBody { operation: &'static str },
}

impl Error {
    /// The error of an API response.
    pub(crate) fn api(status: StatusCode, headers: &HeaderMap, body: String) -> Self {
        let fields: Map<String, Value> = serde_json::from_str(&body).unwrap_or_default();
        let text = |name: &str| fields.get(name)?.as_str().map(str::to_string);
        Self::Api {
            status: status.as_u16(),
            code: text("code"),
            message: text("message").unwrap_or_else(|| body.clone()),
            headers: Box::new(headers.clone()),
            body,
        }
    }
}

/// A success response that does not fit its model. The body can contain a secret, so the debug
/// output does not show it.
#[derive(Error)]
#[error("the API response does not fit its model: {source}")]
pub struct DecodeError {
    source: serde_json::Error,
    body: String,
}

impl DecodeError {
    pub(crate) fn new(source: serde_json::Error, body: &[u8]) -> Self {
        Self {
            source,
            body: String::from_utf8_lossy(body).into_owned(),
        }
    }

    /// The body of the response.
    pub fn body(&self) -> &str {
        &self.body
    }
}

impl fmt::Debug for DecodeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("DecodeError")
            .field("source", &self.source)
            .finish_non_exhaustive()
    }
}
