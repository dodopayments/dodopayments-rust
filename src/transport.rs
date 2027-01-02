use std::future::Future;

use reqwest::{RequestBuilder, Response};

use crate::config::ClientConfig;
use crate::error::{DecodeError, Error, Result};
use crate::retry::{retry_delay, should_retry};

/// The HTTP client of the config, or a new one with the TLS feature of this crate. The TLS library is
/// set here, because another crate can turn on the other one in `reqwest`.
pub(crate) fn http_client(config: &ClientConfig) -> Result<reqwest::Client> {
    if let Some(http) = &config.http_client {
        return Ok(http.clone());
    }
    let builder = reqwest::Client::builder().timeout(config.timeout);
    #[cfg(feature = "rustls")]
    let builder = builder.tls_backend_rustls();
    #[cfg(all(feature = "native-tls", not(feature = "rustls")))]
    let builder = builder.tls_backend_native();
    Ok(builder.build()?)
}

/// Sends a request and reads its response with `read`. Each attempt covers both, so a response that
/// is lost while `read` runs is requested again.
pub(crate) async fn send<T, F, Fut>(builder: RequestBuilder, max_retries: u32, read: F) -> Result<T>
where
    F: Fn(Response) -> Fut,
    Fut: Future<Output = reqwest::Result<T>>,
{
    let mut attempt: u32 = 0;
    loop {
        // A non-replayable body cannot be retried, so send the original once.
        let Some(attempt_builder) = builder.try_clone() else {
            return Ok(read(builder.send().await?).await?);
        };
        let request = attempt_builder.header("x-stainless-retry-count", attempt.to_string());
        let can_retry = attempt < max_retries;
        let delay = match request.send().await {
            Ok(response)
                if can_retry && should_retry(response.status().as_u16(), response.headers()) =>
            {
                retry_delay(Some(response.headers()), attempt)
            }
            Ok(response) => match read(response).await {
                Err(_) if can_retry => retry_delay(None, attempt),
                result => return Ok(result?),
            },
            Err(_) if can_retry => retry_delay(None, attempt),
            Err(error) => return Err(error.into()),
        };
        tokio::time::sleep(delay).await;
        attempt += 1;
    }
}

/// Reads the JSON body of a success response.
pub(crate) async fn json<T: serde::de::DeserializeOwned>(
    response: Response,
) -> reqwest::Result<Result<T>> {
    Ok(match bytes(response).await? {
        Ok(body) => {
            serde_json::from_slice(&body).map_err(|source| DecodeError::new(source, &body).into())
        }
        Err(error) => Err(error),
    })
}

/// Reads the body of a success response as it is.
pub(crate) async fn bytes(response: Response) -> reqwest::Result<Result<Vec<u8>>> {
    match check_status(response).await {
        Ok(response) => Ok(Ok(response.bytes().await?.to_vec())),
        Err(error) => Ok(Err(error)),
    }
}

/// Accepts a success response without its body.
pub(crate) async fn empty(response: Response) -> reqwest::Result<Result<()>> {
    Ok(check_status(response).await.map(|_| ()))
}

/// Converts a response that is not a success to [`Error::Api`].
pub(crate) async fn check_status(response: Response) -> Result<Response> {
    let status = response.status();
    if status.is_success() {
        return Ok(response);
    }
    let headers = response.headers().clone();
    let body = response.text().await.unwrap_or_default();
    Err(Error::api(status, &headers, body))
}

/// Adds a new idempotency key to a request that is not a GET, unless the caller set one.
pub(crate) fn with_idempotency_key(builder: RequestBuilder) -> Result<RequestBuilder> {
    let Some(header) = crate::IDEMPOTENCY_HEADER else {
        return Ok(builder);
    };
    let (http, request) = builder.build_split();
    let request = request?;
    let headers = request.headers();
    // Most endpoints also read `X-Idempotency-Key`, so a caller can have set that one.
    let has_key = headers.contains_key(header) || headers.contains_key("x-idempotency-key");
    let needs_key = request.method() != reqwest::Method::GET && !has_key;
    let builder = RequestBuilder::from_parts(http, request);
    if !needs_key {
        return Ok(builder);
    }
    let key = format!("stainless-rust-retry-{:032x}", rand::random::<u128>());
    Ok(builder.header(header, key))
}
