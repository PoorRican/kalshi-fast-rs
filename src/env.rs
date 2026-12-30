use url::Url;

/// REST API prefix (Kalshi Exchange REST v2).
pub const REST_PREFIX: &str = "/trade-api/v2";

/// WebSocket path (Kalshi Exchange WS v2) used for signing:
/// timestamp + "GET" + "/trade-api/ws/v2"
pub const WS_PATH: &str = "/trade-api/ws/v2";

/// WebSocket path for margin/perpetuals — separate host + `/margin` suffix.
pub const MARGIN_WS_PATH: &str = "/trade-api/ws/v2/margin";

const DEMO_REST_HOST: &str = "external-api.demo.kalshi.co";
const DEMO_REST_READ_HOST: &str = "external-api-read.demo.kalshi.co";
const DEMO_USER_WS_HOST: &str = "user-ws.demo.kalshi.co";
const DEMO_MARGIN_USER_WS_HOST: &str = "margin-user-ws.demo.kalshi.co";
const LIVE_USER_WS_HOST: &str = "user-ws.kalshi.com";
const LIVE_MARGIN_USER_WS_HOST: &str = "margin-user-ws.kalshi.com";
const DEMO_WS_HOST: &str = "external-api-ws.demo.kalshi.co";
const DEMO_MARGIN_WS_HOST: &str = "external-api-margin-ws.demo.kalshi.co";
const DEMO_WARP_WS_HOST: &str = "warp-ws.demo.kalshi.co";
const DEMO_MARGIN_WARP_WS_HOST: &str = "margin-warp-ws.demo.kalshi.co";
const LIVE_WARP_WS_HOST: &str = "warp-ws.kalshi.com";
const LIVE_MARGIN_WARP_WS_HOST: &str = "margin-warp-ws.kalshi.com";
const LIVE_REST_HOST: &str = "external-api.kalshi.com";
const LIVE_REST_READ_HOST: &str = "external-api-read.kalshi.com";
const LIVE_WS_HOST: &str = "external-api-ws.kalshi.com";
const LIVE_MARGIN_WS_HOST: &str = "external-api-margin-ws.kalshi.com";

#[derive(Debug, Clone)]
pub struct KalshiEnvironment {
    /// Trading-host origin (Url for reqwest compatibility). Receives every
    /// `POST`, `PUT` and `DELETE` request.
    pub rest_origin: Url,
    /// Read-host origin. Receives every `GET` request, public and authenticated.
    ///
    /// Kalshi's dedicated trading hosts stop accepting `GET` (demo on
    /// 2026-12-28, production on 2027-01-14) and answer `410 Gone` with code
    /// `read_endpoint_moved`. For a shared host such as
    /// `https://api.elections.kalshi.com/`, or a single PrivateLink endpoint,
    /// set this to the same value as `rest_origin`.
    pub rest_read_origin: Url,
    /// Pre-computed WS URL string for direct use with tokio-tungstenite (event contracts).
    pub ws_url: String,
    /// Pre-computed WS URL string for margin/perpetuals WebSocket connection.
    pub margin_ws_url: String,
}

impl KalshiEnvironment {
    /// Demo environment (dedicated external API hosts, active since 2026-05-07).
    /// REST trading origin: <https://external-api.demo.kalshi.co>
    /// REST read origin: <https://external-api-read.demo.kalshi.co>
    /// WS URL: `wss://external-api-ws.demo.kalshi.co/trade-api/ws/v2`
    pub fn demo() -> Self {
        let ws_url = format!("wss://{DEMO_WS_HOST}{WS_PATH}");
        Self {
            rest_origin: Url::parse(&format!("https://{DEMO_REST_HOST}/"))
                .expect("valid demo REST origin"),
            rest_read_origin: Url::parse(&format!("https://{DEMO_REST_READ_HOST}/"))
                .expect("valid demo REST read origin"),
            margin_ws_url: format!("wss://{DEMO_MARGIN_WS_HOST}{MARGIN_WS_PATH}"),
            ws_url,
        }
    }

    /// Production environment (dedicated external API hosts, active since 2026-05-07).
    /// REST trading origin: <https://external-api.kalshi.com>
    /// REST read origin: <https://external-api-read.kalshi.com>
    /// WS URL: `wss://external-api-ws.kalshi.com/trade-api/ws/v2`
    pub fn production() -> Self {
        let ws_url = format!("wss://{LIVE_WS_HOST}{WS_PATH}");
        Self {
            rest_origin: Url::parse(&format!("https://{LIVE_REST_HOST}/"))
                .expect("valid prod REST origin"),
            rest_read_origin: Url::parse(&format!("https://{LIVE_REST_READ_HOST}/"))
                .expect("valid prod REST read origin"),
            margin_ws_url: format!("wss://{LIVE_MARGIN_WS_HOST}{MARGIN_WS_PATH}"),
            ws_url,
        }
    }
}

impl KalshiEnvironment {
    /// Use one origin for both reads and writes: a shared host, a local mock,
    /// or a single private endpoint.
    pub fn with_rest_origin(mut self, origin: Url) -> Self {
        self.rest_read_origin = origin.clone();
        self.rest_origin = origin;
        self
    }

