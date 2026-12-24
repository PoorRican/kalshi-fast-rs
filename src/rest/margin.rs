use crate::error::KalshiError;
use crate::rest::client::KalshiRestClient;
use crate::types::BookSide;
use reqwest::Method;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

mod extra;
pub use extra::*;

// ---------------------------------------------------------------------------
// Query parameter helpers
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Default, Serialize)]
pub struct GetMarginOrdersParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ticker: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_ts: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_ts: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cursor: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subaccount: Option<u32>,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct GetMarginFillsParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subaccount: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cursor: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_ts: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_ts: Option<i64>,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct GetMarginPositionsParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subaccount: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ticker: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct GetMarginTradesParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ticker: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cursor: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_ts: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_ts: Option<i64>,
    /// Omit for all trades; `true` for block trades only, `false` to exclude them.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_block_trade: Option<bool>,
}

/// `GET /margin/markets` filters. `Option<MarginMarketStatus>` converts into it.
#[derive(Debug, Clone, Default, Serialize)]
pub struct GetMarginMarketsParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<MarginMarketStatus>,
    /// Up to 100 tickers, sent comma-separated. Non-perps tickers are ignored.
    #[serde(
        skip_serializing_if = "Option::is_none",
        serialize_with = "crate::types::serialize_csv_opt"
    )]
    pub tickers: Option<Vec<String>>,
}

impl From<Option<MarginMarketStatus>> for GetMarginMarketsParams {
    fn from(status: Option<MarginMarketStatus>) -> Self {
        Self {
            status,
            tickers: None,
        }
    }
}

impl From<MarginMarketStatus> for GetMarginMarketsParams {
    fn from(status: MarginMarketStatus) -> Self {
        Some(status).into()
    }
}

/// Product of a margin market: `future` (the default) for perpetual futures,
/// `swap` for margin event contracts, whose requests must set it. Send the
/// same value on every request for one order or order group.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MarginInstrumentType {
    Future,
    Swap,
}

/// Query scope of margin cancel and order-group writes. `Option<u32>`
/// converts into it as the subaccount alone.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
pub struct MarginWriteScope {
    /// 0 for primary, 1-63 for subaccounts. Defaults to 0.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subaccount: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub instrument_type: Option<MarginInstrumentType>,
}

impl From<Option<u32>> for MarginWriteScope {
    fn from(subaccount: Option<u32>) -> Self {
        Self {
            subaccount,
            instrument_type: None,
        }
    }
}

impl From<u32> for MarginWriteScope {
    fn from(subaccount: u32) -> Self {
        Some(subaccount).into()
    }
}

/// `GET /margin/corporate_action_payment_history` query. Dates are inclusive
/// UTC `YYYY-MM-DD`. Subaccount-restricted keys must omit `subaccount`.
#[derive(Debug, Clone, Default, Serialize)]
pub struct GetMarginCorporateActionPaymentHistoryParams {
    pub start_date: String,
    pub end_date: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ticker: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subaccount: Option<u32>,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct GetMarginMarketCandlesticksParams {
    pub start_ts: i64,
    pub end_ts: i64,
    pub period_interval: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub include_latest_before_start: Option<bool>,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct GetMarginMarketOrderbookParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub depth: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub aggregation_tick_size: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct GetMarginFundingHistoryParams {
    pub start_date: String,
    pub end_date: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ticker: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subaccount: Option<u32>,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct GetMarginHistoricalFundingRatesParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ticker: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start_ts: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end_ts: Option<i64>,
}

// ---------------------------------------------------------------------------
// Request bodies
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize)]
pub struct CreateMarginOrderRequest {
    /// Supply a ticker or market ID; ticker takes precedence when both are present.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ticker: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub market_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub instrument_type: Option<MarginInstrumentType>,
    pub client_order_id: String,
    pub side: BookSide,
    pub count: String,
    pub price: String,
    pub time_in_force: MarginTimeInForce,
    pub self_trade_prevention_type: MarginSelfTradePreventionType,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expiration_time: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub post_only: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cancel_order_on_pause: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reduce_only: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subaccount: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub order_group_id: Option<String>,
    /// Expected market version; zero skips the version check.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub market_version: Option<i32>,
}

#[derive(Debug, Clone, Serialize)]
pub struct DecreaseMarginOrderRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub instrument_type: Option<MarginInstrumentType>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reduce_by: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reduce_to: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct AmendMarginOrderRequest {
    /// Supply a ticker or market ID; ticker takes precedence when both are present.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ticker: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub market_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub instrument_type: Option<MarginInstrumentType>,
    pub side: BookSide,
    /// Required: repeat the current price to keep it. Native markets reject
    /// an explicit `"0.0000"`.
    pub price: String,
    /// Required: the total quantity, including any fills.
    pub count: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub client_order_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_client_order_id: Option<String>,
    /// Omit to preserve the expiry, or set to zero to remove it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expiration_time: Option<i64>,
}

/// Build with `..Default::default()` to leave the deprecated field unset.
#[derive(Debug, Clone, Default, Serialize)]
pub struct CreateMarginOrderGroupRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subaccount: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub contracts_limit: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub contracts_limit_fp: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[deprecated(note = "Perps ignores exchange_index; Kalshi will remove it")]
    pub exchange_index: Option<u32>,
    /// Sent as the `instrument_type` query parameter, not in the body.
    #[serde(skip)]
    pub instrument_type: Option<MarginInstrumentType>,
}

