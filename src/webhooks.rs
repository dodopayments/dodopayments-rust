use std::time::{SystemTime, UNIX_EPOCH};

use base64::engine::general_purpose::STANDARD;
use base64::Engine as _;
use ring::hmac;

use crate::config::env_value;
use crate::error::{Error, Result};

/// How far the timestamp of a webhook can be from the clock, in both directions.
const TOLERANCE_SECONDS: u64 = 5 * 60;

/// Checks a webhook against the Standard Webhooks specification, <https://www.standardwebhooks.com>.
pub(crate) fn verify<N: AsRef<str>, V: AsRef<[u8]>>(
    payload: &[u8],
    headers: impl IntoIterator<Item = (N, V)>,
    key: Option<&str>,
) -> Result<()> {
    let key = signing_key(key)?;
    let (mut id, mut timestamp, mut signatures) = (None, None, Vec::new());
    for (name, value) in headers {
        let value = value.as_ref();
        // Of a repeated ID or timestamp, the first one counts, as in `HeaderMap::get`. Code that
        // compares IDs to find a repeated webhook then sees the ID that was checked here.
        match name.as_ref().to_ascii_lowercase().as_str() {
            "webhook-id" => _ = id.get_or_insert_with(|| value.to_vec()),
            "webhook-timestamp" => _ = timestamp.get_or_insert_with(|| value.to_vec()),
            "webhook-signature" => {
                signatures.extend_from_slice(value);
                signatures.push(b' ');
            }
            _ => {}
        }
    }
    let id = id.ok_or_else(|| missing_header("webhook-id"))?;
    let timestamp = timestamp.ok_or_else(|| missing_header("webhook-timestamp"))?;
    if signatures.is_empty() {
        return Err(missing_header("webhook-signature"));
    }

    check_timestamp(&timestamp)?;
    let signed = [&id, b".".as_slice(), &timestamp, b".", payload].concat();
    // A proxy can join repeated headers with a comma, which is also between a version and its
    // signature. So each part after a `v1` is a signature.
    let parts: Vec<_> = signatures
        .split(|byte| matches!(byte, b' ' | b','))
        .filter(|part| !part.is_empty())
        .collect();
    // The payload is hashed once for all signatures. `ring` compares the hashes of both tags in
    // constant time.
    let expected = hmac::sign(&key, &signed);
    let matches = |signature: &[u8]| {
        STANDARD.decode(signature).is_ok_and(|tag| {
            hmac::verify(&key, expected.as_ref(), hmac::sign(&key, &tag).as_ref()).is_ok()
        })
    };
    if parts
        .windows(2)
        .any(|pair| pair[0] == b"v1" && matches(pair[1]))
    {
        return Ok(());
    }
    Err(Error::Config(
        "the webhook signature does not match".to_string(),
    ))
}

fn signing_key(key: Option<&str>) -> Result<hmac::Key> {
    let key = match key {
        Some(key) => key.to_string(),
        None => env_value(crate::WEBHOOK_KEY_ENV).unwrap_or_default(),
    };
    let secret = STANDARD
        .decode(key.strip_prefix("whsec_").unwrap_or(&key))
        .map_err(|_| Error::Config("the webhook key is not valid base64".to_string()))?;
    if secret.is_empty() {
        return Err(Error::Config(format!(
            "the webhook key is empty: pass the key, or set the {} environment variable",
            crate::WEBHOOK_KEY_ENV
        )));
    }
    Ok(hmac::Key::new(hmac::HMAC_SHA256, &secret))
}

fn missing_header(name: &str) -> Error {
    Error::Config(format!("the webhook has no `{name}` header"))
}

fn check_timestamp(timestamp: &[u8]) -> Result<()> {
    let sent = std::str::from_utf8(timestamp)
        .ok()
        .and_then(|seconds| seconds.parse::<u64>().ok())
        .ok_or_else(|| Error::Config("the webhook timestamp is not a number".to_string()))?;
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_secs());
    if now.abs_diff(sent) > TOLERANCE_SECONDS {
        return Err(Error::Config(
            "the webhook timestamp is more than 5 minutes from the current time".to_string(),
        ));
    }
    Ok(())
}
