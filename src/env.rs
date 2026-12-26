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
const DEMO_REST_READ_HOST: &str = "external-api-read.demo.kalshi.co";
const DEMO_SHARED_REST_HOST: &str = "demo-api.kalshi.co";
const DEMO_USER_WS_HOST: &str = "user-ws.demo.kalshi.co";
const DEMO_MARGIN_USER_WS_HOST: &str = "margin-user-ws.demo.kalshi.co";
const LIVE_REST_READ_HOST: &str = "external-api-read.kalshi.com";
const LIVE_SHARED_REST_HOST: &str = "api.elections.kalshi.com";
const LIVE_USER_WS_HOST: &str = "user-ws.kalshi.com";
const LIVE_MARGIN_USER_WS_HOST: &str = "margin-user-ws.kalshi.com";
const DEMO_WARP_WS_HOST: &str = "warp-ws.demo.kalshi.co";
const DEMO_MARGIN_WARP_WS_HOST: &str = "margin-warp-ws.demo.kalshi.co";
const LIVE_WARP_WS_HOST: &str = "warp-ws.kalshi.com";
const LIVE_MARGIN_WARP_WS_HOST: &str = "margin-warp-ws.kalshi.com";
const LIVE_REST_HOST: &str = "external-api.kalshi.com";
const LIVE_WS_HOST: &str = "external-api-ws.kalshi.com";
const LIVE_MARGIN_WS_HOST: &str = "external-api-margin-ws.kalshi.com";

#[derive(Debug, Clone)]
pub struct KalshiEnvironment {
    /// Trading origin only, e.g. <https://external-api.kalshi.com> (Url for
    /// reqwest compatibility). `POST`, `PUT` and `DELETE` go here; `GET`
    /// requests go to [`Self::rest_read_origin`].
    pub rest_origin: Url,
    /// Pre-computed WS URL string for direct use with tokio-tungstenite (event contracts).
    pub ws_url: String,
    /// Pre-computed WS URL string for margin/perpetuals WebSocket connection.
    pub margin_ws_url: String,
}

impl KalshiEnvironment {
    /// Demo environment (dedicated external API hosts, active since 2026-05-07).
    /// REST origin: <https://external-api.demo.kalshi.co>
    /// WS URL: `wss://external-api-ws.demo.kalshi.co/trade-api/ws/v2`
    pub fn demo() -> Self {
        let ws_url = format!("wss://{DEMO_WS_HOST}{WS_PATH}");
        Self {
            rest_origin: Url::parse(&format!("https://{DEMO_REST_HOST}/"))
                .expect("valid demo REST origin"),
            margin_ws_url: format!("wss://{DEMO_MARGIN_WS_HOST}{MARGIN_WS_PATH}"),
            ws_url,
        }
    }

    /// Production environment (dedicated external API hosts, active since 2026-05-07).
    /// REST origin: <https://external-api.kalshi.com>
    /// WS URL: `wss://external-api-ws.kalshi.com/trade-api/ws/v2`
    pub fn production() -> Self {
        let ws_url = format!("wss://{LIVE_WS_HOST}{WS_PATH}");
        Self {
            rest_origin: Url::parse(&format!("https://{LIVE_REST_HOST}/"))
                .expect("valid prod REST origin"),
            margin_ws_url: format!("wss://{LIVE_MARGIN_WS_HOST}{MARGIN_WS_PATH}"),
            ws_url,
        }
    }
}

impl KalshiEnvironment {
    /// Origin Kalshi wants every REST `GET` sent to (market data and private
    /// reads alike), derived from [`Self::rest_origin`].
    ///
    /// A Kalshi trading or shared host maps to the matching dedicated read
    /// host (`external-api-read.kalshi.com` / `external-api-read.demo.kalshi.co`).
    /// Any other origin (a proxy, a mock server) is returned unchanged, so a
    /// custom base URL keeps its configured destination. Paths, query
    /// parameters and request signing are identical on both hosts.
    pub fn rest_read_origin(&self) -> Url {
        let host = match self.rest_origin.host_str() {
            Some(LIVE_REST_HOST | LIVE_SHARED_REST_HOST) => LIVE_REST_READ_HOST,
            Some(DEMO_REST_HOST | DEMO_SHARED_REST_HOST) => DEMO_REST_READ_HOST,
            _ => return self.rest_origin.clone(),
        };
        Url::parse(&format!("https://{host}/")).expect("valid REST read origin")
    }

    /// Lower-latency Predictions WebSocket URL for per-user channels. It
    /// serves `fill` and `user_orders` today (more per-user channels will be
    /// added); any other channel returns error code 8. Assign it to `ws_url`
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

    /// Earlier low-latency host for `fill` and `user_orders`. It still works
    /// and serves the same channels for now.
    #[deprecated(note = "Kalshi deprecated the warp-ws hosts; use user_ws_url")]
    pub fn warp_ws_url(&self) -> String {
        let host = if self.ws_url.contains(DEMO_WS_HOST) {
            DEMO_WARP_WS_HOST
        } else {
            LIVE_WARP_WS_HOST
        };
        format!("wss://{host}{WS_PATH}")
    }

    /// Margin counterpart of [`Self::warp_ws_url`] (`fill`/`user_orders` only).
    #[deprecated(note = "Kalshi deprecated the warp-ws hosts; use margin_user_ws_url")]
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
    fn get_requests_map_to_published_read_hosts() {
        assert_eq!(
            KalshiEnvironment::production().rest_read_origin().as_str(),
            "https://external-api-read.kalshi.com/"
        );
        assert_eq!(
            KalshiEnvironment::demo().rest_read_origin().as_str(),
            "https://external-api-read.demo.kalshi.co/"
        );
        let mut shared = KalshiEnvironment::production();
        shared.rest_origin = Url::parse("https://api.elections.kalshi.com/").unwrap();
        assert_eq!(
            shared.rest_read_origin().as_str(),
            "https://external-api-read.kalshi.com/"
        );
        shared.rest_origin = Url::parse("https://demo-api.kalshi.co/").unwrap();
        assert_eq!(
            shared.rest_read_origin().as_str(),
            "https://external-api-read.demo.kalshi.co/"
        );
        let mut custom = KalshiEnvironment::demo();
        custom.rest_origin = Url::parse("http://127.0.0.1:8080/").unwrap();
        assert_eq!(custom.rest_read_origin(), custom.rest_origin);
    }

    #[test]
    fn user_ws_urls_match_published_hosts() {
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
