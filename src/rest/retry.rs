use crate::KalshiError;
use crate::types::ErrorResponse;
use rand::random;
use reqwest::header::{HeaderMap, RETRY_AFTER};
use reqwest::{Method, StatusCode};
use std::time::SystemTime;
use tokio::time::Duration;

/// HTTP retry policy for transient REST failures.
///
/// # Default
///
/// - Retries enabled for idempotent methods (`GET`, `DELETE`)
/// - Retries disabled for non-idempotent methods (`POST`, `PUT`, `PATCH`)
/// - `max_retries = 3` (attempts after the initial request)
/// - Exponential backoff with jitter
#[derive(Debug, Clone)]
pub struct RetryConfig {
    /// Maximum retries after the initial attempt.
    pub max_retries: u32,
    /// Initial backoff delay.
    pub base_delay: Duration,
    /// Maximum backoff delay.
    pub max_delay: Duration,
    /// Jitter factor in range `[0.0, 1.0]`.
    pub jitter: f64,
    /// Whether to retry non-idempotent methods.
    pub retry_non_idempotent: bool,
}

impl Default for RetryConfig {
    fn default() -> Self {
        Self {
            max_retries: 3,
            base_delay: Duration::from_millis(250),
            max_delay: Duration::from_secs(5),
            jitter: 0.2,
            retry_non_idempotent: false,
        }
    }
}

impl RetryConfig {
    pub(crate) fn allows_method(&self, method: &Method) -> bool {
        matches!(*method, Method::GET | Method::DELETE)
            || (self.retry_non_idempotent
                && matches!(*method, Method::POST | Method::PUT | Method::PATCH))
    }

    pub(crate) fn backoff_delay(&self, retry_number: u32) -> Duration {
        let exp = 2f64.powi(retry_number.saturating_sub(1) as i32);
        let mut delay = self.base_delay.mul_f64(exp);
        if delay > self.max_delay {
            delay = self.max_delay;
        }

        let jitter = self.jitter.clamp(0.0, 1.0);
        if jitter > 0.0 {
            let factor = 1.0 - jitter + random::<f64>() * (2.0 * jitter);
            delay = delay.mul_f64(factor);
        }
        delay
    }
}

pub(crate) fn build_http_error(
    status: reqwest::StatusCode,
    bytes: &[u8],
    request_id: Option<String>,
) -> KalshiError {
    #[derive(serde::Deserialize, serde::Serialize)]
    struct WrappedErrorBody {
        error: ErrorResponse,
    }

    let raw_body = String::from_utf8_lossy(bytes).to_string();
    let normalize = |error: ErrorResponse| {
        if error.code.is_some() || error.message.is_some() || error.details.is_some() {
            Some(error)
        } else {
            None
        }
    };
    let api_error = serde_json::from_slice::<WrappedErrorBody>(bytes)
        .ok()
        .and_then(|wrapped| normalize(wrapped.error))
        .or_else(|| {
            serde_json::from_slice::<ErrorResponse>(bytes)
                .ok()
                .and_then(normalize)
        });
    KalshiError::Http {
        status,
        api_error,
        raw_body,
        request_id,
    }
}

/// A `429` whose code is not `too_many_requests` is a quota, not request-rate
/// limiting (for example `open_rfq_limit_exceeded` or an on-request market
/// creation limit): retrying cannot succeed until the quota frees up.
pub(crate) fn is_quota_429(status: StatusCode, bytes: &[u8]) -> bool {
    if status != StatusCode::TOO_MANY_REQUESTS {
        return false;
    }
    match build_http_error(status, bytes, None) {
        KalshiError::Http {
            api_error: Some(ErrorResponse {
                code: Some(code), ..
            }),
            ..
        } => code != "too_many_requests",
        _ => false,
    }
}

pub(crate) fn retryable_status(status: StatusCode) -> bool {
    matches!(
        status,
        StatusCode::REQUEST_TIMEOUT
            | StatusCode::TOO_EARLY
            | StatusCode::TOO_MANY_REQUESTS
            | StatusCode::INTERNAL_SERVER_ERROR
            | StatusCode::BAD_GATEWAY
            | StatusCode::SERVICE_UNAVAILABLE
            | StatusCode::GATEWAY_TIMEOUT
    )
}

pub(crate) fn retryable_reqwest_error(err: &reqwest::Error) -> bool {
    err.is_timeout() || err.is_connect() || err.is_request()
}

/// Longest wait taken from rate-limit bucket headers before falling back to
/// the configured backoff.
const MAX_BUCKET_DELAY: Duration = Duration::from_secs(60);

