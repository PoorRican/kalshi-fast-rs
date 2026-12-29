use url::Url;

/// REST API prefix (Kalshi Exchange REST v2).
pub const REST_PREFIX: &str = "/trade-api/v2";

/// WebSocket path (Kalshi Exchange WS v2) used for signing:
/// timestamp + "GET" + "/trade-api/ws/v2"
pub const WS_PATH: &str = "/trade-api/ws/v2";

/// WebSocket path for margin/perpetuals — separate host + `/margin` suffix.
pub const MARGIN_WS_PATH: &str = "/trade-api/ws/v2/margin";

const DEMO_REST_HOST: &str = "external-api.demo.kalshi.co";
const DEMO_WS_HOST: &str = "external-api-ws.demo.kalshi.co";
const DEMO_MARGIN_WS_HOST: &str = "external-api-margin-ws.demo.kalshi.co";
const DEMO_WARP_WS_HOST: &str = "warp-ws.demo.kalshi.co";
const DEMO_MARGIN_WARP_WS_HOST: &str = "margin-warp-ws.demo.kalshi.co";
const LIVE_WARP_WS_HOST: &str = "warp-ws.kalshi.com";
const LIVE_MARGIN_WARP_WS_HOST: &str = "margin-warp-ws.kalshi.com";
const LIVE_REST_HOST: &str = "external-api.kalshi.com";
const DEMO_REST_READ_HOST: &str = "external-api-read.demo.kalshi.co";
const LIVE_REST_READ_HOST: &str = "external-api-read.kalshi.com";
const DEMO_USER_WS_HOST: &str = "user-ws.demo.kalshi.co";
const DEMO_MARGIN_USER_WS_HOST: &str = "margin-user-ws.demo.kalshi.co";
const LIVE_USER_WS_HOST: &str = "user-ws.kalshi.com";
const LIVE_MARGIN_USER_WS_HOST: &str = "margin-user-ws.kalshi.com";
const LIVE_WS_HOST: &str = "external-api-ws.kalshi.com";
const LIVE_MARGIN_WS_HOST: &str = "external-api-margin-ws.kalshi.com";

#[derive(Debug, Clone)]
pub struct KalshiEnvironment {
    /// Trading-host origin used for REST `POST`, `PUT` and `DELETE`, e.g.
    /// <https://external-api.kalshi.com> (Url for reqwest compatibility).
    pub rest_origin: Url,
    /// Read-host origin used for every REST `GET`, e.g.
    /// <https://external-api-read.kalshi.com>. Kalshi's dedicated trading
    /// hosts stop accepting `GET` (demo: 2026-12-28; production: 2027-01-14
    /// 03:00 ET) and answer `410 read_endpoint_moved`. For a shared host
    /// (`api.elections.kalshi.com`, `demo-api.kalshi.co`), a proxy or a
    /// PrivateLink endpoint, set this to whichever origin serves reads; it may
    /// equal `rest_origin`.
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
    /// Use one origin for both reads and writes: a shared Kalshi host, a
    /// proxy, a PrivateLink endpoint that fronts both, or a test server.
    pub fn with_shared_rest_origin(mut self, origin: Url) -> Self {
        self.rest_read_origin = origin.clone();
        self.rest_origin = origin;
        self
    }

    /// Dedicated per-user Predictions WebSocket URL. It serves `fill` and
    /// `user_orders` today (more per-user channels are announced); any other
    /// channel returns error code 8. Assign it to `ws_url` on a dedicated
    /// connection. Signing path and auth are unchanged.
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

    /// Low-latency Predictions WebSocket URL serving only `fill` and
    /// `user_orders`; any other channel returns error code 8. Assign it to
    /// `ws_url` on a dedicated connection. Signing path and auth are unchanged.
    #[deprecated(
        since = "0.12.0",
        note = "Kalshi deprecated the warp-ws hosts on 2026-11-12; use `user_ws_url`"
    )]
    pub fn warp_ws_url(&self) -> String {
        let host = if self.ws_url.contains(DEMO_WS_HOST) {
            DEMO_WARP_WS_HOST
        } else {
            LIVE_WARP_WS_HOST
        };
        format!("wss://{host}{WS_PATH}")
    }

    /// Margin counterpart of [`Self::warp_ws_url`] (`fill`/`user_orders` only).
    #[deprecated(
        since = "0.12.0",
        note = "Kalshi deprecated the margin-warp-ws hosts on 2026-11-12; use `margin_user_ws_url`"
    )]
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
    fn rest_reads_use_the_dedicated_read_hosts() {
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
        let s = p.with_shared_rest_origin(shared.clone());
        assert_eq!(s.rest_origin, shared);
        assert_eq!(s.rest_read_origin, shared);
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
