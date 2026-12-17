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

/// Filters for `GET /margin/markets`.
#[derive(Debug, Clone, Default, Serialize)]
pub struct GetMarginMarketsParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<MarginMarketStatus>,
    /// Up to 100 market tickers, sent as one comma-separated value. Combines
    /// with `status`; tickers that are not perps markets are ignored.
    #[serde(
        skip_serializing_if = "Option::is_none",
        serialize_with = "serialize_comma_separated"
    )]
    pub tickers: Option<Vec<String>>,
}

fn serialize_comma_separated<S: serde::Serializer>(
    values: &Option<Vec<String>>,
    serializer: S,
) -> Result<S::Ok, S::Error> {
    match values {
        Some(values) => serializer.serialize_str(&values.join(",")),
        None => serializer.serialize_none(),
    }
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
    /// `true` returns only block trades, `false` only orderbook trades.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_block_trade: Option<bool>,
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
    /// Required: send the current price to keep it. Native markets reject an
    /// explicit `"0.0000"`, which requests a price change.
    pub price: String,
    /// Required: the updated total quantity, including any fills.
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
    /// An auto-rebalanced isolated position; shares its market's isolated subaccount number.
    AutoRebalance,
    /// A market's isolated subaccount (64-4095); reported as `isolated` before December 2026.
    ManagedIsolated,
    /// A cross-margined swaps wallet; its `subaccount` is the swaps code (1-63),
    /// separate from the numbered subaccounts.
    Swaps,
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
    /// The stock ticker for stock perps, otherwise the index or product symbol.
    pub underlying_ticker: String,
    /// Scheduled expiration (RFC 3339); omitted for markets without one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expiration_ts: Option<String>,
    pub contract_size: String,
    /// Size of the contract in the filed product specification, in
    /// `contract_size` units; one reporting contract is
    /// `reporting_contract_size / contract_size` contracts.
    pub reporting_contract_size: String,
    pub underlying_multiplier: String,
    pub tick_size: String,
    pub fractional_trading_enabled: bool,
    /// Minimum order quantity in contracts.
    pub minimum_quantity: String,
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
    #[serde(default)]
    pub volume_24h_notional_value_dollars: Option<String>,
    /// Contracts traded in the last 24 hours where the taker was the buyer.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub taker_long_volume_24h: Option<String>,
    /// Contracts traded in the last 24 hours where the taker was the seller.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub taker_short_volume_24h: Option<String>,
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
    #[serde(default, skip_serializing_if = "Option::is_none")]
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
    /// Whether pre-open order rules apply now. Spec-required, but pre-open
    /// sessions are not live yet, so an absent flag stays `None`.
    #[serde(default)]
    pub is_pre_open: Option<bool>,
    /// Start of the next pre-open session; null once it has started or when none is scheduled.
    #[serde(default)]
    pub next_pre_open_ts: Option<i64>,
    /// The session the market is in, otherwise the earliest that has not ended.
    #[serde(default)]
    pub pre_open: Option<MarginMarketPreOpen>,
}

