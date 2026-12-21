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
    /// Omit for all trades; `true` for block trades only, `false` for book trades only.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_block_trade: Option<bool>,
}

/// Filters for `GET /margin/markets`.
#[derive(Debug, Clone, Default)]
pub struct GetMarginMarketsParams {
    pub status: Option<MarginMarketStatus>,
    /// Up to 100 tickers, sent as one comma-separated value. Tickers that are
    /// not perps markets are ignored by the exchange.
    pub tickers: Option<Vec<String>>,
}

/// Filters for `GET /margin/corporate_action_payment_history`. Dates are
/// inclusive UTC `YYYY-MM-DD` values.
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
    pub side: BookSide,
    pub price: String,
    pub count: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub client_order_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_client_order_id: Option<String>,
    /// Omit to preserve the expiry, or set to zero to remove it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expiration_time: Option<i64>,
}

#[derive(Debug, Clone, Serialize)]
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

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MarginMarketStatus {
    Inactive,
    Active,
    Finalized,
    /// A status this crate does not know yet. Do not send it as a filter.
    #[serde(other)]
    Unknown,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MarginOrderReason {
    Liquidation,
    TakeProfitStopLoss,
    AutoRebalance,
}

/// How a margin subaccount is margined.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MarginSubaccountType {
    /// The primary account and numbered subaccounts.
    Cross,
    Isolated,
    /// Shares its market's isolated subaccount number.
    AutoRebalance,
    /// A market's isolated subaccount (numbers 64 through 4095).
    ManagedIsolated,
    /// A cross-margined swaps wallet; its `subaccount` is the swaps code (1-63).
    Swaps,
    /// A type this crate does not know yet.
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
    /// The stock ticker for stock perps, otherwise the tracked index or feed
    /// symbol. Empty when the market has no underlying.
    #[serde(default)]
    pub underlying_ticker: Option<String>,
    /// RFC 3339 scheduled expiration; omitted for markets without one.
    #[serde(default)]
    pub expiration_ts: Option<String>,
    pub contract_size: String,
    /// Contract size in the filed product specification, in `contract_size`
    /// units. One reporting contract is `reporting_contract_size / contract_size` contracts.
    #[serde(default)]
    pub reporting_contract_size: Option<String>,
    pub underlying_multiplier: String,
    pub tick_size: String,
    pub fractional_trading_enabled: bool,
    /// Minimum order quantity in contracts.
    #[serde(default)]
    pub minimum_quantity: Option<String>,
    /// Null for markets that trade around the clock, except while one is in a
    /// pre-open session, halted or waiting for its first open.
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

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct MarginMarketSchedule {
    pub is_open: bool,
    #[serde(default)]
    pub next_close_ts: Option<i64>,
    #[serde(default)]
    pub next_open_ts: Option<i64>,
    /// Whether pre-open order rules apply now: resting limit orders can be
    /// placed, amended and canceled but nothing executes. Defaults to false
    /// when absent (responses captured before the pre-open rollout).
    #[serde(default)]
    pub is_pre_open: bool,
    /// Unix seconds; null once the session has started or when none is scheduled.
    #[serde(default)]
    pub next_pre_open_ts: Option<i64>,
    /// Null when no session is scheduled or the pre-open data could not be read.
    #[serde(default)]
    pub pre_open: Option<MarginMarketPreOpen>,
}

/// The pre-open session a market has entered, otherwise the earliest
/// scheduled one that has not ended. Timestamps are Unix seconds.
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct MarginMarketPreOpen {
    pub start_ts: i64,
    pub end_ts: i64,
    /// Band width around the reference price, in basis points; 0 means no band.
    pub reference_width_bps: i64,
    /// Band width around the opposite side's best price, in basis points; 0 means no band.
    pub top_of_book_width_bps: i64,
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
    pub ask: MarginAskDistribution,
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

/// Ask-quote OHLC. Every key is required, but a value is null when the
/// orderbook had no asks.
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct MarginAskDistribution {
    #[serde(deserialize_with = "Option::deserialize")]
    pub open: Option<String>,
    #[serde(deserialize_with = "Option::deserialize")]
    pub low: Option<String>,
    #[serde(deserialize_with = "Option::deserialize")]
    pub high: Option<String>,
    #[serde(deserialize_with = "Option::deserialize")]
    pub close: Option<String>,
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
    /// Present (0 for primary, 1-63 for numbered) when cancel, amend and
    /// decrease can target the order by subaccount number; omitted for managed
    /// isolated, ISV and swaps orders.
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
    /// True for trades matched off-book as block trades. `None` only when the
    /// field is absent from an older capture.
    #[serde(default)]
    pub is_block_trade: Option<bool>,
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
    /// Account-wide total; omitted for API keys restricted to one subaccount.
    #[serde(default)]
    pub settled_funds: Option<String>,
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

#[derive(Debug, Serialize)]
struct MarginMarketsQuery<'a> {
    #[serde(skip_serializing_if = "Option::is_none")]
    status: Option<&'a MarginMarketStatus>,
    #[serde(skip_serializing_if = "Option::is_none")]
    tickers: Option<String>,
}

fn margin_markets_query(
    params: &GetMarginMarketsParams,
) -> Result<MarginMarketsQuery<'_>, KalshiError> {
    if matches!(params.status, Some(MarginMarketStatus::Unknown)) {
        return Err(KalshiError::InvalidParams(
            "get_margin_markets: status Unknown is not a valid filter".into(),
        ));
    }
    let tickers = match params.tickers.as_deref() {
        None => None,
        Some(tickers) => {
            if tickers.is_empty() || tickers.len() > 100 {
                return Err(KalshiError::InvalidParams(
                    "get_margin_markets: tickers must contain 1 to 100 entries".into(),
                ));
            }
            if tickers.iter().any(|t| t.is_empty() || t.contains(',')) {
                return Err(KalshiError::InvalidParams(
                    "get_margin_markets: tickers must be non-empty and contain no commas".into(),
                ));
            }
            Some(tickers.join(","))
        }
    };
    Ok(MarginMarketsQuery {
        status: params.status.as_ref(),
        tickers,
    })
}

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

    pub async fn get_margin_markets(
        &self,
        status: Option<MarginMarketStatus>,
    ) -> Result<GetMarginMarketsResponse, KalshiError> {
        self.get_margin_markets_with_params(GetMarginMarketsParams {
            status,
            tickers: None,
        })
        .await
    }

    /// Lists margin markets filtered by status and/or up to 100 tickers.
    /// `tickers` is encoded as the OpenAPI form-style, non-exploded list.
    pub async fn get_margin_markets_with_params(
        &self,
        params: GetMarginMarketsParams,
    ) -> Result<GetMarginMarketsResponse, KalshiError> {
        let path = Self::full_path("/margin/markets");
        self.send(
            Method::GET,
            &path,
            Some(&margin_markets_query(&params)?),
            Option::<&()>::None,
            false,
        )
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
        subaccount: Option<u32>,
    ) -> Result<CancelMarginOrderResponse, KalshiError> {
        let path = Self::full_path(&format!("/margin/orders/{order_id}"));
        #[derive(Serialize)]
        struct Q {
            #[serde(skip_serializing_if = "Option::is_none")]
            subaccount: Option<u32>,
        }
        self.send(
            Method::DELETE,
            &path,
            Some(&Q { subaccount }),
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
        self.send(Method::POST, &path, Option::<&()>::None, Some(body), true)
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
        subaccount: Option<u32>,
    ) -> Result<EmptyResponse, KalshiError> {
        let path = Self::full_path(&format!("/margin/order_groups/{order_group_id}"));
        #[derive(Serialize)]
        struct Q {
            #[serde(skip_serializing_if = "Option::is_none")]
            subaccount: Option<u32>,
        }
        self.send(
            Method::DELETE,
            &path,
            Some(&Q { subaccount }),
            Option::<&()>::None,
            true,
        )
        .await
    }

    pub async fn reset_margin_order_group(
        &self,
        order_group_id: &str,
        subaccount: Option<u32>,
    ) -> Result<EmptyResponse, KalshiError> {
        let path = Self::full_path(&format!("/margin/order_groups/{order_group_id}/reset"));
        #[derive(Serialize)]
        struct Q {
            #[serde(skip_serializing_if = "Option::is_none")]
            subaccount: Option<u32>,
        }
        self.send(
            Method::PUT,
            &path,
            Some(&Q { subaccount }),
            Option::<&()>::None,
            true,
        )
        .await
    }

    pub async fn trigger_margin_order_group(
        &self,
        order_group_id: &str,
        subaccount: Option<u32>,
    ) -> Result<EmptyResponse, KalshiError> {
        let path = Self::full_path(&format!("/margin/order_groups/{order_group_id}/trigger"));
        #[derive(Serialize)]
        struct Q {
            #[serde(skip_serializing_if = "Option::is_none")]
            subaccount: Option<u32>,
        }
        self.send(
            Method::PUT,
            &path,
            Some(&Q { subaccount }),
            Option::<&()>::None,
            true,
        )
        .await
    }

    pub async fn update_margin_order_group_limit(
        &self,
        order_group_id: &str,
        body: &UpdateMarginOrderGroupLimitRequest,
        subaccount: Option<u32>,
    ) -> Result<EmptyResponse, KalshiError> {
        let path = Self::full_path(&format!("/margin/order_groups/{order_group_id}/limit"));
        #[derive(Serialize)]
        struct Q {
            #[serde(skip_serializing_if = "Option::is_none")]
            subaccount: Option<u32>,
        }
        self.send(
            Method::PUT,
            &path,
            Some(&Q { subaccount }),
            Some(body),
            true,
        )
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
        AmendMarginOrderRequest, GetMarginBalanceResponse, GetMarginMarketsParams,
        GetMarginOrderGroupResponse, GetMarginTradesParams, MarginFundingHistoryEntry,
        MarginMarket, MarginMarketCandlestick, MarginMarketStatus, MarginOrder, MarginPosition,
        MarginPriceDistribution, MarginSubaccountType, MarginTrade, margin_markets_query,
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
        assert_eq!(market.bid_size_fp.as_deref(), Some("2.50"));
        assert!(!market.fractional_trading_enabled);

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

    fn market_fixture() -> serde_json::Value {
        serde_json::json!({
            "ticker": "KXBTCPERP", "status": "active", "title": "Bitcoin",
            "underlying_ticker": "BRTI",
            "contract_size": "0.000100", "reporting_contract_size": "1.000000",
            "underlying_multiplier": "1", "tick_size": "0.01",
            "fractional_trading_enabled": true, "minimum_quantity": "1.00",
            "schedule": null, "exchange_index": 0,
            "market_version": 2, "funding_deadband": 0.0, "funding_cap": 0.1,
            "funding_limit_unit": "percentage",
            "funding_invalid_premium_handling": "dampen", "halt_sources": []
        })
    }

    #[test]
    fn margin_market_reads_december_additions_and_tolerates_their_absence() {
        let mut fixture = market_fixture();
        fixture["expiration_ts"] = "2027-01-01T00:00:00Z".into();
        fixture["taker_long_volume_24h"] = "12.00".into();
        fixture["taker_short_volume_24h"] = "7.50".into();
        fixture["image_url"] = "https://example.test/btc.webp".into();
        let market: MarginMarket = serde_json::from_value(fixture.clone()).unwrap();
        assert_eq!(market.underlying_ticker.as_deref(), Some("BRTI"));
        assert_eq!(market.reporting_contract_size.as_deref(), Some("1.000000"));
        assert_eq!(market.minimum_quantity.as_deref(), Some("1.00"));
        assert_eq!(
            market.expiration_ts.as_deref(),
            Some("2027-01-01T00:00:00Z")
        );
        assert_eq!(market.taker_long_volume_24h.as_deref(), Some("12.00"));
        assert_eq!(market.taker_short_volume_24h.as_deref(), Some("7.50"));
        assert!(market.image_url.is_some());
        assert_eq!(market.funding_invalid_premium_handling, "dampen");

        // Responses captured before these fields were published still decode.
        for field in [
            "underlying_ticker",
            "reporting_contract_size",
            "minimum_quantity",
            "expiration_ts",
            "taker_long_volume_24h",
            "taker_short_volume_24h",
            "image_url",
        ] {
            fixture.as_object_mut().unwrap().remove(field);
        }
        let market: MarginMarket = serde_json::from_value(fixture).unwrap();
        assert!(market.underlying_ticker.is_none());
        assert!(market.reporting_contract_size.is_none());
        assert!(market.minimum_quantity.is_none());
        assert!(market.expiration_ts.is_none());
    }

    #[test]
    fn margin_market_schedule_reads_pre_open_session_and_defaults_when_absent() {
        let mut fixture = market_fixture();
        fixture["schedule"] = serde_json::json!({
            "is_open": false, "next_close_ts": null, "next_open_ts": 1792000900,
            "is_pre_open": true, "next_pre_open_ts": null,
            "pre_open": {
                "start_ts": 1792000840, "end_ts": 1792000900,
                "reference_width_bps": 5000, "top_of_book_width_bps": 0
            }
        });
        let market: MarginMarket = serde_json::from_value(fixture.clone()).unwrap();
        let schedule = market.schedule.unwrap();
        assert!(schedule.is_pre_open && !schedule.is_open);
        assert_eq!(schedule.next_pre_open_ts, None);
        let pre_open = schedule.pre_open.unwrap();
        assert_eq!(
            (pre_open.start_ts, pre_open.end_ts),
            (1792000840, 1792000900)
        );
        assert_eq!(pre_open.reference_width_bps, 5000);
        assert_eq!(pre_open.top_of_book_width_bps, 0);

        fixture["schedule"] = serde_json::json!({
            "is_open": true, "next_close_ts": 1792000000, "next_open_ts": null,
            "is_pre_open": false, "next_pre_open_ts": 1792003600, "pre_open": null
        });
        let schedule = serde_json::from_value::<MarginMarket>(fixture.clone())
            .unwrap()
            .schedule
            .unwrap();
        assert!(!schedule.is_pre_open);
        assert_eq!(schedule.next_pre_open_ts, Some(1792003600));
        assert!(schedule.pre_open.is_none());

        // Pre-rollout shape: none of the pre-open keys.
        fixture["schedule"] =
            serde_json::json!({"is_open": true, "next_close_ts": 1, "next_open_ts": null});
        let schedule = serde_json::from_value::<MarginMarket>(fixture.clone())
            .unwrap()
            .schedule
            .unwrap();
        assert!(!schedule.is_pre_open);
        assert!(schedule.next_pre_open_ts.is_none() && schedule.pre_open.is_none());

        // A present session must carry all four published fields.
        fixture["schedule"]["pre_open"] = serde_json::json!({"start_ts": 1, "end_ts": 2});
        assert!(serde_json::from_value::<MarginMarket>(fixture).is_err());
    }

    #[test]
    fn margin_status_and_subaccount_type_cover_published_and_future_values() {
        for (wire, expected) in [
            ("inactive", MarginMarketStatus::Inactive),
            ("active", MarginMarketStatus::Active),
            ("finalized", MarginMarketStatus::Finalized),
            ("some_future_status", MarginMarketStatus::Unknown),
        ] {
            let parsed: MarginMarketStatus =
                serde_json::from_value(serde_json::json!(wire)).unwrap();
            assert_eq!(
                std::mem::discriminant(&parsed),
                std::mem::discriminant(&expected)
            );
        }
        assert_eq!(
            serde_json::to_value(MarginMarketStatus::Finalized).unwrap(),
            "finalized"
        );
        for (wire, expected) in [
            ("cross", MarginSubaccountType::Cross),
            ("isolated", MarginSubaccountType::Isolated),
            ("auto_rebalance", MarginSubaccountType::AutoRebalance),
            ("managed_isolated", MarginSubaccountType::ManagedIsolated),
            ("swaps", MarginSubaccountType::Swaps),
            ("some_future_type", MarginSubaccountType::Unknown),
        ] {
            let parsed: MarginSubaccountType =
                serde_json::from_value(serde_json::json!(wire)).unwrap();
            assert_eq!(
                std::mem::discriminant(&parsed),
                std::mem::discriminant(&expected)
            );
        }
    }

    #[test]
    fn margin_markets_query_joins_tickers_and_rejects_invalid_filters() {
        let params = GetMarginMarketsParams {
            status: Some(MarginMarketStatus::Active),
            tickers: Some(vec!["KXBTCPERP".into(), "KXETHPERP".into()]),
        };
        let query = margin_markets_query(&params).unwrap();
        assert_eq!(
            serde_json::to_value(&query).unwrap(),
            serde_json::json!({"status":"active","tickers":"KXBTCPERP,KXETHPERP"})
        );
        let params = GetMarginMarketsParams::default();
        let empty = margin_markets_query(&params).unwrap();
        assert_eq!(serde_json::to_value(&empty).unwrap(), serde_json::json!({}));
        for bad in [
            GetMarginMarketsParams {
                status: Some(MarginMarketStatus::Unknown),
                tickers: None,
            },
            GetMarginMarketsParams {
                status: None,
                tickers: Some(vec![]),
            },
            GetMarginMarketsParams {
                status: None,
                tickers: Some(vec!["A,B".into()]),
            },
            GetMarginMarketsParams {
                status: None,
                tickers: Some(vec!["T".to_string(); 101]),
            },
        ] {
            assert!(margin_markets_query(&bad).is_err());
        }
    }

    #[test]
    fn margin_order_trade_and_balance_optional_fields() {
        let mut order = serde_json::json!({
            "order_id": "o", "user_id": "u", "client_order_id": "c", "ticker": "T",
            "side": "bid", "price": "1.00", "fill_count": "0", "remaining_count": "1",
            "last_update_reason": ""
        });
        let parsed: MarginOrder = serde_json::from_value(order.clone()).unwrap();
        assert_eq!(parsed.subaccount, None);
        order["subaccount"] = 0.into();
        let parsed: MarginOrder = serde_json::from_value(order).unwrap();
        assert_eq!(parsed.subaccount, Some(0));

        let mut trade = serde_json::json!({
            "trade_id": "t", "ticker": "T", "count": "1", "price": "1.00",
            "created_time": "2026-12-01T00:00:00Z", "taker_side": "ask",
            "is_block_trade": true
        });
        let parsed: MarginTrade = serde_json::from_value(trade.clone()).unwrap();
        assert_eq!(parsed.is_block_trade, Some(true));
        trade.as_object_mut().unwrap().remove("is_block_trade");
        let parsed: MarginTrade = serde_json::from_value(trade).unwrap();
        assert_eq!(parsed.is_block_trade, None);
        let query = serde_json::to_value(GetMarginTradesParams {
            is_block_trade: Some(false),
            ..Default::default()
        })
        .unwrap();
        assert_eq!(query, serde_json::json!({"is_block_trade": false}));

        let balance = serde_json::json!({"subaccount_balances": [{
            "subaccount": 3, "subaccount_type": "swaps", "position_value": "0",
            "account_equity": "1", "maintenance_margin": "0", "initial_margin": "0",
            "resting_orders_margin": "0", "available_balance": "1"
        }]});
        let restricted: GetMarginBalanceResponse = serde_json::from_value(balance.clone()).unwrap();
        assert_eq!(restricted.settled_funds, None);
        assert!(matches!(
            restricted.subaccount_balances[0].subaccount_type,
            MarginSubaccountType::Swaps
        ));
        let mut full = balance;
        full["settled_funds"] = "12.3400".into();
        let full: GetMarginBalanceResponse = serde_json::from_value(full).unwrap();
        assert_eq!(full.settled_funds.as_deref(), Some("12.3400"));
    }

    #[test]
    fn candlestick_ask_values_are_required_but_nullable() {
        let mut candle = serde_json::json!({
            "end_period_ts": 1,
            "bid": {"open": "1", "low": "1", "high": "1", "close": "1"},
            "ask": {"open": null, "low": null, "high": "2", "close": null},
            "price": {"open": null, "low": null, "high": null, "close": null,
                      "mean": null, "previous": null},
            "volume": "0", "volume_notional_value_dollars": "0",
            "open_interest": "0", "open_interest_notional_value_dollars": "0"
        });
        let parsed: MarginMarketCandlestick = serde_json::from_value(candle.clone()).unwrap();
        assert_eq!(parsed.ask.open, None);
        assert_eq!(parsed.ask.high.as_deref(), Some("2"));
        candle["ask"].as_object_mut().unwrap().remove("close");
        assert!(serde_json::from_value::<MarginMarketCandlestick>(candle).is_err());
    }
}
