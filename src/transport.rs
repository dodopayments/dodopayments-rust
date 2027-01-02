use std::error::Error as _;
use std::future::Future;

use reqwest::{RequestBuilder, Response};

use crate::error::{Error, Result};
use crate::retry::{retry_delay, should_retry};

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
                Err(error) if can_retry && is_lost(&error) => retry_delay(None, attempt),
                result => return Ok(result?),
            },
            Err(_) if can_retry => retry_delay(None, attempt),
            Err(error) => return Err(error.into()),
        };
        tokio::time::sleep(delay).await;
        attempt += 1;
    }
}

/// Whether `error` means that the response did not arrive. A response that arrived but does not fit
/// the model has a `serde_json` error as its cause.
fn is_lost(error: &reqwest::Error) -> bool {
    let mut cause = error.source();
    while let Some(error) = cause {
        if error.is::<serde_json::Error>() {
            return false;
        }
        cause = error.source();
    }
    true
}

/// Reads the JSON body of a success response.
pub(crate) async fn json<T: serde::de::DeserializeOwned>(
    response: Response,
) -> reqwest::Result<Result<T>> {
    match check_status(response).await {
        Ok(response) => response.json().await.map(Ok),
        Err(error) => Ok(Err(error)),
    }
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
    Err(Error::Api {
        status: status.as_u16(),
        message: response.text().await.unwrap_or_default(),
    })
}

/// Adds a new idempotency key to a request that is not a GET, unless the caller set one.
pub(crate) fn with_idempotency_key(builder: RequestBuilder) -> Result<RequestBuilder> {
    let Some(header) = crate::IDEMPOTENCY_HEADER else {
        return Ok(builder);
    };
    let (http, request) = builder.build_split();
    let request = request?;
    let headers = request.headers();
    // The API also reads `Idempotency-Key`, and that header wins.
    let has_key = headers.contains_key(header) || headers.contains_key("idempotency-key");
    let needs_key = request.method() != reqwest::Method::GET && !has_key;
    let builder = RequestBuilder::from_parts(http, request);
    if !needs_key {
        return Ok(builder);
    }
    let key = format!("stainless-rust-retry-{:032x}", rand::random::<u128>());
    Ok(builder.header(header, key))
}