#[derive(Debug, Clone, Serialize)]
pub struct UpdateMarginOrderGroupLimitRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub contracts_limit: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub contracts_limit_fp: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct CreateMarginOrderGroupResponse {
    pub order_group_id: String,
    pub subaccount: u32,
    #[serde(default)]
    #[deprecated(note = "Perps ignores exchange_index; Kalshi will remove it")]
    pub exchange_index: Option<u32>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct GetMarginOrderGroupsResponse {
    #[serde(
        default,
        deserialize_with = "crate::types::deserialize_null_as_empty_vec"
    )]
    pub order_groups: Vec<MarginOrderGroup>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct MarginOrderGroup {
    pub id: String,
    #[serde(default)]
    pub contracts_limit_fp: Option<String>,
    pub is_auto_cancel_enabled: bool,
    #[serde(default)]
    #[deprecated(note = "Perps ignores exchange_index; Kalshi will remove it")]
    pub exchange_index: Option<u32>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct GetMarginOrderGroupResponse {
    pub is_auto_cancel_enabled: bool,
    #[serde(default)]
    pub contracts_limit_fp: Option<String>,
    pub orders: Vec<String>,
    #[serde(default)]
    #[deprecated(note = "Perps ignores exchange_index; Kalshi will remove it")]
    pub exchange_index: Option<u32>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ApplyMarginSubaccountTransferRequest {
    pub client_transfer_id: String,
    pub from_subaccount: u32,
    pub to_subaccount: u32,
    pub amount_cents: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[deprecated(note = "Perps ignores exchange_index; Kalshi will remove it")]
    pub exchange_index: Option<u32>,
}

// ---------------------------------------------------------------------------
// Enums
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MarginTimeInForce {
    FillOrKill,
    GoodTillCanceled,
    ImmediateOrCancel,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MarginSelfTradePreventionType {
    TakerAtCross,
    Maker,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MarginMarketStatus {
    Inactive,
    Active,
    Finalized,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MarginOrderReason {
    Liquidation,
    TakeProfitStopLoss,
    AutoRebalance,
}

/// How a margin subaccount is margined.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MarginSubaccountType {
    /// The primary account and numbered subaccounts.
    Cross,
    Isolated,
    AutoRebalance,
    /// A market's isolated subaccount, numbered 64 through 4095. Reported
    /// as `isolated` before 2026-12-03, so accept both.
    ManagedIsolated,
    /// A cross-margined wallet for event contracts on the margin exchange;
    /// its `subaccount` is the wallet's swaps code, 1 through 63.
    Swaps,
    #[serde(other)]
    Unknown,
}
// ---------------------------------------------------------------------------
// Responses
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct GetMarginExchangeStatusResponse {
    pub exchange_active: bool,
    pub trading_active: bool,
    #[serde(default)]
    pub intra_exchange_transfers_active: Option<bool>,
    #[serde(default)]
    pub exchange_estimated_resume_time: Option<String>,
    #[serde(default)]
    pub exchange_index_statuses: Option<Vec<MarginExchangeIndexStatus>>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct MarginExchangeIndexStatus {
    pub exchange_index: u32,
    pub description: String,
    pub exchange_active: bool,
    pub trading_active: bool,
    pub intra_exchange_transfers_active: bool,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct MarginEnabledResponse {
    pub enabled: bool,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct MarginMarketResponse {
    pub market: MarginMarket,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct GetMarginMarketsResponse {
    #[serde(
        default,
        deserialize_with = "crate::types::deserialize_null_as_empty_vec"
    )]
    pub markets: Vec<MarginMarket>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct MarginMarket {
    pub ticker: String,
    #[serde(default)]
    pub market_id: Option<String>,
    pub status: MarginMarketStatus,
    pub title: String,
    /// The stock's ticker for stock perps, otherwise the index symbol.
    pub underlying_ticker: String,
    /// RFC 3339; omitted for markets without a scheduled expiration.
    #[serde(default)]
    pub expiration_ts: Option<String>,
    pub contract_size: String,
    /// Contract size in the filed product specification, in `contract_size`
    /// units. One reporting contract is `reporting_contract_size /
    /// contract_size` contracts.
    pub reporting_contract_size: String,
    pub underlying_multiplier: String,
    pub tick_size: String,
    pub fractional_trading_enabled: bool,
    /// Minimum order quantity in contracts.
    pub minimum_quantity: String,
    /// Null for markets that trade around the clock, except while one is in
    /// a pre-open session, halted or waiting for its first open.
    #[serde(deserialize_with = "Option::deserialize")]
    pub schedule: Option<MarginMarketSchedule>,
    #[serde(default)]
    #[deprecated(note = "Perps ignores exchange_index; Kalshi will remove it")]
    pub exchange_index: Option<u32>,
    pub market_version: i32,
    pub funding_deadband: f64,
    pub funding_cap: f64,
    pub funding_limit_unit: String,
    pub funding_invalid_premium_handling: String,
    pub halt_sources: Vec<String>,
    #[serde(default)]
    pub leverage_estimate: Option<f64>,
    #[serde(default)]
    pub leverage_estimates: Option<BTreeMap<String, f64>>,
    #[serde(default)]
    pub long_leverage_estimates: Option<BTreeMap<String, f64>>,
    #[serde(default)]
    pub short_leverage_estimates: Option<BTreeMap<String, f64>>,
    #[serde(default)]
    pub price: Option<String>,
    #[serde(default)]
    pub volume: Option<String>,
    #[serde(default)]
    pub volume_notional_value_dollars: Option<String>,
    #[serde(default)]
    pub open_interest: Option<String>,
    #[serde(default)]
    pub open_interest_notional_value_dollars: Option<String>,
    #[serde(default)]
    pub volume_24h: Option<String>,
    /// Contracts traded in the last 24 hours where the taker was the buyer.
    #[serde(default)]
    pub taker_long_volume_24h: Option<String>,
    /// Contracts traded in the last 24 hours where the taker was the seller.
    #[serde(default)]
    pub taker_short_volume_24h: Option<String>,
    #[serde(default)]
    pub volume_24h_notional_value_dollars: Option<String>,
    #[serde(default)]
    pub bid: Option<String>,
    #[serde(default)]
    pub bid_size_fp: Option<String>,
    #[serde(default)]
    pub ask: Option<String>,
    #[serde(default)]
    pub ask_size_fp: Option<String>,
    #[serde(default)]
    pub settlement_mark_price: Option<TickerPrice>,
    #[serde(default)]
    pub liquidation_mark_price: Option<TickerPrice>,
    #[serde(default)]
    pub reference_price: Option<TickerPrice>,
    #[serde(default)]
    pub asset_class: Option<String>,
    #[serde(default)]
    pub image_url: Option<String>,
    #[serde(default)]
    pub product_metadata: Option<serde_json::Map<String, serde_json::Value>>,
}

/// A pre-open session: orders can rest but nothing executes.
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct MarginMarketPreOpen {
    pub start_ts: i64,
    pub end_ts: i64,
    /// Band width around the reference price, in basis points.
    pub reference_width_bps: i64,
    /// Band width around the top of book, in basis points.
    pub top_of_book_width_bps: i64,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct MarginMarketSchedule {
    pub is_open: bool,
    #[serde(default)]
    pub next_close_ts: Option<i64>,
    #[serde(default)]
    pub next_open_ts: Option<i64>,
    /// Whether pre-open order rules apply now. Pre-open sessions are
    /// published but not live: `Some(false)` today, `None` on a host that
    /// predates the field.
    #[serde(default)]
    pub is_pre_open: Option<bool>,
    #[serde(default)]
    pub next_pre_open_ts: Option<i64>,
    #[serde(default)]
    pub pre_open: Option<MarginMarketPreOpen>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct TickerPrice {
    pub price: String,
    pub ts_ms: i64,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct MarginOrderbookResponse {
    pub orderbook: MarginOrderbookCount,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct MarginOrderbookCount {
    #[serde(
        default,
        deserialize_with = "crate::types::deserialize_null_as_empty_vec"
    )]
    pub bids: Vec<Vec<String>>,
    #[serde(
        default,
        deserialize_with = "crate::types::deserialize_null_as_empty_vec"
    )]
    pub asks: Vec<Vec<String>>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct GetMarginMarketCandlesticksResponse {
    pub ticker: String,
    #[serde(
        default,
        deserialize_with = "crate::types::deserialize_null_as_empty_vec"
    )]
    pub candlesticks: Vec<MarginMarketCandlestick>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct MarginMarketCandlestick {
    pub end_period_ts: i64,
    pub bid: MarginBidAskDistribution,
    pub ask: MarginBidAskDistribution,
    pub price: MarginPriceDistribution,
    pub volume: String,
    pub volume_notional_value_dollars: String,
    pub open_interest: String,
    pub open_interest_notional_value_dollars: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct MarginBidAskDistribution {
    pub open: String,
    pub low: String,
    pub high: String,
    pub close: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct MarginPriceDistribution {
    #[serde(default)]
    pub open: Option<String>,
    #[serde(default)]
    pub low: Option<String>,
    #[serde(default)]
    pub high: Option<String>,
    #[serde(default)]
    pub close: Option<String>,
    #[serde(default)]
    pub mean: Option<String>,
    #[serde(default)]
    pub previous: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct CreateMarginOrderResponse {
    pub order_id: String,
    #[serde(default)]
    pub client_order_id: Option<String>,
    pub fill_count: String,
    pub remaining_count: String,
    #[serde(default)]
    pub average_fill_price: Option<String>,
    #[serde(default)]
    pub average_fee_paid: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct GetMarginOrderResponse {
    pub order: MarginOrder,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct GetMarginOrdersResponse {
    #[serde(
        default,
        deserialize_with = "crate::types::deserialize_null_as_empty_vec"
    )]
    pub orders: Vec<MarginOrder>,
    pub cursor: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct MarginOrder {
    pub order_id: String,
    pub user_id: String,
    /// Present when cancel, amend and decrease can target the order by
    /// subaccount number; omitted for managed isolated, ISV and swaps orders.
    #[serde(default)]
    pub subaccount: Option<u32>,
    pub client_order_id: String,
    pub ticker: String,
    pub side: BookSide,
    pub price: String,
    pub fill_count: String,
    pub remaining_count: String,
    pub last_update_reason: String,
    #[serde(default)]
    pub expiration_time: Option<String>,
    #[serde(default)]
    pub created_time: Option<String>,
    #[serde(default)]
    pub last_update_time: Option<String>,
    #[serde(default)]
    pub self_trade_prevention_type: Option<MarginSelfTradePreventionType>,
    #[serde(default)]
    pub cancel_order_on_pause: Option<bool>,
    #[serde(default)]
    pub order_group_id: Option<String>,
    #[serde(default)]
    pub order_source: Option<String>,
    #[serde(default)]
    pub order_reason: Option<MarginOrderReason>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct CancelMarginOrderResponse {
    pub order_id: String,
    #[serde(default)]
    pub client_order_id: Option<String>,
    pub reduced_by: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct DecreaseMarginOrderResponse {
    pub order_id: String,
    #[serde(default)]
    pub client_order_id: Option<String>,
    pub remaining_count: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct AmendMarginOrderResponse {
    pub order_id: String,
    #[serde(default)]
    pub client_order_id: Option<String>,
    #[serde(default)]
    pub remaining_count: Option<String>,
    #[serde(default)]
    pub fill_count: Option<String>,
    #[serde(default)]
    pub average_fill_price: Option<String>,
    #[serde(default)]
    pub average_fee_paid: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct GetMarginFillsResponse {
    #[serde(
        default,
        deserialize_with = "crate::types::deserialize_null_as_empty_vec"
    )]
    pub fills: Vec<MarginFill>,
    pub cursor: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct MarginFill {
    pub fill_id: String,
    pub order_id: String,
    pub is_taker: bool,
    pub side: BookSide,
    pub count: String,
    pub created_time: String,
    pub ticker: String,
    pub price: String,
    pub entry_price: String,
    pub fees: String,
    pub realized_pnl: String,
    #[serde(default)]
    pub order_source: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct GetMarginPositionsResponse {
    #[serde(
        default,
        deserialize_with = "crate::types::deserialize_null_as_empty_vec"
    )]
    pub positions: Vec<MarginPosition>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct MarginPosition {
    pub subaccount: u32,
    pub subaccount_type: MarginSubaccountType,
    pub market_ticker: String,
    pub position: String,
    pub entry_price: String,
    pub unrealized_pnl: String,
    #[serde(default)]
    pub margin_used: Option<String>,
    pub fees: String,
    #[serde(default)]
    pub roe: Option<f64>,
    pub is_portfolio: bool,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct GetMarginTradesResponse {
    #[serde(
        default,
        deserialize_with = "crate::types::deserialize_null_as_empty_vec"
    )]
    pub trades: Vec<MarginTrade>,
    pub cursor: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct MarginTrade {
    pub trade_id: String,
    pub ticker: String,
    pub count: String,
    pub price: String,
    pub created_time: String,
    pub taker_side: BookSide,
    /// Matched off-book as a block trade.
    pub is_block_trade: bool,
    /// From a market's opening auction. Auctions are published but not
    /// live: `Some(false)` today, `None` on a host that predates the field.
    #[serde(default)]
    pub is_auction_trade: Option<bool>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct NotionalRiskLimitResponse {
    pub default_notional_value_risk_limit: String,
    pub notional_value_risk_limits_by_market_ticker: BTreeMap<String, String>,
    pub total_current_usage: String,
    pub current_usage_by_market_ticker: BTreeMap<String, String>,
    #[serde(default)]
    pub member_notional_value_risk_limit: Option<String>,
    #[serde(default)]
    pub effective_account_notional_value_risk_limit: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct GetMarginBalanceResponse {
    #[serde(
        default,
        deserialize_with = "crate::types::deserialize_null_as_empty_vec"
    )]
    pub subaccount_balances: Vec<MarginSubaccountBalance>,
    /// Account-wide total; omitted for subaccount-restricted API keys.
    #[serde(default)]
    pub settled_funds: Option<String>,
}

/// Cash received or paid for one corporate action (cash dividend, special
/// dividend or cash spin-off). Stock split adjustments are not listed.
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct MarginCorporateActionPaymentHistoryEntry {
    /// The notice `id` in `GET /margin/corporate_actions`.
    pub corporate_action_id: String,
    /// `cash_dividend`, `special_dividend` or `spin_off`.
    #[serde(rename = "type")]
    pub action_type: String,
    pub market_ticker: String,
    pub payment_time: String,
    /// Gross amount before withholding; positive when received.
    pub payment_amount: String,
    /// Signed position the payment was computed on.
    pub quantity: String,
    #[serde(deserialize_with = "Option::deserialize")]
    pub subaccount_number: Option<u32>,
    pub subaccount_type: MarginSubaccountType,
    /// Subtract from `payment_amount` for the net cash amount.
    pub withholding_amount: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct GetMarginCorporateActionPaymentHistoryResponse {
    /// Newest first.
    pub payment_history: Vec<MarginCorporateActionPaymentHistoryEntry>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct MarginSubaccountBalance {
    pub subaccount: u32,
    pub subaccount_type: MarginSubaccountType,
    pub position_value: String,
    pub account_equity: String,
    pub maintenance_margin: String,
    pub initial_margin: String,
    pub resting_orders_margin: String,
    pub available_balance: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct GetMarginRiskResponse {
    pub total_position_notional: String,
    pub total_maintenance_margin: String,
    #[serde(
        default,
        deserialize_with = "crate::types::deserialize_null_as_empty_vec"
    )]
    pub positions: Vec<MarginRiskPosition>,
    #[serde(default)]
    pub account_leverage: Option<f64>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct MarginRiskPosition {
    pub subaccount: u32,
    pub subaccount_type: MarginSubaccountType,
    pub market_ticker: String,
    pub position: String,
    pub mark_price: String,
    pub position_notional: String,
    #[serde(default)]
    pub maintenance_margin_required: Option<String>,
    #[serde(default)]
    pub position_leverage: Option<f64>,
    #[serde(default)]
    pub estimated_liquidation_price: Option<String>,
    pub is_portfolio: bool,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct GetMarginRiskParametersResponse {
    pub liquidation_margin_ratio_threshold: f64,
    pub queue_entry_margin_ratio_threshold: f64,
    pub initial_margin_multiplier: BTreeMap<String, f64>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct GetMarginFundingHistoryResponse {
    #[serde(
        default,
        deserialize_with = "crate::types::deserialize_null_as_empty_vec"
    )]
    pub funding_history: Vec<MarginFundingHistoryEntry>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct MarginFundingHistoryEntry {
    pub market_ticker: String,
    pub funding_time: String,
    pub funding_rate: f64,
    pub mark_price: String,
    pub funding_amount: String,
    pub quantity: String,
    #[serde(default)]
    pub subaccount_number: Option<i64>,
    pub subaccount_type: MarginSubaccountType,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct GetMarginHistoricalFundingRatesResponse {
    #[serde(
        default,
        deserialize_with = "crate::types::deserialize_null_as_empty_vec"
    )]
    pub funding_rates: Vec<MarginFundingRate>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct MarginFundingRate {
    pub market_ticker: String,
    pub funding_time: String,
    pub funding_rate: f64,
    pub mark_price: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct GetMarginFundingRateEstimateResponse {
    pub next_funding_time: String,
    #[serde(default)]
    pub market_ticker: Option<String>,
    #[serde(default)]
    pub computed_time: Option<String>,
    #[serde(default)]
    pub funding_rate: Option<f64>,
    #[serde(default)]
    pub mark_price: Option<String>,
    #[serde(default)]
    pub premium_index: Option<String>,
    #[serde(default)]
    pub premium_index_ts: Option<String>,
}

use crate::rest::account::EmptyResponse;

// ---------------------------------------------------------------------------
// Endpoints
// ---------------------------------------------------------------------------

impl KalshiRestClient {
    /// Check if margin trading is enabled for the authenticated user.
    pub async fn get_margin_enabled(&self) -> Result<MarginEnabledResponse, KalshiError> {
        let path = Self::full_path("/margin/enabled");
        self.send(
            Method::GET,
            &path,
            Option::<&()>::None,
            Option::<&()>::None,
            true,
        )
        .await
    }

    /// Pass `None`, a status, or [`GetMarginMarketsParams`] to select tickers.
    pub async fn get_margin_markets(
        &self,
        params: impl Into<GetMarginMarketsParams>,
    ) -> Result<GetMarginMarketsResponse, KalshiError> {
        let path = Self::full_path("/margin/markets");
        let params = params.into();
        if params.tickers.as_ref().is_some_and(|t| t.len() > 100) {
            return Err(KalshiError::InvalidParams(
                "GET /margin/markets: tickers supports up to 100 tickers".to_string(),
            ));
        }
        self.send(
            Method::GET,
            &path,
            Some(&params),
            Option::<&()>::None,
            false,
        )
        .await
    }

    /// Cash received or paid for corporate actions over an inclusive UTC
    /// date range. **Requires auth.**
    pub async fn get_margin_corporate_action_payment_history(
        &self,
        params: GetMarginCorporateActionPaymentHistoryParams,
    ) -> Result<GetMarginCorporateActionPaymentHistoryResponse, KalshiError> {
        let path = Self::full_path("/margin/corporate_action_payment_history");
        self.send(Method::GET, &path, Some(&params), Option::<&()>::None, true)
            .await
    }

    pub async fn get_margin_market(
        &self,
        ticker: &str,
    ) -> Result<MarginMarketResponse, KalshiError> {
        let path = Self::full_path(&format!("/margin/markets/{ticker}"));
        self.send(
            Method::GET,
            &path,
            Option::<&()>::None,
            Option::<&()>::None,
            false,
        )
        .await
    }

    pub async fn get_margin_market_orderbook(
        &self,
        ticker: &str,
        params: GetMarginMarketOrderbookParams,
    ) -> Result<MarginOrderbookResponse, KalshiError> {
        let path = Self::full_path(&format!("/margin/markets/{ticker}/orderbook"));
        self.send(
            Method::GET,
            &path,
            Some(&params),
            Option::<&()>::None,
            false,
        )
        .await
    }

    pub async fn get_margin_market_candlesticks(
        &self,
        ticker: &str,
        params: GetMarginMarketCandlesticksParams,
    ) -> Result<GetMarginMarketCandlesticksResponse, KalshiError> {
        let path = Self::full_path(&format!("/margin/markets/{ticker}/candlesticks"));
        self.send(
            Method::GET,
            &path,
            Some(&params),
            Option::<&()>::None,
            false,
        )
        .await
    }

    pub async fn get_margin_orders(
        &self,
        params: GetMarginOrdersParams,
    ) -> Result<GetMarginOrdersResponse, KalshiError> {
        let path = Self::full_path("/margin/orders");
        self.send(Method::GET, &path, Some(&params), Option::<&()>::None, true)
            .await
    }

    pub async fn create_margin_order(
        &self,
        body: &CreateMarginOrderRequest,
    ) -> Result<CreateMarginOrderResponse, KalshiError> {
        let path = Self::full_path("/margin/orders");
        self.send(Method::POST, &path, Option::<&()>::None, Some(body), true)
            .await
    }

    pub async fn get_margin_order(
        &self,
        order_id: &str,
    ) -> Result<GetMarginOrderResponse, KalshiError> {
        let path = Self::full_path(&format!("/margin/orders/{order_id}"));
        self.send(
            Method::GET,
            &path,
            Option::<&()>::None,
            Option::<&()>::None,
            true,
        )
        .await
    }

    pub async fn cancel_margin_order(
        &self,
        order_id: &str,
        scope: impl Into<MarginWriteScope>,
    ) -> Result<CancelMarginOrderResponse, KalshiError> {
        let path = Self::full_path(&format!("/margin/orders/{order_id}"));
        let scope = scope.into();
        self.send(
            Method::DELETE,
            &path,
            Some(&scope),
            Option::<&()>::None,
            true,
        )
        .await
    }

    pub async fn decrease_margin_order(
        &self,
        order_id: &str,
        body: &DecreaseMarginOrderRequest,
        subaccount: Option<u32>,
    ) -> Result<DecreaseMarginOrderResponse, KalshiError> {
        let path = Self::full_path(&format!("/margin/orders/{order_id}/decrease"));
        #[derive(Serialize)]
        struct Q {
            #[serde(skip_serializing_if = "Option::is_none")]
            subaccount: Option<u32>,
        }
        self.send(
            Method::POST,
            &path,
            Some(&Q { subaccount }),
            Some(body),
            true,
        )
        .await
    }

    pub async fn amend_margin_order(
        &self,
        order_id: &str,
        body: &AmendMarginOrderRequest,
        subaccount: Option<u32>,
    ) -> Result<AmendMarginOrderResponse, KalshiError> {
        let path = Self::full_path(&format!("/margin/orders/{order_id}/amend"));
        #[derive(Serialize)]
        struct Q {
            #[serde(skip_serializing_if = "Option::is_none")]
            subaccount: Option<u32>,
        }
        self.send(
            Method::POST,
            &path,
            Some(&Q { subaccount }),
            Some(body),
            true,
        )
        .await
    }

    pub async fn get_margin_fills(
        &self,
        params: GetMarginFillsParams,
    ) -> Result<GetMarginFillsResponse, KalshiError> {
        let path = Self::full_path("/margin/fills");
        self.send(Method::GET, &path, Some(&params), Option::<&()>::None, true)
            .await
    }

    pub async fn get_margin_positions(
        &self,
        params: GetMarginPositionsParams,
    ) -> Result<GetMarginPositionsResponse, KalshiError> {
        let path = Self::full_path("/margin/positions");
        self.send(Method::GET, &path, Some(&params), Option::<&()>::None, true)
            .await
    }

    pub async fn get_margin_trades(
        &self,
        params: GetMarginTradesParams,
    ) -> Result<GetMarginTradesResponse, KalshiError> {
        let path = Self::full_path("/margin/trades");
        self.send(
            Method::GET,
            &path,
            Some(&params),
            Option::<&()>::None,
            false,
        )
        .await
    }

    pub async fn get_margin_balance(
        &self,
        compute_available_balance: Option<bool>,
    ) -> Result<GetMarginBalanceResponse, KalshiError> {
        let path = Self::full_path("/margin/balance");
        #[derive(Serialize)]
        struct Q {
            #[serde(skip_serializing_if = "Option::is_none")]
            compute_available_balance: Option<bool>,
        }
        self.send(
            Method::GET,
            &path,
            Some(&Q {
                compute_available_balance,
            }),
            Option::<&()>::None,
            true,
        )
        .await
    }

    pub async fn get_margin_risk(&self) -> Result<GetMarginRiskResponse, KalshiError> {
        let path = Self::full_path("/margin/risk");
        self.send(
            Method::GET,
            &path,
            Option::<&()>::None,
            Option::<&()>::None,
            true,
        )
        .await
    }

    pub async fn get_margin_risk_parameters(
        &self,
    ) -> Result<GetMarginRiskParametersResponse, KalshiError> {
        let path = Self::full_path("/margin/risk_parameters");
        self.send(
            Method::GET,
            &path,
            Option::<&()>::None,
            Option::<&()>::None,
            false,
        )
        .await
    }

    pub async fn get_margin_notional_risk_limit(
        &self,
    ) -> Result<NotionalRiskLimitResponse, KalshiError> {
        let path = Self::full_path("/margin/notional_risk_limit");
        self.send(
            Method::GET,
            &path,
            Option::<&()>::None,
            Option::<&()>::None,
            true,
        )
        .await
    }

    pub async fn get_margin_exchange_status(
        &self,
    ) -> Result<GetMarginExchangeStatusResponse, KalshiError> {
        let path = Self::full_path("/margin/exchange/status");
        self.send(
            Method::GET,
            &path,
            Option::<&()>::None,
            Option::<&()>::None,
            false,
        )
        .await
    }

    pub async fn get_perps_account_api_limits(
        &self,
    ) -> Result<crate::rest::account::GetAccountApiLimitsResponse, KalshiError> {
        let path = Self::full_path("/account/limits/perps");
        self.send(
            Method::GET,
            &path,
            Option::<&()>::None,
            Option::<&()>::None,
            true,
        )
        .await
    }

    pub async fn get_margin_funding_rate_estimate(
        &self,
        ticker: &str,
    ) -> Result<GetMarginFundingRateEstimateResponse, KalshiError> {
        let path = Self::full_path("/margin/funding_rates/estimate");
        #[derive(Serialize)]
        struct Q<'a> {
            ticker: &'a str,
        }
        self.send(
            Method::GET,
            &path,
            Some(&Q { ticker }),
            Option::<&()>::None,
            false,
        )
        .await
    }

    pub async fn get_margin_historical_funding_rates(
        &self,
        params: GetMarginHistoricalFundingRatesParams,
    ) -> Result<GetMarginHistoricalFundingRatesResponse, KalshiError> {
        let path = Self::full_path("/margin/funding_rates/historical");
        self.send(
            Method::GET,
            &path,
            Some(&params),
            Option::<&()>::None,
            false,
        )
        .await
    }

    pub async fn get_margin_funding_history(
        &self,
        params: GetMarginFundingHistoryParams,
    ) -> Result<GetMarginFundingHistoryResponse, KalshiError> {
        let path = Self::full_path("/margin/funding_history");
        self.send(Method::GET, &path, Some(&params), Option::<&()>::None, true)
            .await
    }

    pub async fn get_margin_order_groups(
        &self,
        subaccount: Option<u32>,
    ) -> Result<GetMarginOrderGroupsResponse, KalshiError> {
        let path = Self::full_path("/margin/order_groups");
        #[derive(Serialize)]
        struct Q {
            #[serde(skip_serializing_if = "Option::is_none")]
            subaccount: Option<u32>,
        }
        self.send(
            Method::GET,
            &path,
            Some(&Q { subaccount }),
            Option::<&()>::None,
            true,
        )
        .await
    }

    pub async fn create_margin_order_group(
        &self,
        body: &CreateMarginOrderGroupRequest,
    ) -> Result<CreateMarginOrderGroupResponse, KalshiError> {
        let path = Self::full_path("/margin/order_groups/create");
        let query = MarginWriteScope {
            subaccount: None,
            instrument_type: body.instrument_type,
        };
        self.send(Method::POST, &path, Some(&query), Some(body), true)
            .await
    }

    pub async fn get_margin_order_group(
        &self,
        order_group_id: &str,
        subaccount: Option<u32>,
    ) -> Result<GetMarginOrderGroupResponse, KalshiError> {
        let path = Self::full_path(&format!("/margin/order_groups/{order_group_id}"));
        #[derive(Serialize)]
        struct Q {
            #[serde(skip_serializing_if = "Option::is_none")]
            subaccount: Option<u32>,
        }
        self.send(
            Method::GET,
            &path,
            Some(&Q { subaccount }),
            Option::<&()>::None,
            true,
        )
        .await
    }

    pub async fn delete_margin_order_group(
        &self,
        order_group_id: &str,
        scope: impl Into<MarginWriteScope>,
    ) -> Result<EmptyResponse, KalshiError> {
        let path = Self::full_path(&format!("/margin/order_groups/{order_group_id}"));
        let scope = scope.into();
        self.send(
            Method::DELETE,
            &path,
            Some(&scope),
            Option::<&()>::None,
            true,
        )
        .await
    }

    pub async fn reset_margin_order_group(
        &self,
        order_group_id: &str,
        scope: impl Into<MarginWriteScope>,
    ) -> Result<EmptyResponse, KalshiError> {
        let path = Self::full_path(&format!("/margin/order_groups/{order_group_id}/reset"));
        let scope = scope.into();
        self.send(Method::PUT, &path, Some(&scope), Option::<&()>::None, true)
            .await
    }

    pub async fn trigger_margin_order_group(
        &self,
        order_group_id: &str,
        scope: impl Into<MarginWriteScope>,
    ) -> Result<EmptyResponse, KalshiError> {
        let path = Self::full_path(&format!("/margin/order_groups/{order_group_id}/trigger"));
        let scope = scope.into();
        self.send(Method::PUT, &path, Some(&scope), Option::<&()>::None, true)
            .await
    }

    pub async fn update_margin_order_group_limit(
        &self,
        order_group_id: &str,
        body: &UpdateMarginOrderGroupLimitRequest,
        scope: impl Into<MarginWriteScope>,
    ) -> Result<EmptyResponse, KalshiError> {
        let path = Self::full_path(&format!("/margin/order_groups/{order_group_id}/limit"));
        let scope = scope.into();
        self.send(Method::PUT, &path, Some(&scope), Some(body), true)
            .await
    }

    pub async fn create_margin_subaccount(
        &self,
    ) -> Result<crate::rest::account::CreateSubaccountResponse, KalshiError> {
        let path = Self::full_path("/portfolio/margin/subaccounts");
        self.send(
            Method::POST,
            &path,
            Option::<&()>::None,
            Option::<&()>::None,
            true,
        )
        .await
    }

    pub async fn apply_margin_subaccount_transfer(
        &self,
        body: &ApplyMarginSubaccountTransferRequest,
    ) -> Result<EmptyResponse, KalshiError> {
        let path = Self::full_path("/portfolio/margin/subaccounts/transfer");
        self.send(Method::POST, &path, Option::<&()>::None, Some(body), true)
            .await
    }
}

#[cfg(test)]
mod tests {
    use super::{
        AmendMarginOrderRequest, GetMarginOrderGroupResponse, GetMarginTradesParams,
        MarginFundingHistoryEntry, MarginMarket, MarginPosition, MarginPriceDistribution,
        MarginSubaccountType,
    };
    use crate::types::BookSide;

    #[test]
    fn margin_position_deserializes_nullable_margin_used_and_portfolio_flag() {
        let position: MarginPosition = serde_json::from_value(serde_json::json!({
            "subaccount": 2,
            "subaccount_type": "isolated",
            "market_ticker": "KXBTC-26JUN",
            "position": "1.25",
            "entry_price": "100.000000",
            "unrealized_pnl": "2.500000",
            "margin_used": null,
            "fees": "0.100000",
            "roe": null,
            "is_portfolio": true
        }))
        .unwrap();

        assert_eq!(position.margin_used, None);
        assert_eq!(position.roe, None);
        assert!(matches!(
            position.subaccount_type,
            MarginSubaccountType::Isolated
        ));
        assert_eq!(position.entry_price, "100.000000");
        assert!(position.is_portfolio);
    }

    #[test]
    fn margin_order_group_deserializes_order_ids() {
        let response: GetMarginOrderGroupResponse = serde_json::from_value(serde_json::json!({
            "is_auto_cancel_enabled": true,
            "contracts_limit_fp": "12.50",
            "orders": ["a", "b"],
            "exchange_index": 3
        }))
        .unwrap();

        assert_eq!(response.orders, vec!["a".to_string(), "b".to_string()]);
        assert!(response.is_auto_cancel_enabled);
        #[allow(deprecated)]
        {
            assert_eq!(response.exchange_index, Some(3));
        }
    }

    #[test]
    #[allow(deprecated)]
    fn margin_exchange_index_is_optional_deprecated() {
        let mut fixture = serde_json::json!({
            "ticker": "KXBTC", "status": "active", "title": "Bitcoin",
            "underlying_ticker": "BRTI", "reporting_contract_size": "1.000000",
            "minimum_quantity": "0.01",
            "contract_size": "1", "underlying_multiplier": "1", "tick_size": "0.01",
            "fractional_trading_enabled": false, "schedule": null,
            "market_version": 2, "funding_deadband": 0.0, "funding_cap": 0.1,
            "funding_limit_unit": "percentage",
            "funding_invalid_premium_handling": "exclude", "halt_sources": []
        });
        let market: MarginMarket = serde_json::from_value(fixture.clone()).unwrap();
        assert_eq!(market.exchange_index, None);
        fixture["exchange_index"] = 0.into();
        let market: MarginMarket = serde_json::from_value(fixture).unwrap();
        assert_eq!(market.exchange_index, Some(0));
    }

    #[test]
    fn margin_market_schedule_is_required_but_nullable_for_24_7_markets() {
        let mut fixture = serde_json::json!({
            "ticker": "KXBTC",
            "status": "active",
            "title": "Bitcoin",
            "underlying_ticker": "BRTI",
            "reporting_contract_size": "1.000000",
            "minimum_quantity": "0.01",
            "taker_long_volume_24h": "12.50",
            "contract_size": "1",
            "underlying_multiplier": "1",
            "tick_size": "0.010000",
            "fractional_trading_enabled": false,
            "schedule": {"is_open": true, "next_close_ts": 1760000000, "next_open_ts": null},
            "exchange_index": 0,
            "market_version": 2,
            "funding_deadband": 0.0,
            "funding_cap": 0.1,
            "funding_limit_unit": "percentage",
            "funding_invalid_premium_handling": "exclude",
            "halt_sources": [],
            "bid_size_fp": "2.50"
        });
        let market: MarginMarket = serde_json::from_value(fixture.clone()).unwrap();
        let schedule = market.schedule.expect("scheduled market");
        assert!(schedule.is_open);
        assert_eq!(schedule.next_close_ts, Some(1760000000));
        assert_eq!(schedule.next_open_ts, None);
        assert_eq!(schedule.is_pre_open, None);
        assert!(schedule.pre_open.is_none());
        assert_eq!(market.minimum_quantity, "0.01");
        assert_eq!(market.taker_long_volume_24h.as_deref(), Some("12.50"));
        assert_eq!(market.expiration_ts, None);
        assert_eq!(market.bid_size_fp.as_deref(), Some("2.50"));
        assert!(!market.fractional_trading_enabled);

        fixture["schedule"] = serde_json::json!({
            "is_open": false, "next_close_ts": null, "next_open_ts": 1760003600,
            "is_pre_open": true, "next_pre_open_ts": null,
            "pre_open": {"start_ts": 1760000000, "end_ts": 1760003600,
                         "reference_width_bps": 500, "top_of_book_width_bps": 5000}
        });
        let pre_open: MarginMarket = serde_json::from_value(fixture.clone()).unwrap();
        let schedule = pre_open.schedule.expect("pre-open market");
        assert_eq!(schedule.is_pre_open, Some(true));
        assert_eq!(schedule.pre_open.expect("session").end_ts, 1760003600);

        fixture["schedule"] = serde_json::Value::Null;
        let always_open: MarginMarket = serde_json::from_value(fixture.clone()).unwrap();
        assert!(always_open.schedule.is_none());
        assert_eq!(always_open.ticker, "KXBTC");

        fixture.as_object_mut().unwrap().remove("schedule");
        assert!(serde_json::from_value::<MarginMarket>(fixture).is_err());
    }

    #[test]
    fn nullable_historical_trade_prices_preserve_six_decimal_strings() {
        let price: MarginPriceDistribution = serde_json::from_value(serde_json::json!({
            "open": null, "low": null, "high": null, "close": null,
            "mean": null, "previous": "1.234567"
        }))
        .unwrap();
        assert_eq!(price.open, None);
        assert_eq!(price.previous.as_deref(), Some("1.234567"));
    }

    #[test]
    fn funding_history_accepts_nullable_subaccount_number() {
        let entry: MarginFundingHistoryEntry = serde_json::from_value(serde_json::json!({
            "market_ticker": "KXBTC",
            "funding_time": "2026-01-01T00:00:00Z",
            "funding_rate": 0.001,
            "mark_price": "100.000000",
            "funding_amount": "-0.000001",
            "quantity": "1.25",
            "subaccount_number": null,
            "subaccount_type": "auto_rebalance"
        }))
        .unwrap();
        assert_eq!(entry.subaccount_number, None);
        assert_eq!(entry.funding_amount, "-0.000001");
        assert!(matches!(
            entry.subaccount_type,
            MarginSubaccountType::AutoRebalance
        ));
    }

    #[test]
    fn amend_supports_market_id_and_explicit_expiry_removal() {
        let request = AmendMarginOrderRequest {
            ticker: None,
            market_id: Some("market-id".into()),
            instrument_type: None,
            side: BookSide::Bid,
            price: "1.2345".into(),
            count: "1.25".into(),
            client_order_id: None,
            updated_client_order_id: None,
            expiration_time: Some(0),
        };
        let value = serde_json::to_value(request).unwrap();
        assert_eq!(value["market_id"], "market-id");
        assert_eq!(value["expiration_time"], 0);
        assert!(value.get("ticker").is_none());
        let query = serde_json::to_value(GetMarginTradesParams::default()).unwrap();
        assert!(query.get("ticker").is_none());
    }

    #[test]
    fn write_scope_and_market_filters_serialize_as_published() {
        use super::{
            GetMarginMarketsParams, MarginInstrumentType, MarginMarketStatus, MarginWriteScope,
        };
        let plain: MarginWriteScope = Some(3).into();
        assert_eq!(
            serde_json::to_value(plain).unwrap(),
            serde_json::json!({ "subaccount": 3 })
        );
        let swap = MarginWriteScope {
            subaccount: None,
            instrument_type: Some(MarginInstrumentType::Swap),
        };
        assert_eq!(
            serde_json::to_value(swap).unwrap(),
            serde_json::json!({ "instrument_type": "swap" })
        );
        let none: GetMarginMarketsParams = None.into();
        assert_eq!(serde_json::to_value(none).unwrap(), serde_json::json!({}));
        let filtered = GetMarginMarketsParams {
            status: Some(MarginMarketStatus::Finalized),
            tickers: Some(vec!["KXBTCPERP".into(), "KXETHPERP".into()]),
        };
        assert_eq!(
            serde_json::to_value(filtered).unwrap(),
            serde_json::json!({ "status": "finalized", "tickers": "KXBTCPERP,KXETHPERP" })
        );
    }

    #[test]
    fn trades_orders_balances_and_payments_follow_december_2026_schemas() {
        use super::{
            GetMarginBalanceResponse, MarginCorporateActionPaymentHistoryEntry, MarginOrder,
            MarginTrade,
        };
        let trade = serde_json::json!({
            "trade_id": "t", "ticker": "KXSPCXPERP", "count": "0.01", "price": "3.1329",
            "created_time": "2026-12-24T16:19:49Z", "taker_side": "bid",
            "is_block_trade": false, "is_auction_trade": false
        });
        let parsed: MarginTrade = serde_json::from_value(trade.clone()).unwrap();
        assert!(!parsed.is_block_trade);
        assert_eq!(parsed.is_auction_trade, Some(false));
        let mut no_block = trade;
        no_block.as_object_mut().unwrap().remove("is_block_trade");
        assert!(serde_json::from_value::<MarginTrade>(no_block).is_err());

        let order: MarginOrder = serde_json::from_value(serde_json::json!({
            "order_id": "o", "user_id": "u", "subaccount": 0, "client_order_id": "c",
            "ticker": "T", "side": "ask", "last_update_reason": "PostOnlyCrossCancel",
            "price": "1.0000", "fill_count": "0.00", "remaining_count": "0.00"
        }))
        .unwrap();
        assert_eq!(order.subaccount, Some(0));

        let restricted: GetMarginBalanceResponse =
            serde_json::from_value(serde_json::json!({ "subaccount_balances": [] })).unwrap();
        assert_eq!(restricted.settled_funds, None);

        let payment: MarginCorporateActionPaymentHistoryEntry =
            serde_json::from_value(serde_json::json!({
                "corporate_action_id": "ca", "type": "cash_dividend",
                "market_ticker": "KXAAPLPERP", "payment_time": "2026-11-20T21:00:00Z",
                "payment_amount": "-1.250000", "quantity": "-5.00",
                "subaccount_number": null, "subaccount_type": "swaps",
                "withholding_amount": "0.000000"
            }))
            .unwrap();
        assert_eq!(payment.subaccount_type, MarginSubaccountType::Swaps);
        assert_eq!(payment.action_type, "cash_dividend");
        assert_eq!(
            serde_json::from_value::<MarginSubaccountType>(serde_json::json!("later")).unwrap(),
            MarginSubaccountType::Unknown
        );
    }

    /// Compile-time check: pre-0.12 argument forms still infer.
    #[allow(dead_code)]
    async fn legacy_argument_forms_still_compile(client: &crate::rest::KalshiRestClient) {
        let _ = client.get_margin_markets(None).await;
        let _ = client.cancel_margin_order("order", None).await;
        let _ = client.cancel_margin_order("order", Some(3)).await;
        let _ = client.reset_margin_order_group("group", None).await;
    }
}
