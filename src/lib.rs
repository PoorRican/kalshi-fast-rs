//! # kalshi-fast-rs
//!
//! High-performance async Rust client for the [Kalshi](https://kalshi.com) prediction markets API.
//!
#![allow(
    clippy::large_enum_variant,
    clippy::result_large_err,
    clippy::too_many_arguments,
    clippy::type_complexity
)]

//! ## Features
//!
//! - **REST alignment** — current published Predictions and perps operations
//! - **WebSocket alignment** — typed owned/borrowed channel messages and subscription controls
//! - **Pagination helpers** — page-level ([`CursorPager`]) and item-level (`stream_*`) iteration
//! - **REST reliability controls** — retry/backoff/jitter with `429 Retry-After` support
//! - **Transport builder** — timeout/connect-timeout/headers/user-agent/proxy/custom client
//! - **RSA-PSS and Ed25519 authentication** — parsed signing keys retained for reuse
//! - **Timed reader** (`timed-reader` feature) — timestamps WebSocket events
//!   when they become available to the process
//!
//! ## Quick Start: REST (Builder + Retry)
//!
//! ```no_run
//! use std::time::Duration;
//! use kalshi_fast::{
//!     KalshiEnvironment, KalshiRestClient, RateLimitConfig, RetryConfig,
//! };
//!
//! # async fn run() -> Result<(), kalshi_fast::KalshiError> {
//! let client = KalshiRestClient::builder(KalshiEnvironment::demo())
//!     .with_rate_limit_config(RateLimitConfig { read_rps: 30, write_rps: 15 })
//!     .with_retry_config(RetryConfig {
//!         max_retries: 4,
//!         base_delay: Duration::from_millis(200),
//!         max_delay: Duration::from_secs(2),
//!         jitter: 0.2,
//!         retry_non_idempotent: false,
//!     })
//!     .build()?;
//!
//! let status = client.get_exchange_status().await?;
//! println!("exchange_active={}", status.exchange_active);
//! # Ok(())
//! # }
//! ```
//!
//! ## Quick Start: WebSocket
//!
//! ```no_run
//! use kalshi_fast::{
//!     KalshiAuth, KalshiEnvironment, KalshiWsClient, WsChannelV2,
//!     WsDataMessageV2, WsEvent, WsMessageV2, WsReconnectConfig, WsSubscriptionParamsV2,
//! };
//!
//! # async fn run() -> Result<(), kalshi_fast::KalshiError> {
//! let auth = KalshiAuth::from_pem_file(
//!     std::env::var("KALSHI_KEY_ID").unwrap(),
//!     std::env::var("KALSHI_PRIVATE_KEY_PATH").unwrap(),
//! )?;
//!
//! let mut ws = KalshiWsClient::connect_authenticated(
//!     KalshiEnvironment::demo(),
//!     auth,
//!     WsReconnectConfig::default(),
//! ).await?;
//!
//! ws.subscribe_v2(WsSubscriptionParamsV2 {
//!     channels: vec![WsChannelV2::UserOrders],
//!     ..Default::default()
//! }).await?;
//!
//! loop {
//!     match ws.next_event_v2().await? {
//!         WsEvent::Message(WsMessageV2::Data(WsDataMessageV2::UserOrder { msg, .. })) => {
//!             println!("order={} status={:?}", msg.order_id, msg.status);
//!         }
//!         WsEvent::Reconnected { attempt } => println!("Reconnected (attempt {})", attempt),
//!         WsEvent::Disconnected { .. } => break,
//!         _ => {}
//!     }
//! }
//! # Ok(())
//! # }
//! ```
//!
//! ## Authentication
//!
//! Private endpoints and every WebSocket handshake require RSA-PSS or Ed25519 signing.
//! Load your key with [`KalshiAuth::from_pem_file`] or [`KalshiAuth::from_pem_str`]:
//!
//! ```no_run
//! # use kalshi_fast::{KalshiAuth, KalshiError};
//! # fn run() -> Result<(), KalshiError> {
//! // From a .key file on disk
//! let auth = KalshiAuth::from_pem_file("your-key-id", "/path/to/private.key")?;
//!
//! // Or PEM content directly (Ed25519 PKCS#8; RSA PKCS#8 or PKCS#1)
//! let pem = std::fs::read_to_string("/path/to/private.key").unwrap();
//! let auth = KalshiAuth::from_pem_str("your-key-id", &pem)?;
//! # Ok(())
//! # }
//! ```
//!
//! Environment variables used by the examples:
//! - `KALSHI_KEY_ID` — your API key ID
//! - `KALSHI_PRIVATE_KEY_PATH` — path to your RSA or Ed25519 private key (PEM format)
//!
//! ## Pagination
//!
//! **Page-level** with [`CursorPager`]:
//!
//! ```no_run
//! # use kalshi_fast::{GetMarketsParams, KalshiEnvironment, KalshiRestClient};
//! # async fn run() -> Result<(), kalshi_fast::KalshiError> {
//! # let client = KalshiRestClient::new(KalshiEnvironment::demo());
//! let mut pager = client.markets_pager(GetMarketsParams::default());
//! while let Some(page) = pager.next_page().await? {
//!     for market in page {
//!         println!("{}", market.ticker);
//!     }
//! }
//! # Ok(())
//! # }
//! ```
//!
//! **Item-level** with streams:
//!
//! ```no_run
//! use futures::stream::TryStreamExt;
//! # use kalshi_fast::{GetMarketsParams, KalshiEnvironment, KalshiRestClient, Market};
//!
//! # async fn run() -> Result<(), kalshi_fast::KalshiError> {
//! # let client = KalshiRestClient::new(KalshiEnvironment::demo());
//! let markets: Vec<Market> = client
//!     .stream_markets(GetMarketsParams::default(), Some(250))
//!     .try_collect()
//!     .await?;
//! # Ok(())
//! # }
//! ```
//!
//! ## WebSocket Reconnection
//!
//! [`KalshiWsClient`] handles reconnection automatically with exponential backoff
//! and resubscribes to active channels. Configure via [`WsReconnectConfig`]:
//!
//! | Field | Default | Description |
//! |---|---|---|
//! | `max_retries` | `None` (unlimited) | Maximum reconnection attempts |
//! | `base_delay` | 250 ms | First backoff delay |
//! | `max_delay` | 30 s | Upper bound on backoff |
//! | `jitter` | 0.2 | Random jitter factor |
//! | `resubscribe` | `true` | Resubscribe to active channels on reconnect |
//!
//! Connection lifecycle events are exposed through [`WsEvent`]:
//!
//! - [`WsEvent::Message`] — incoming data
//! - [`WsEvent::Reconnected`] — connection restored after a drop
//! - [`WsEvent::Disconnected`] — connection lost after max retries
//!
//! **Note:** Sequence resync is not automatic; callers must handle any gaps.
//!
//! ## Performance
//!
//! Optimized for low-latency algorithmic trading:
//!
//! - **Deferred JSON parsing** — uses `serde_json::RawValue` to skip parsing unused fields
//! - **Zero-copy message parsing** — binary WebSocket frames parsed with `from_slice`
//! - **Split read/write streams** — no lock contention on WebSocket operations
//!
//! ## Reference Documents
//!
//! This crate follows Kalshi's published API descriptions. These documents are
//! the canonical references when checking endpoint coverage, payload shapes, and
//! recent platform changes:
//!
//! - `llms.txt`: <https://docs.kalshi.com/llms.txt>
//!   - index of the current Kalshi documentation set
//! - changelog RSS: <https://docs.kalshi.com/changelog/rss.xml>
//!   - feed of recent documentation and contract updates
//! - OpenAPI: <https://docs.kalshi.com/openapi.yaml>
//!   - authoritative description of the REST API
//! - AsyncAPI: <https://docs.kalshi.com/asyncapi.yaml>
//!   - authoritative description of the WebSocket API
//!
//! Short notes on known spec-to-crate distinctions live in
//! `docs/spec-parity.md`.
//!
//! The unreleased `0.12.0` snapshot is dated December 26, 2026 (Predictions
//! OpenAPI `3.42.0`; AsyncAPI `2.0.0`). REST `GET` requests go to Kalshi's
//! dedicated read hosts (see [`KalshiEnvironment::rest_read_origin`]); writes
//! stay on the trading hosts. Published future-dated schemas do not
//! establish a live rollout. Deprecated quote aliases, unpublished `x-excluded`
//! REST operations, FIX, and the separate Clearing Member API are not exposed.
//!
//! Release history is documented in
//! [`CHANGELOG.md`](https://github.com/PoorRican/kalshi-fast-rs/blob/main/CHANGELOG.md),
//! and crate versioning policy is documented in
//! [`VERSIONING.md`](https://github.com/PoorRican/kalshi-fast-rs/blob/main/VERSIONING.md).
//! Together they describe both public Rust API changes and upstream Kalshi
//! contract alignment.

pub mod auth;
pub mod env;
pub mod error;
pub mod margin;

pub use margin::{
    MarginChannel, MarginDataMessage, MarginSubscribeParams, MarginUpdateAction,
    MarginUpdateSubscriptionParams,
};
pub mod rest;
pub mod types;
pub mod utils;
pub mod ws;

// Primary clients
pub use auth::{KalshiAuth, KalshiAuthHeaders};
pub use env::{KalshiEnvironment, REST_PREFIX, WS_PATH};
pub use error::KalshiError;
pub use rest::*;
pub use types::*;
pub use utils::*;
pub use ws::*;
