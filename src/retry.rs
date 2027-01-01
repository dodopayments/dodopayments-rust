use std::time::{Duration, SystemTime};

use reqwest::header::HeaderMap;

pub(crate) fn should_retry(status: u16, headers: &HeaderMap) -> bool {
    // An explicit server hint wins over the status-code heuristic.
    if let Some(hint) = headers
        .get("x-should-retry")
        .and_then(|value| value.to_str().ok())
    {
        if hint == "true" {
            return true;
        }
        if hint == "false" {
            return false;
        }
    }
    status == 408 || status == 409 || status == 429 || status >= 500
}

pub(crate) fn retry_delay(headers: Option<&HeaderMap>, attempt: u32) -> Duration {
    if let Some(delay) = headers.and_then(server_delay) {
        return delay;
    }
    let max_delay = Duration::from_secs(8);
    let factor = 1u64.checked_shl(attempt.min(20)).unwrap_or(u64::MAX);
    let base = Duration::from_millis(500u64.saturating_mul(factor)).min(max_delay);
    base.saturating_sub(random_below(base / 4))
}

/// The wait that the server asks for. Only 0 to 60 seconds count, and any other value is ignored.
fn server_delay(headers: &HeaderMap) -> Option<Duration> {
    let text = |name: &str| headers.get(name).and_then(|value| value.to_str().ok());
    let milliseconds = text("retry-after-ms").and_then(|value| value.parse::<f64>().ok());
    if let Some(delay) = milliseconds.and_then(|value| allowed_delay(value / 1000.0)) {
        return Some(delay);
    }
    let value = text("retry-after")?;
    if let Ok(seconds) = value.parse::<f64>() {
        return allowed_delay(seconds);
    }
    let when = httpdate::parse_http_date(value).ok()?;
    let delay = when.duration_since(SystemTime::now()).ok()?;
    allowed_delay(delay.as_secs_f64())
}

fn allowed_delay(seconds: f64) -> Option<Duration> {
    (0.0..=60.0)
        .contains(&seconds)
        .then(|| Duration::from_secs_f64(seconds))
}

fn random_below(ceiling: Duration) -> Duration {
    let nanos = ceiling.as_nanos() as u64;
    if nanos == 0 {
        return Duration::ZERO;
    }
    Duration::from_nanos(rand::random_range(0..nanos))
}

#[cfg(test)]
mod tests {
    use super::*;
    use reqwest::header::HeaderValue;

    fn headers(pairs: &[(&'static str, &'static str)]) -> HeaderMap {
        let mut map = HeaderMap::new();
        for (name, value) in pairs {
            map.insert(*name, HeaderValue::from_static(value));
        }
        map
    }

    #[test]
    fn retries_transient_status_codes() {
        let empty = HeaderMap::new();
        assert!(should_retry(408, &empty));
        assert!(should_retry(409, &empty));
        assert!(should_retry(429, &empty));
        assert!(should_retry(500, &empty));
        assert!(should_retry(503, &empty));
    }

    #[test]
    fn does_not_retry_client_errors() {
        let empty = HeaderMap::new();
        assert!(!should_retry(200, &empty));
        assert!(!should_retry(400, &empty));
        assert!(!should_retry(404, &empty));
        assert!(!should_retry(422, &empty));
    }

    #[test]
    fn should_retry_header_overrides_status() {
        assert!(should_retry(200, &headers(&[("x-should-retry", "true")])));
        assert!(!should_retry(500, &headers(&[("x-should-retry", "false")])));
    }

    #[test]
    fn backoff_grows_and_caps() {
        let first = retry_delay(None, 0);
        assert!(first <= Duration::from_millis(500) && first >= Duration::from_millis(375));

        let second = retry_delay(None, 1);
        assert!(second <= Duration::from_millis(1000) && second >= Duration::from_millis(750));

        let capped = retry_delay(None, 12);
        assert!(capped <= Duration::from_secs(8) && capped >= Duration::from_secs(6));
    }

    #[test]
    fn retry_after_ms_takes_priority_over_seconds() {
        let map = headers(&[("retry-after", "2"), ("retry-after-ms", "500")]);
        assert_eq!(retry_delay(Some(&map), 0), Duration::from_millis(500));
    }

    #[test]
    fn retry_after_is_used_from_0_to_60_seconds() {
        for (value, expected) in [
            ("0", Some(Duration::ZERO)),
            ("-0", Some(Duration::ZERO)),
            ("1.5", Some(Duration::from_millis(1500))),
            ("60", Some(Duration::from_secs(60))),
            ("60.1", None),
            ("7200", None),
            ("-1", None),
            ("1e300", None),
            ("inf", None),
            ("NaN", None),
            ("soon", None),
            ("", None),
        ] {
            let map = headers(&[("retry-after", value)]);
            assert_eq!(server_delay(&map), expected, "{value}");
        }
    }

    #[test]
    fn retry_after_ms_that_is_not_allowed_leaves_retry_after() {
        for value in ["60001", "-1", "1e300", "NaN", "soon"] {
            let map = headers(&[("retry-after", "3"), ("retry-after-ms", value)]);
            assert_eq!(server_delay(&map), Some(Duration::from_secs(3)), "{value}");
        }
    }

    #[test]
    fn retry_after_date_is_used_up_to_60_seconds_ahead() {
        let delay = |ahead: Duration| {
            let date = httpdate::fmt_http_date(SystemTime::now() + ahead);
            let mut map = HeaderMap::new();
            map.insert("retry-after", HeaderValue::from_str(&date).unwrap());
            server_delay(&map)
        };
        let near = delay(Duration::from_secs(30)).expect("date is used");
        assert!(near <= Duration::from_secs(30) && near > Duration::from_secs(20));
        assert_eq!(delay(Duration::from_secs(3600)), None);

        let past = headers(&[("retry-after", "Wed, 21 Oct 2015 07:28:00 GMT")]);
        assert_eq!(server_delay(&past), None);
    }
}