    /// Lower-latency Predictions WebSocket URL on the dedicated user host. It
    /// serves `fill` and `user_orders` today (more per-user channels are
    /// planned); any other channel returns error code 8. Assign it to `ws_url`
    /// on a dedicated connection. Signing path and auth are unchanged.
    pub fn user_ws_url(&self) -> String {
        let host = if self.ws_url.contains(DEMO_WS_HOST) {
            DEMO_USER_WS_HOST
        } else {
            LIVE_USER_WS_HOST
        };
        format!("wss://{host}{WS_PATH}")
    }

    /// Margin counterpart of [`Self::user_ws_url`].
    pub fn margin_user_ws_url(&self) -> String {
        let host = if self.margin_ws_url.contains(DEMO_MARGIN_WS_HOST) {
            DEMO_MARGIN_USER_WS_HOST
        } else {
            LIVE_MARGIN_USER_WS_HOST
        };
        format!("wss://{host}{MARGIN_WS_PATH}")
    }

    /// Earlier low-latency Predictions host for `fill` and `user_orders`.
    #[deprecated(note = "Kalshi deprecated the warp-ws hosts; use `user_ws_url`")]
    pub fn warp_ws_url(&self) -> String {
        let host = if self.ws_url.contains(DEMO_WS_HOST) {
            DEMO_WARP_WS_HOST
        } else {
            LIVE_WARP_WS_HOST
        };
        format!("wss://{host}{WS_PATH}")
    }

    /// Margin counterpart of [`Self::warp_ws_url`] (`fill`/`user_orders` only).
    #[deprecated(note = "Kalshi deprecated the warp-ws hosts; use `margin_user_ws_url`")]
    pub fn margin_warp_ws_url(&self) -> String {
        let host = if self.margin_ws_url.contains(DEMO_MARGIN_WS_HOST) {
            DEMO_MARGIN_WARP_WS_HOST
        } else {
            LIVE_MARGIN_WARP_WS_HOST
        };
        format!("wss://{host}{MARGIN_WS_PATH}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn demo_urls_are_valid() {
        let env = KalshiEnvironment::demo();
        assert!(env.rest_origin.as_str().starts_with("https://"));
        let _ = Url::parse(&env.ws_url).expect("valid demo WS URL");
        let _ = Url::parse(&env.margin_ws_url).expect("valid demo margin WS URL");
        assert!(
            env.margin_ws_url.contains("margin-ws"),
            "margin WS URL should use margin-ws host"
        );
        assert!(
            env.margin_ws_url.ends_with("/margin"),
            "margin WS URL should end with /margin"
        );
    }

    #[test]
    fn production_urls_are_valid() {
        let env = KalshiEnvironment::production();
        assert!(env.rest_origin.as_str().starts_with("https://"));
        let _ = Url::parse(&env.ws_url).expect("valid prod WS URL");
        let _ = Url::parse(&env.margin_ws_url).expect("valid prod margin WS URL");
        assert!(
            env.margin_ws_url.contains("margin-ws"),
            "margin WS URL should use margin-ws host"
        );
        assert!(
            env.margin_ws_url.ends_with("/margin"),
            "margin WS URL should end with /margin"
        );
    }

    #[test]
    fn read_and_trading_origins_match_published_hosts() {
        let d = KalshiEnvironment::demo();
        assert_eq!(
            d.rest_origin.as_str(),
            "https://external-api.demo.kalshi.co/"
        );
        assert_eq!(
            d.rest_read_origin.as_str(),
            "https://external-api-read.demo.kalshi.co/"
        );
        let p = KalshiEnvironment::production();
        assert_eq!(p.rest_origin.as_str(), "https://external-api.kalshi.com/");
        assert_eq!(
            p.rest_read_origin.as_str(),
            "https://external-api-read.kalshi.com/"
        );
        let shared = Url::parse("https://api.elections.kalshi.com/").unwrap();
        let p = p.with_rest_origin(shared.clone());
        assert_eq!(p.rest_origin, shared);
        assert_eq!(p.rest_read_origin, shared);
    }

    #[test]
    fn user_urls_match_published_hosts() {
        let d = KalshiEnvironment::demo();
        assert_eq!(
            d.user_ws_url(),
            "wss://user-ws.demo.kalshi.co/trade-api/ws/v2"
        );
        assert_eq!(
            d.margin_user_ws_url(),
            "wss://margin-user-ws.demo.kalshi.co/trade-api/ws/v2/margin"
        );
        let p = KalshiEnvironment::production();
        assert_eq!(p.user_ws_url(), "wss://user-ws.kalshi.com/trade-api/ws/v2");
        assert_eq!(
            p.margin_user_ws_url(),
            "wss://margin-user-ws.kalshi.com/trade-api/ws/v2/margin"
        );
    }

    #[test]
    #[allow(deprecated)]
    fn warp_urls_match_published_hosts() {
        let d = KalshiEnvironment::demo();
        assert_eq!(
            d.warp_ws_url(),
            "wss://warp-ws.demo.kalshi.co/trade-api/ws/v2"
        );
        assert_eq!(
            d.margin_warp_ws_url(),
            "wss://margin-warp-ws.demo.kalshi.co/trade-api/ws/v2/margin"
        );
        let p = KalshiEnvironment::production();
        assert_eq!(p.warp_ws_url(), "wss://warp-ws.kalshi.com/trade-api/ws/v2");
        assert_eq!(
            p.margin_warp_ws_url(),
            "wss://margin-warp-ws.kalshi.com/trade-api/ws/v2/margin"
        );
    }
}