/// A pre-open session: orders can rest but nothing executes. Timestamps are Unix seconds.
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct MarginMarketPreOpen {
    pub start_ts: i64,
    pub end_ts: i64,
    /// Band width around the reference price, in basis points.
    pub reference_width_bps: i64,
    /// Band width around the opposite side's best price, in basis points.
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

/// Ask quotes; every field is required but null when the book had no asks.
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
    /// Present when cancel, amend and decrease can target the order by
    /// subaccount number; omitted for managed isolated, ISV and swaps orders.
    #[serde(default, skip_serializing_if = "Option::is_none")]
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
    /// True when the trade was matched off book as a block trade.
    pub is_block_trade: bool,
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
    #[serde(default, skip_serializing_if = "Option::is_none")]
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

    /// Lists perps markets filtered by status and/or up to 100 tickers.
    pub async fn get_margin_markets_with_params(
        &self,
        params: GetMarginMarketsParams,
    ) -> Result<GetMarginMarketsResponse, KalshiError> {
        let path = Self::full_path("/margin/markets");
        self.send(
            Method::GET,
            &path,
            Some(&params),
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
        MarginPriceDistribution, MarginSubaccountType, MarginTrade,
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
            "underlying_ticker": "BTC", "reporting_contract_size": "1.000000",
            "minimum_quantity": "1.00",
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
            "underlying_ticker": "BTC",
            "contract_size": "0.000100",
            "reporting_contract_size": "1.000000",
            "minimum_quantity": "1.00",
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
        // Pre-open sessions are not live; absent fields are not fabricated.
        assert_eq!(schedule.is_pre_open, None);
        assert!(schedule.pre_open.is_none());
        assert_eq!(market.underlying_ticker, "BTC");
        assert_eq!(market.reporting_contract_size, "1.000000");
        assert_eq!(market.minimum_quantity, "1.00");
        assert!(market.expiration_ts.is_none());
        assert!(market.taker_long_volume_24h.is_none());
        assert_eq!(market.bid_size_fp.as_deref(), Some("2.50"));
        assert!(!market.fractional_trading_enabled);

        fixture["schedule"] = serde_json::Value::Null;
        let always_open: MarginMarket = serde_json::from_value(fixture.clone()).unwrap();
        assert!(always_open.schedule.is_none());
        assert_eq!(always_open.ticker, "KXBTC");

        fixture["schedule"] = serde_json::json!({
            "is_open": false, "next_close_ts": null, "next_open_ts": 1760000900,
            "is_pre_open": true, "next_pre_open_ts": null,
            "pre_open": {"start_ts": 1760000840, "end_ts": 1760000900,
                "reference_width_bps": 1000, "top_of_book_width_bps": 5000}
        });
        fixture["status"] = "finalized".into();
        fixture["expiration_ts"] = "2026-12-31T21:00:00Z".into();
        fixture["taker_long_volume_24h"] = "10.00".into();
        fixture["taker_short_volume_24h"] = "12.00".into();
        fixture["image_url"] = "https://example.com/btc.png".into();
        let pre_open: MarginMarket = serde_json::from_value(fixture.clone()).unwrap();
        assert!(matches!(pre_open.status, MarginMarketStatus::Finalized));
        let schedule = pre_open.schedule.expect("pre-open schedule");
        assert_eq!(schedule.is_pre_open, Some(true));
        assert_eq!(schedule.next_pre_open_ts, None);
        let session = schedule.pre_open.expect("session");
        assert_eq!((session.start_ts, session.end_ts), (1760000840, 1760000900));
        assert_eq!(session.top_of_book_width_bps, 5000);
        assert_eq!(
            pre_open.expiration_ts.as_deref(),
            Some("2026-12-31T21:00:00Z")
        );
        assert_eq!(pre_open.taker_short_volume_24h.as_deref(), Some("12.00"));
        assert!(pre_open.image_url.is_some());

        for required in [
            "schedule",
            "underlying_ticker",
            "reporting_contract_size",
            "minimum_quantity",
        ] {
            let mut missing = fixture.clone();
            missing.as_object_mut().unwrap().remove(required);
            assert!(
                serde_json::from_value::<MarginMarket>(missing).is_err(),
                "{required}"
            );
        }
        // The retired `closed` status is no longer part of the published enum.
        fixture["status"] = "closed".into();
        assert!(serde_json::from_value::<MarginMarket>(fixture).is_err());
    }

    #[test]
    fn market_filters_serialize_tickers_as_one_comma_separated_value() {
        let query = serde_json::to_value(GetMarginMarketsParams {
            status: Some(MarginMarketStatus::Active),
            tickers: Some(vec!["KXBTCPERP".into(), "KXETHPERP".into()]),
        })
        .unwrap();
        assert_eq!(
            query,
            serde_json::json!({"status": "active", "tickers": "KXBTCPERP,KXETHPERP"})
        );
        assert_eq!(
            serde_json::to_value(GetMarginMarketsParams::default()).unwrap(),
            serde_json::json!({})
        );
        let trades = serde_json::to_value(GetMarginTradesParams {
            is_block_trade: Some(true),
            ..Default::default()
        })
        .unwrap();
        assert_eq!(trades, serde_json::json!({"is_block_trade": true}));
    }

    #[test]
    fn december_subaccount_vocabulary_and_optional_account_fields() {
        for (wire, expected_managed) in [("managed_isolated", true), ("swaps", false)] {
            let position: MarginPosition = serde_json::from_value(serde_json::json!({
                "subaccount": 64, "subaccount_type": wire, "market_ticker": "T",
                "position": "1.00", "entry_price": "1.00", "unrealized_pnl": "0.00",
                "fees": "0.00", "is_portfolio": false
            }))
            .unwrap();
            assert_eq!(
                matches!(
                    position.subaccount_type,
                    MarginSubaccountType::ManagedIsolated
                ),
                expected_managed
            );
            assert_eq!(
                matches!(position.subaccount_type, MarginSubaccountType::Swaps),
                !expected_managed
            );
        }

        // Subaccount-restricted keys omit the account-wide total.
        let restricted: GetMarginBalanceResponse =
            serde_json::from_value(serde_json::json!({"subaccount_balances": []})).unwrap();
        assert_eq!(restricted.settled_funds, None);
        let full: GetMarginBalanceResponse = serde_json::from_value(
            serde_json::json!({"subaccount_balances": [], "settled_funds": "12.340000"}),
        )
        .unwrap();
        assert_eq!(full.settled_funds.as_deref(), Some("12.340000"));

        let mut order = serde_json::json!({
            "order_id": "o", "user_id": "u", "client_order_id": "c", "ticker": "T",
            "side": "bid", "price": "1.00", "fill_count": "0.00",
            "remaining_count": "1.00", "last_update_reason": ""
        });
        let parsed: MarginOrder = serde_json::from_value(order.clone()).unwrap();
        assert_eq!(parsed.subaccount, None);
        order["subaccount"] = 0.into();
        let parsed: MarginOrder = serde_json::from_value(order).unwrap();
        assert_eq!(parsed.subaccount, Some(0));

        let mut trade = serde_json::json!({
            "trade_id": "t", "ticker": "T", "count": "1.00", "price": "1.00",
            "created_time": "2026-12-01T00:00:00Z", "taker_side": "ask",
            "is_block_trade": true
        });
        let parsed: MarginTrade = serde_json::from_value(trade.clone()).unwrap();
        assert!(parsed.is_block_trade);
        trade.as_object_mut().unwrap().remove("is_block_trade");
        assert!(serde_json::from_value::<MarginTrade>(trade).is_err());
    }

    #[test]
    fn candlestick_asks_are_required_but_nullable() {
        let mut candle = serde_json::json!({
            "end_period_ts": 1,
            "bid": {"open": "1.00", "low": "1.00", "high": "1.00", "close": "1.00"},
            "ask": {"open": null, "low": null, "high": "2.00", "close": null},
            "price": {"open": null, "low": null, "high": null, "close": null,
                "mean": null, "previous": null},
            "volume": "0.00", "volume_notional_value_dollars": "0.00",
            "open_interest": "0.00", "open_interest_notional_value_dollars": "0.00"
        });
        let parsed: MarginMarketCandlestick = serde_json::from_value(candle.clone()).unwrap();
        assert_eq!(parsed.ask.open, None);
        assert_eq!(parsed.ask.high.as_deref(), Some("2.00"));
        candle["ask"].as_object_mut().unwrap().remove("close");
        assert!(serde_json::from_value::<MarginMarketCandlestick>(candle).is_err());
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
}