/// Time until the charged bucket holds this request's cost again.
///
/// Kalshi's 429s describe the bucket (`X-RateLimit-Limit`, `-Remaining`,
/// `-Reset` seconds until full, `-Cost`) and carry no `Retry-After`. The
/// refill rate is `(limit - remaining) / reset`, so the missing tokens arrive
/// after `(cost - remaining) / rate`. Returns `None` when the headers are
/// absent or inconsistent, leaving the caller on its normal backoff.
fn rate_limit_bucket_delay(headers: &HeaderMap) -> Option<Duration> {
    let number = |name: &str| -> Option<f64> {
        let value = headers
            .get(name)?
            .to_str()
            .ok()?
            .trim()
            .parse::<f64>()
            .ok()?;
        (value.is_finite() && value >= 0.0).then_some(value)
    };
    let limit = number("x-ratelimit-limit")?;
    let remaining = number("x-ratelimit-remaining")?;
    let reset = number("x-ratelimit-reset")?;
    let cost = number("x-ratelimit-cost")?;
    let missing = cost - remaining;
    if missing <= 0.0 || reset <= 0.0 || limit <= remaining {
        return None;
    }
    let seconds = (missing * reset / (limit - remaining)).min(reset);
    Some(
        Duration::try_from_secs_f64(seconds)
            .ok()?
            .min(MAX_BUCKET_DELAY),
    )
}

pub(crate) fn retry_after_delay(headers: &HeaderMap) -> Option<Duration> {
    let Some(value) = headers.get(RETRY_AFTER) else {
        return rate_limit_bucket_delay(headers);
    };
    let text = value.to_str().ok()?.trim();

    if let Ok(seconds) = text.parse::<u64>() {
        return Some(Duration::from_secs(seconds));
    }

    let ts = httpdate::parse_http_date(text).ok()?;
    let now = SystemTime::now();
    let delta = ts.duration_since(now).ok()?;
    Some(delta)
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
    fn bucket_headers_give_the_time_until_the_cost_is_affordable() {
        // Observed shape: 600-token bucket refilling at 200 tokens/s with 19
        // left; a 100-token request needs 81 more tokens, i.e. 0.405 s.
        let delay = retry_after_delay(&headers(&[
            ("x-ratelimit-limit", "600"),
            ("x-ratelimit-remaining", "19"),
            ("x-ratelimit-reset", "2.905"),
            ("x-ratelimit-cost", "100"),
        ]))
        .expect("delay");
        assert!((delay.as_secs_f64() - 0.405).abs() < 1e-6, "{delay:?}");
    }

    #[test]
    fn quota_429s_are_not_retried_but_rate_limits_are() {
        let too_many = StatusCode::TOO_MANY_REQUESTS;
        for quota in [
            br#"{"error":{"code":"open_rfq_limit_exceeded","message":"100 open RFQs"}}"#.as_slice(),
            br#"{"code":"weather_point_market_limit_exceeded","message":"limit"}"#.as_slice(),
        ] {
            assert!(is_quota_429(too_many, quota));
        }
        for rate in [
            br#"{"error":{"code":"too_many_requests","message":"too many requests"}}"#.as_slice(),
            br#"{"code":"too_many_requests"}"#.as_slice(),
            b"".as_slice(),
            b"not json".as_slice(),
        ] {
            assert!(!is_quota_429(too_many, rate));
        }
        assert!(!is_quota_429(
            StatusCode::SERVICE_UNAVAILABLE,
            br#"{"code":"open_rfq_limit_exceeded"}"#
        ));
    }

    #[test]
    fn bucket_headers_never_override_retry_after_or_invent_a_delay() {
        let both = headers(&[
            ("retry-after", "7"),
            ("x-ratelimit-limit", "600"),
            ("x-ratelimit-remaining", "0"),
            ("x-ratelimit-reset", "3"),
            ("x-ratelimit-cost", "10"),
        ]);
        assert_eq!(retry_after_delay(&both), Some(Duration::from_secs(7)));
        // Already affordable, missing, or inconsistent headers: use backoff.
        for case in [
            &[][..],
            &[
                ("x-ratelimit-limit", "600"),
                ("x-ratelimit-remaining", "500"),
                ("x-ratelimit-reset", "1"),
                ("x-ratelimit-cost", "10"),
            ][..],
            &[
                ("x-ratelimit-limit", "600"),
                ("x-ratelimit-remaining", "0"),
                ("x-ratelimit-reset", "0"),
                ("x-ratelimit-cost", "10"),
            ][..],
            &[
                ("x-ratelimit-limit", "nope"),
                ("x-ratelimit-remaining", "0"),
                ("x-ratelimit-reset", "1"),
                ("x-ratelimit-cost", "10"),
            ][..],
            &[
                ("x-ratelimit-limit", "600"),
                ("x-ratelimit-remaining", "0"),
                ("x-ratelimit-reset", "1"),
            ][..],
        ] {
            assert_eq!(retry_after_delay(&headers(case)), None, "{case:?}");
        }
        // A cost above the bucket's capacity can never fit: wait at most a full refill.
        let capped = headers(&[
            ("x-ratelimit-limit", "100"),
            ("x-ratelimit-remaining", "0"),
            ("x-ratelimit-reset", "2"),
            ("x-ratelimit-cost", "500"),
        ]);
        assert_eq!(retry_after_delay(&capped), Some(Duration::from_secs(2)));
    }
}
