use super::*;

/// Filters for scheduled and recently updated corporate action notices.
#[derive(Debug, Clone, Default, Serialize)]
pub struct GetMarginCorporateActionsParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ticker: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub market_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MarginCorporateActionType {
    CashDividend,
    SpecialDividend,
    SpinOff,
    StockSplit,
    FinalSettlement,
    TickerChange,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MarginCorporateActionStatus {
    Scheduled,
    Cancelled,
    Applied,
    Lapsed,
}

/// Cancelled notices omit their terms and execution time. Other statuses have
/// exactly one terms object, selected by `action_type`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MarginCorporateAction {
    pub id: String,
    pub market_id: String,
    pub market_ticker: String,
    #[serde(rename = "type")]
    pub action_type: MarginCorporateActionType,
    pub status: MarginCorporateActionStatus,
    pub updated_ts: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub execution_time: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cash: Option<MarginCorporateActionCashTerms>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub split: Option<MarginCorporateActionSplitTerms>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub final_settlement: Option<MarginCorporateActionFinalSettlementTerms>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ticker_change: Option<MarginCorporateActionTickerChangeTerms>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MarginCorporateActionCashTerms {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cash_per_share: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cash_per_contract: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ex_date: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MarginCorporateActionSplitTerms {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ratio_old: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ratio_new: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ex_date: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MarginCorporateActionFinalSettlementTerms {
    pub reason: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub settlement_price_per_share: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub settlement_price_per_contract: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MarginCorporateActionTickerChangeTerms {
    pub old_ticker: String,
    pub new_ticker: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GetMarginCorporateActionsResponse {
    pub corporate_actions: Vec<MarginCorporateAction>,
}

/// A cash payment received (positive) or paid (negative) for a cash
/// dividend, special dividend or cash spin-off. Stock splits are not listed.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MarginCorporateActionPaymentHistoryEntry {
    /// Matches `id` in `GET /margin/corporate_actions`.
    pub corporate_action_id: String,
    #[serde(rename = "type")]
    pub action_type: MarginCorporateActionType,
    pub market_ticker: String,
    /// The action's execution time; cash can post to the balance after it.
    pub payment_time: String,
    /// Gross dollar amount before withholding.
    pub payment_amount: String,
    /// Signed position the payment was computed on.
    pub quantity: String,
    /// Required but nullable.
    #[serde(deserialize_with = "Option::deserialize")]
    pub subaccount_number: Option<i64>,
    pub subaccount_type: MarginSubaccountType,
    /// Subtract from `payment_amount` for the net cash amount.
    pub withholding_amount: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GetMarginCorporateActionPaymentHistoryResponse {
    pub payment_history: Vec<MarginCorporateActionPaymentHistoryEntry>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MarginHolidayWindow {
    pub from: String,
    pub until: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MarginMarketScheduleDetails {
    pub kalshi_trading_holidays: Vec<MarginHolidayWindow>,
    /// Recurring trading hours; absent until schedule synchronization.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kalshi_trading_schedule: Option<MarginTradingCronSchedule>,
}

/// Five-field cron expressions (day of week 0 is Sunday) evaluated in
/// `timezone`. Empty arrays mean continuous trading except for holidays.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MarginTradingCronSchedule {
    /// IANA timezone; the spec currently publishes only `America/New_York`.
    pub timezone: String,
    pub open_crons: Vec<String>,
    pub close_crons: Vec<String>,
}

/// The response itself is a map keyed by market ticker, not an envelope.
pub type GetMarginMarketSchedulesResponse = BTreeMap<String, MarginMarketScheduleDetails>;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MarginMarketOrderbook {
    pub ticker: String,
    pub orderbook: MarginOrderbookCount,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GetMarginMarketOrderbooksResponse {
    pub orderbooks: Vec<MarginMarketOrderbook>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MarginFeeSchedule {
    SelfClearingMembers,
    KalshiPrime,
    Fcm,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MarginFeeTierRate {
    pub fee_schedule: MarginFeeSchedule,
    pub tier: i32,
    pub maker_fee_rate: f64,
    pub taker_fee_rate: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GetMarginFeeTierRatesResponse {
    pub fee_tier_rates: Vec<MarginFeeTierRate>,
}

/// The time window is inclusive at `start_ts`, exclusive at `end_ts`, and at most one hour.
#[derive(Debug, Clone, Serialize)]
pub struct GetMarginPremiumIndexParams {
    pub ticker: String,
    pub start_ts: i64,
    pub end_ts: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MarginPremiumIndexPoint {
    pub second_ts: String,
    pub premium_index: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GetMarginPremiumIndexResponse {
    pub points: Vec<MarginPremiumIndexPoint>,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ExitTriggerKind {
    Bracket,
    Trailing,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ExitTriggerStatus {
    PendingOnEntry,
    Active,
    Filled,
    Failed,
    Canceled,
    Unknown,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ExitTriggerReason {
    UserCanceled,
    PositionClosed,
    EntryNotFilled,
    OrderRejected,
    PositionFlipped,
    MarketDeactivated,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ExitTriggerLeg {
    StopLoss,
    TakeProfit,
}

/// A bracket needs at least one leg; a trailing trigger needs exactly one trail
/// distance. The two families' fields cannot be mixed. Omitted legs are cleared.
#[derive(Debug, Clone, Default, Serialize)]
pub struct SetIsolatedExitTriggerRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kind: Option<ExitTriggerKind>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stop_loss_price: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub take_profit_price: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub trail_amount: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub trail_bps: Option<i32>,
    /// Dollar cap on how far the stop-loss (or trailing stop) exit may fill past the mark.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stop_loss_slippage_amount: Option<String>,
    /// Basis-point alternative to `stop_loss_slippage_amount`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stop_loss_slippage_bps: Option<i32>,
    /// Dollar cap on how far the take-profit exit may fill past its price.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub take_profit_slippage_amount: Option<String>,
    /// Basis-point alternative to `take_profit_slippage_amount`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub take_profit_slippage_bps: Option<i32>,
}

/// `count` and `anchor_order_id` are mutually exclusive. Either makes this an
/// append and requires a `client_trigger_id`; other writes reject that ID.
/// Anchoring is bracket-only. Family and leg rules match isolated writes.
#[derive(Debug, Clone, Default, Serialize)]
pub struct SetCrossExitTriggerRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub count: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub anchor_order_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub client_trigger_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kind: Option<ExitTriggerKind>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stop_loss_price: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub take_profit_price: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub trail_amount: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub trail_bps: Option<i32>,
    /// Dollar cap on how far the stop-loss (or trailing stop) exit may fill past the mark.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stop_loss_slippage_amount: Option<String>,
    /// Basis-point alternative to `stop_loss_slippage_amount`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stop_loss_slippage_bps: Option<i32>,
    /// Dollar cap on how far the take-profit exit may fill past its price.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub take_profit_slippage_amount: Option<String>,
    /// Basis-point alternative to `take_profit_slippage_amount`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub take_profit_slippage_bps: Option<i32>,
}

/// At least one bracket leg is required; an omitted leg is cleared. An edit
/// that omits a leg's slippage cap keeps it.
#[derive(Debug, Clone, Default, Serialize)]
pub struct UpdateExitTriggerRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stop_loss_price: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub take_profit_price: Option<String>,
    /// Dollar cap on how far the stop-loss (or trailing stop) exit may fill past the mark.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stop_loss_slippage_amount: Option<String>,
    /// Basis-point alternative to `stop_loss_slippage_amount`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stop_loss_slippage_bps: Option<i32>,
    /// Dollar cap on how far the take-profit exit may fill past its price.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub take_profit_slippage_amount: Option<String>,
    /// Basis-point alternative to `take_profit_slippage_amount`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub take_profit_slippage_bps: Option<i32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExitTrigger {
    pub id: String,
    pub ticker: String,
    pub kind: ExitTriggerKind,
    pub status: ExitTriggerStatus,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status_reason: Option<ExitTriggerReason>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub triggered_leg: Option<ExitTriggerLeg>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub triggered_order_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub anchor_order_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub client_trigger_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stop_loss_price: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub take_profit_price: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub trail_amount: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub trail_bps: Option<i32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stop_loss_slippage_amount: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stop_loss_slippage_bps: Option<i32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub take_profit_slippage_amount: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub take_profit_slippage_bps: Option<i32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub watermark_price: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub effective_stop_price: Option<String>,
    pub count: String,
    pub filled_count: String,
    pub created_time: String,
    pub updated_time: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GetExitTriggersResponse {
    pub exit_triggers: Vec<ExitTrigger>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum FCMAssetClass {
    Crypto,
    Equities,
    Metals,
}

#[derive(Debug, Clone, Serialize)]
pub struct CreateMarginFCMSubtraderRequest {
    pub subtrader_suffix: String,
    pub require_category_cap: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateMarginFCMSubtraderResponse {
    pub subtrader_id: String,
}

/// The filters restrict risk controls, but not the returned notional limits.
/// `subtrader_id` may be omitted only for a subtrader-bound API key. Market
/// and asset class filters are mutually exclusive.
#[derive(Debug, Clone, Default, Serialize)]
pub struct GetFCMSubtraderRiskControlsParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subtrader_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub market_ticker: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub asset_class: Option<FCMAssetClass>,
}

#[derive(Debug, Clone, Serialize)]
pub struct DeleteFCMSubtraderRiskControlsParams {
    pub subtrader_id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub market_ticker: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub asset_class: Option<FCMAssetClass>,
}

#[derive(Debug, Clone, Serialize)]
pub struct UpdateFCMSubtraderRiskControlsRequest {
    pub subtrader_id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub market_ticker: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub asset_class: Option<FCMAssetClass>,
    pub im_cap: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FCMSubtraderRiskControls {
    pub subtrader_id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub market_ticker: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub asset_class: Option<FCMAssetClass>,
    pub im_cap: String,
    pub current_im: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FCMSubtraderNotionalRiskLimit {
    pub subtrader_id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub market_ticker: Option<String>,
    pub notional_value_risk_limit: String,
    pub current_notional: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GetFCMSubtraderRiskControlsResponse {
    pub risk_controls: Vec<FCMSubtraderRiskControls>,
    pub notional_limits: Vec<FCMSubtraderNotionalRiskLimit>,
}

#[derive(Debug, Clone, Serialize)]
pub struct UpdateFCMNotionalRiskLimitRequest {
    pub notional_value_risk_limit: String,
}

/// Zero is allowed and freezes new risk.
#[derive(Debug, Clone, Serialize)]
pub struct UpdateFCMIMCapRequest {
    pub im_cap: String,
}

/// `im_cap` is absent when no cap is set; `current_im` is absent while the
/// total is unavailable and may exceed `im_cap`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GetFCMIMCapResponse {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub im_cap: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub current_im: Option<String>,
}

/// Side of the position being moved by an FCM position transfer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MarginPositionSide {
    Long,
    Short,
}

/// Moves one market's position from a subtrader into a subtrader under the
/// FCM's error account. Supply a ticker or market ID; ticker takes precedence.
#[derive(Debug, Clone, Serialize)]
pub struct CreateMarginFCMPositionTransferRequest {
    pub source_subtrader_id: String,
    pub target_subtrader_id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ticker: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub market_id: Option<String>,
    pub side: MarginPositionSide,
    pub count: String,
    pub price: String,
    /// UUID that makes the request idempotent per source subtrader (not
    /// retained across an exchange restart).
    pub client_transfer_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateMarginFCMPositionTransferResponse {
    pub position_transfer_id: String,
}

#[derive(Serialize)]
struct ExitTriggerQuery {
    #[serde(skip_serializing_if = "Option::is_none")]
    subaccount: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    kind: Option<ExitTriggerKind>,
}

// Encode each dynamic path segment independently, before signing the path.
fn path_segment(value: &str) -> String {
    use std::fmt::Write;
    let mut result = String::with_capacity(value.len());
    for byte in value.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.' | b'~') {
            result.push(char::from(byte));
        } else {
            write!(&mut result, "%{byte:02X}").expect("writing to a String cannot fail");
        }
    }
    result
}

fn exit_trigger_path(margin_type: &str, ticker: &str) -> String {
    KalshiRestClient::full_path(&format!(
        "/margin/{margin_type}/positions/{}/exit_trigger",
        path_segment(ticker)
    ))
}

impl KalshiRestClient {
    pub async fn get_margin_corporate_actions(
        &self,
        params: GetMarginCorporateActionsParams,
    ) -> Result<GetMarginCorporateActionsResponse, KalshiError> {
        let path = Self::full_path("/margin/corporate_actions");
        self.send(
            Method::GET,
            &path,
            Some(&params),
            Option::<&()>::None,
            false,
        )
        .await
    }

    /// Cancels resting orders, including new orders during the following minute.
    /// Omitting `subaccount` selects all subaccounts.
    pub async fn cancel_all_margin_orders(
        &self,
        subaccount: Option<u32>,
    ) -> Result<EmptyResponse, KalshiError> {
        #[derive(Serialize)]
        struct Query {
            #[serde(skip_serializing_if = "Option::is_none")]
            subaccount: Option<u32>,
        }
        let path = Self::full_path("/margin/orders");
        self.send(
            Method::DELETE,
            &path,
            Some(&Query { subaccount }),
            Option::<&()>::None,
            true,
        )
        .await
    }

    /// `tickers` is encoded as the OpenAPI form-style, non-exploded list.
    pub async fn get_margin_market_schedules(
        &self,
        tickers: &[String],
    ) -> Result<GetMarginMarketSchedulesResponse, KalshiError> {
        #[derive(Serialize)]
        struct Query {
            tickers: String,
        }
        let path = Self::full_path("/margin/markets/schedules");
        self.send(
            Method::GET,
            &path,
            Some(&Query {
                tickers: tickers.join(","),
            }),
            Option::<&()>::None,
            false,
        )
        .await
    }

    pub async fn get_margin_market_orderbooks(
        &self,
        tickers: &[String],
    ) -> Result<GetMarginMarketOrderbooksResponse, KalshiError> {
        #[derive(Serialize)]
        struct Query {
            tickers: String,
        }
        let path = Self::full_path("/margin/markets/orderbooks");
        self.send(
            Method::GET,
            &path,
            Some(&Query {
                tickers: tickers.join(","),
            }),
            Option::<&()>::None,
            false,
        )
        .await
    }

    pub async fn get_margin_fee_tier_rates(
        &self,
    ) -> Result<GetMarginFeeTierRatesResponse, KalshiError> {
        let path = Self::full_path("/margin/fee_tier_rates");
        self.send(
            Method::GET,
            &path,
            Option::<&()>::None,
            Option::<&()>::None,
            true,
        )
        .await
    }

    pub async fn get_margin_premium_index(
        &self,
        params: GetMarginPremiumIndexParams,
    ) -> Result<GetMarginPremiumIndexResponse, KalshiError> {
        let path = Self::full_path("/margin/funding_rates/premium_index");
        self.send(
            Method::GET,
            &path,
            Some(&params),
            Option::<&()>::None,
            false,
        )
        .await
    }

    pub async fn set_isolated_margin_exit_trigger(
        &self,
        ticker: &str,
        body: &SetIsolatedExitTriggerRequest,
    ) -> Result<ExitTrigger, KalshiError> {
        let path = exit_trigger_path("isolated", ticker);
        self.send(Method::PUT, &path, Option::<&()>::None, Some(body), true)
            .await
    }

    pub async fn get_isolated_margin_exit_triggers(
        &self,
        ticker: &str,
        kind: Option<ExitTriggerKind>,
    ) -> Result<GetExitTriggersResponse, KalshiError> {
        let path = exit_trigger_path("isolated", ticker);
        let query = ExitTriggerQuery {
            subaccount: None,
            kind,
        };
        self.send(Method::GET, &path, Some(&query), Option::<&()>::None, true)
            .await
    }

    pub async fn delete_isolated_margin_exit_trigger(
        &self,
        ticker: &str,
        kind: Option<ExitTriggerKind>,
    ) -> Result<EmptyResponse, KalshiError> {
        let path = exit_trigger_path("isolated", ticker);
        let query = ExitTriggerQuery {
            subaccount: None,
            kind,
        };
        self.send(
            Method::DELETE,
            &path,
            Some(&query),
            Option::<&()>::None,
            true,
        )
        .await
    }

    /// With no subaccount, the server selects the primary (or key-bound) subaccount.
    pub async fn set_cross_margin_exit_trigger(
        &self,
        ticker: &str,
        subaccount: Option<u32>,
        body: &SetCrossExitTriggerRequest,
    ) -> Result<ExitTrigger, KalshiError> {
        let path = exit_trigger_path("cross", ticker);
        let query = ExitTriggerQuery {
            subaccount,
            kind: None,
        };
        self.send(Method::PUT, &path, Some(&query), Some(body), true)
            .await
    }

    pub async fn get_cross_margin_exit_triggers(
        &self,
        ticker: &str,
        subaccount: Option<u32>,
        kind: Option<ExitTriggerKind>,
    ) -> Result<GetExitTriggersResponse, KalshiError> {
        let path = exit_trigger_path("cross", ticker);
        let query = ExitTriggerQuery { subaccount, kind };
        self.send(Method::GET, &path, Some(&query), Option::<&()>::None, true)
            .await
    }

    pub async fn delete_cross_margin_exit_trigger(
        &self,
        ticker: &str,
        subaccount: Option<u32>,
        kind: Option<ExitTriggerKind>,
    ) -> Result<EmptyResponse, KalshiError> {
        let path = exit_trigger_path("cross", ticker);
        let query = ExitTriggerQuery { subaccount, kind };
        self.send(
            Method::DELETE,
            &path,
            Some(&query),
            Option::<&()>::None,
            true,
        )
        .await
    }

    /// Updates one bracket; trailing stops use the collection route.
    pub async fn update_cross_margin_exit_trigger(
        &self,
        ticker: &str,
        trigger_id: &str,
        subaccount: Option<u32>,
        body: &UpdateExitTriggerRequest,
    ) -> Result<ExitTrigger, KalshiError> {
        let path = format!(
            "{}/{}",
            exit_trigger_path("cross", ticker),
            path_segment(trigger_id)
        );
        let query = ExitTriggerQuery {
            subaccount,
            kind: None,
        };
        self.send(Method::PUT, &path, Some(&query), Some(body), true)
            .await
    }

    pub async fn delete_cross_margin_exit_trigger_by_id(
        &self,
        ticker: &str,
        trigger_id: &str,
        subaccount: Option<u32>,
    ) -> Result<EmptyResponse, KalshiError> {
        let path = format!(
            "{}/{}",
            exit_trigger_path("cross", ticker),
            path_segment(trigger_id)
        );
        let query = ExitTriggerQuery {
            subaccount,
            kind: None,
        };
        self.send(
            Method::DELETE,
            &path,
            Some(&query),
            Option::<&()>::None,
            true,
        )
        .await
    }

    pub async fn create_margin_fcm_subtrader(
        &self,
        body: &CreateMarginFCMSubtraderRequest,
    ) -> Result<CreateMarginFCMSubtraderResponse, KalshiError> {
        let path = Self::full_path("/margin/fcm/subtraders");
        self.send(Method::POST, &path, Option::<&()>::None, Some(body), true)
            .await
    }

    pub async fn get_fcm_subtrader_risk_controls(
        &self,
        params: GetFCMSubtraderRiskControlsParams,
    ) -> Result<GetFCMSubtraderRiskControlsResponse, KalshiError> {
        let path = Self::full_path("/margin/fcm/subtraders/risk_controls");
        self.send(Method::GET, &path, Some(&params), Option::<&()>::None, true)
            .await
    }

    pub async fn update_fcm_subtrader_risk_controls(
        &self,
        body: &UpdateFCMSubtraderRiskControlsRequest,
    ) -> Result<EmptyResponse, KalshiError> {
        let path = Self::full_path("/margin/fcm/subtraders/risk_controls");
        self.send(Method::PUT, &path, Option::<&()>::None, Some(body), true)
            .await
    }

    pub async fn delete_fcm_subtrader_risk_controls(
        &self,
        params: DeleteFCMSubtraderRiskControlsParams,
    ) -> Result<EmptyResponse, KalshiError> {
        let path = Self::full_path("/margin/fcm/subtraders/risk_controls");
        self.send(
            Method::DELETE,
            &path,
            Some(&params),
            Option::<&()>::None,
            true,
        )
        .await
    }

    /// Sets the member limit, which cannot raise the effective administrative limit.
    pub async fn update_fcm_notional_risk_limit(
        &self,
        body: &UpdateFCMNotionalRiskLimitRequest,
    ) -> Result<EmptyResponse, KalshiError> {
        let path = Self::full_path("/margin/fcm/notional_risk_limit");
        self.send(Method::PUT, &path, Option::<&()>::None, Some(body), true)
            .await
    }

    /// Cash received or paid for corporate actions over an inclusive UTC date range.
    pub async fn get_margin_corporate_action_payment_history(
        &self,
        params: GetMarginCorporateActionPaymentHistoryParams,
    ) -> Result<GetMarginCorporateActionPaymentHistoryResponse, KalshiError> {
        let path = Self::full_path("/margin/corporate_action_payment_history");
        self.send(Method::GET, &path, Some(&params), Option::<&()>::None, true)
            .await
    }

    /// Moves a subtrader's position into the FCM's error account. Kalshi must
    /// enable this endpoint for the FCM.
    pub async fn create_margin_fcm_position_transfer(
        &self,
        body: &CreateMarginFCMPositionTransferRequest,
    ) -> Result<CreateMarginFCMPositionTransferResponse, KalshiError> {
        let path = Self::full_path("/margin/fcm/positions/transfers");
        self.send(Method::POST, &path, Option::<&()>::None, Some(body), true)
            .await
    }

    /// Reads the FCM member's account-level initial margin cap and current total.
    pub async fn get_fcm_im_cap(&self) -> Result<GetFCMIMCapResponse, KalshiError> {
        let path = Self::full_path("/margin/fcm/im_cap");
        self.send(
            Method::GET,
            &path,
            Option::<&()>::None,
            Option::<&()>::None,
            true,
        )
        .await
    }

    /// Sets the account-level initial margin cap. After a 500 or timeout, read
    /// the cap back before resending.
    pub async fn update_fcm_im_cap(
        &self,
        body: &UpdateFCMIMCapRequest,
    ) -> Result<EmptyResponse, KalshiError> {
        let path = Self::full_path("/margin/fcm/im_cap");
        self.send(Method::PUT, &path, Option::<&()>::None, Some(body), true)
            .await
    }

    /// Clears the account-level initial margin cap.
    pub async fn delete_fcm_im_cap(&self) -> Result<EmptyResponse, KalshiError> {
        let path = Self::full_path("/margin/fcm/im_cap");
        self.send(
            Method::DELETE,
            &path,
            Option::<&()>::None,
            Option::<&()>::None,
            true,
        )
        .await
    }

    pub async fn delete_fcm_notional_risk_limit(&self) -> Result<EmptyResponse, KalshiError> {
        let path = Self::full_path("/margin/fcm/notional_risk_limit");
        self.send(
            Method::DELETE,
            &path,
            Option::<&()>::None,
            Option::<&()>::None,
            true,
        )
        .await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{Value, json};

    #[test]
    fn exit_trigger_writes_preserve_family_and_append_fields() {
        let bracket = SetIsolatedExitTriggerRequest {
            stop_loss_price: Some("100.0000".into()),
            ..Default::default()
        };
        assert_eq!(
            serde_json::to_value(bracket).unwrap(),
            json!({"stop_loss_price":"100.0000"})
        );
        let trailing = SetCrossExitTriggerRequest {
            kind: Some(ExitTriggerKind::Trailing),
            trail_bps: Some(100),
            ..Default::default()
        };
        assert_eq!(
            serde_json::to_value(trailing).unwrap(),
            json!({"kind":"trailing", "trail_bps":100})
        );
        let anchored = SetCrossExitTriggerRequest {
            anchor_order_id: Some("order".into()),
            client_trigger_id: Some("key".into()),
            take_profit_price: Some("120.00".into()),
            ..Default::default()
        };
        assert_eq!(
            serde_json::to_value(anchored).unwrap(),
            json!({"anchor_order_id":"order", "client_trigger_id":"key", "take_profit_price":"120.00"})
        );
        let update = UpdateExitTriggerRequest {
            stop_loss_price: Some("90.00".into()),
            ..Default::default()
        };
        assert_eq!(
            serde_json::to_value(update).unwrap(),
            json!({"stop_loss_price":"90.00"})
        );
        let capped = UpdateExitTriggerRequest {
            stop_loss_slippage_bps: Some(50),
            take_profit_slippage_amount: Some("0.2500".into()),
            ..Default::default()
        };
        assert_eq!(
            serde_json::to_value(capped).unwrap(),
            json!({"stop_loss_slippage_bps":50, "take_profit_slippage_amount":"0.2500"})
        );
        let isolated = SetIsolatedExitTriggerRequest {
            stop_loss_price: Some("100.0000".into()),
            stop_loss_slippage_amount: Some("1.0000".into()),
            take_profit_slippage_bps: Some(25),
            ..Default::default()
        };
        assert_eq!(
            serde_json::to_value(isolated).unwrap(),
            json!({"stop_loss_price":"100.0000", "stop_loss_slippage_amount":"1.0000", "take_profit_slippage_bps":25})
        );
        let cross = SetCrossExitTriggerRequest {
            take_profit_price: Some("120.00".into()),
            stop_loss_slippage_bps: Some(10),
            take_profit_slippage_amount: Some("0.5000".into()),
            ..Default::default()
        };
        assert_eq!(
            serde_json::to_value(cross).unwrap(),
            json!({"take_profit_price":"120.00", "stop_loss_slippage_bps":10, "take_profit_slippage_amount":"0.5000"})
        );
        let query = ExitTriggerQuery {
            subaccount: Some(0),
            kind: Some(ExitTriggerKind::Trailing),
        };
        assert_eq!(
            serde_json::to_value(query).unwrap(),
            json!({"subaccount":0,"kind":"trailing"})
        );
        assert_eq!(path_segment("a/b ?%"), "a%2Fb%20%3F%25");
    }

    #[test]
    fn exit_trigger_responses_preserve_lifecycle_and_required_fields() {
        assert!(serde_json::from_value::<GetExitTriggersResponse>(json!({})).is_err());
        let empty: GetExitTriggersResponse =
            serde_json::from_value(json!({"exit_triggers": []})).unwrap();
        assert!(empty.exit_triggers.is_empty());

        // An anchored trigger can return to pending after a prior close.
        let pending = json!({
            "id": "trigger", "ticker": "T", "kind": "bracket",
            "status": "pending_on_entry", "anchor_order_id": "entry",
            "client_trigger_id": "key", "triggered_order_id": "previous-close",
            "triggered_leg": "stop_loss", "stop_loss_price": "90.0000",
            "count": "2.00", "filled_count": "1.00",
            "created_time": "2026-01-01T00:00:00Z",
            "updated_time": "2026-01-01T00:01:00Z"
        });
        let response: GetExitTriggersResponse =
            serde_json::from_value(json!({"exit_triggers": [pending.clone()]})).unwrap();
        let trigger = &response.exit_triggers[0];
        assert!(matches!(trigger.status, ExitTriggerStatus::PendingOnEntry));
        assert!(matches!(
            trigger.triggered_leg,
            Some(ExitTriggerLeg::StopLoss)
        ));
        assert_eq!(
            trigger.triggered_order_id.as_deref(),
            Some("previous-close")
        );
        assert_eq!(trigger.filled_count, "1.00");
        assert!(trigger.trail_amount.is_none());
        assert!(trigger.status_reason.is_none());
        assert_eq!(serde_json::to_value(trigger).unwrap(), pending);

        let terminal = json!({
            "id": "trigger", "ticker": "T", "kind": "trailing",
            "status": "canceled", "status_reason": "user_canceled",
            "trail_bps": 100, "watermark_price": "105.0000",
            "effective_stop_price": "103.9500",
            "count": "0.00", "filled_count": "0.00",
            "created_time": "2026-01-01T00:00:00Z",
            "updated_time": "2026-01-01T00:01:00Z"
        });
        let trigger: ExitTrigger = serde_json::from_value(terminal.clone()).unwrap();
        assert!(matches!(trigger.status, ExitTriggerStatus::Canceled));
        assert!(matches!(
            trigger.status_reason,
            Some(ExitTriggerReason::UserCanceled)
        ));
        assert!(trigger.anchor_order_id.is_none());
        assert_eq!(serde_json::to_value(&trigger).unwrap(), terminal);

        let mut missing_count = terminal;
        missing_count.as_object_mut().unwrap().remove("count");
        assert!(serde_json::from_value::<ExitTrigger>(missing_count).is_err());
    }

    #[test]
    fn corporate_action_terms_and_nullable_fields_round_trip() {
        let notices = json!({"corporate_actions":[
            {"id":"1","market_id":"m","market_ticker":"T","type":"cash_dividend","status":"scheduled","updated_ts":"2026-01-01T00:00:00Z","execution_time":null,"cash":{"cash_per_contract":"1.2500","ex_date":"2026-01-03"}},
            {"id":"2","market_id":"m","market_ticker":"T","type":"stock_split","status":"applied","updated_ts":"2026-01-01T00:00:00Z","split":{"ratio_old":"1","ratio_new":"2"}},
            {"id":"3","market_id":"m","market_ticker":"T","type":"final_settlement","status":"lapsed","updated_ts":"2026-01-01T00:00:00Z","final_settlement":{"reason":"merger","settlement_price_per_share":"12.0000"}},
            {"id":"4","market_id":"m","market_ticker":"T","type":"ticker_change","status":"scheduled","updated_ts":"2026-01-01T00:00:00Z","ticker_change":{"old_ticker":"OLD","new_ticker":"NEW"}},
            {"id":"5","market_id":"m","market_ticker":"T","type":"spin_off","status":"cancelled","updated_ts":"2026-01-01T00:00:00Z","cash":null,"split":null,"final_settlement":null,"ticker_change":null}
        ]});
        let response: GetMarginCorporateActionsResponse = serde_json::from_value(notices).unwrap();
        assert!(response.corporate_actions[0].execution_time.is_none());
        assert_eq!(
            response.corporate_actions[0]
                .cash
                .as_ref()
                .unwrap()
                .cash_per_contract
                .as_deref(),
            Some("1.2500")
        );
        assert_eq!(
            response.corporate_actions[1]
                .split
                .as_ref()
                .unwrap()
                .ratio_new
                .as_deref(),
            Some("2")
        );
        assert_eq!(
            response.corporate_actions[2]
                .final_settlement
                .as_ref()
                .unwrap()
                .reason,
            "merger"
        );
        assert_eq!(
            response.corporate_actions[3]
                .ticker_change
                .as_ref()
                .unwrap()
                .new_ticker,
            "NEW"
        );
        let cancelled: Value = serde_json::to_value(&response.corporate_actions[4]).unwrap();
        for field in [
            "cash",
            "split",
            "final_settlement",
            "ticker_change",
            "execution_time",
        ] {
            assert!(cancelled.get(field).is_none());
        }
    }

    #[test]
    fn exit_trigger_response_carries_slippage_caps() {
        let capped = json!({
            "id": "trigger", "ticker": "T", "kind": "bracket", "status": "active",
            "stop_loss_price": "90.0000", "take_profit_price": "120.0000",
            "stop_loss_slippage_amount": "1.5000", "take_profit_slippage_bps": 25,
            "count": "2.00", "filled_count": "0.00",
            "created_time": "2026-12-17T00:00:00Z",
            "updated_time": "2026-12-17T00:01:00Z"
        });
        let trigger: ExitTrigger = serde_json::from_value(capped.clone()).unwrap();
        assert_eq!(trigger.stop_loss_slippage_amount.as_deref(), Some("1.5000"));
        assert_eq!(trigger.stop_loss_slippage_bps, None);
        assert_eq!(trigger.take_profit_slippage_amount, None);
        assert_eq!(trigger.take_profit_slippage_bps, Some(25));
        assert_eq!(serde_json::to_value(&trigger).unwrap(), capped);
    }

    #[test]
    fn corporate_action_payment_history_requires_every_published_field() {
        let entry = json!({
            "corporate_action_id": "ca-1", "type": "cash_dividend",
            "market_ticker": "KXAAPLPERP", "payment_time": "2026-11-20T21:00:00Z",
            "payment_amount": "-12.5000", "quantity": "-50.00",
            "subaccount_number": null, "subaccount_type": "managed_isolated",
            "withholding_amount": "0.0000"
        });
        let response: GetMarginCorporateActionPaymentHistoryResponse =
            serde_json::from_value(json!({"payment_history": [entry.clone()]})).unwrap();
        let parsed = &response.payment_history[0];
        assert!(matches!(
            parsed.action_type,
            MarginCorporateActionType::CashDividend
        ));
        assert_eq!(parsed.subaccount_number, None);
        assert!(matches!(
            parsed.subaccount_type,
            MarginSubaccountType::ManagedIsolated
        ));
        assert_eq!(parsed.withholding_amount, "0.0000");
        assert_eq!(serde_json::to_value(parsed).unwrap(), entry);

        for field in [
            "corporate_action_id",
            "type",
            "market_ticker",
            "payment_time",
            "payment_amount",
            "quantity",
            "subaccount_number",
            "subaccount_type",
            "withholding_amount",
        ] {
            let mut missing = entry.clone();
            missing.as_object_mut().unwrap().remove(field);
            assert!(
                serde_json::from_value::<MarginCorporateActionPaymentHistoryEntry>(missing)
                    .is_err(),
                "{field} is required"
            );
        }
        assert!(
            serde_json::from_value::<GetMarginCorporateActionPaymentHistoryResponse>(json!({}))
                .is_err()
        );

        let params = GetMarginCorporateActionPaymentHistoryParams {
            start_date: "2026-11-01".into(),
            end_date: "2026-11-30".into(),
            ticker: None,
            subaccount: Some(0),
        };
        assert_eq!(
            serde_json::to_value(params).unwrap(),
            json!({"start_date":"2026-11-01","end_date":"2026-11-30","subaccount":0})
        );
    }

    #[test]
    fn fcm_im_cap_and_position_transfer_shapes() {
        let empty: GetFCMIMCapResponse = serde_json::from_value(json!({})).unwrap();
        assert!(empty.im_cap.is_none() && empty.current_im.is_none());
        let cap: GetFCMIMCapResponse =
            serde_json::from_value(json!({"im_cap":"10000000.0000","current_im":"1312.4500"}))
                .unwrap();
        assert_eq!(cap.im_cap.as_deref(), Some("10000000.0000"));
        assert_eq!(cap.current_im.as_deref(), Some("1312.4500"));
        assert_eq!(
            serde_json::to_value(UpdateFCMIMCapRequest { im_cap: "0".into() }).unwrap(),
            json!({"im_cap":"0"})
        );

        let transfer = CreateMarginFCMPositionTransferRequest {
            source_subtrader_id: "user_a".into(),
            target_subtrader_id: "error_b".into(),
            ticker: Some("KXBTCPERP".into()),
            market_id: None,
            side: MarginPositionSide::Long,
            count: "10".into(),
            price: "63000.00".into(),
            client_transfer_id: "6f1c5f0e-7f0b-4f5e-9a39-0d6a2f1b7c11".into(),
        };
        assert_eq!(
            serde_json::to_value(transfer).unwrap(),
            json!({
                "source_subtrader_id":"user_a", "target_subtrader_id":"error_b",
                "ticker":"KXBTCPERP", "side":"long", "count":"10", "price":"63000.00",
                "client_transfer_id":"6f1c5f0e-7f0b-4f5e-9a39-0d6a2f1b7c11"
            })
        );
        assert_eq!(
            serde_json::to_value(MarginPositionSide::Short).unwrap(),
            json!("short")
        );
        let response: CreateMarginFCMPositionTransferResponse =
            serde_json::from_value(json!({"position_transfer_id":"pt-1"})).unwrap();
        assert_eq!(response.position_transfer_id, "pt-1");
        assert!(
            serde_json::from_value::<CreateMarginFCMPositionTransferResponse>(json!({})).is_err()
        );
    }

    #[test]
    fn market_schedule_details_accept_optional_cron_schedule() {
        let schedules: GetMarginMarketSchedulesResponse = serde_json::from_value(json!({
            "KXAAPLPERP": {
                "kalshi_trading_holidays": [],
                "kalshi_trading_schedule": {
                    "timezone": "America/New_York",
                    "open_crons": ["0 20 * * 0"],
                    "close_crons": ["0 20 * * 5"]
                }
            },
            "KXBTCPERP": {"kalshi_trading_holidays": []}
        }))
        .unwrap();
        let cron = schedules["KXAAPLPERP"]
            .kalshi_trading_schedule
            .as_ref()
            .unwrap();
        assert_eq!(cron.timezone, "America/New_York");
        assert_eq!(cron.open_crons, ["0 20 * * 0"]);
        assert!(schedules["KXBTCPERP"].kalshi_trading_schedule.is_none());
        assert!(
            serde_json::from_value::<MarginTradingCronSchedule>(
                json!({"timezone":"America/New_York","open_crons":[]})
            )
            .is_err()
        );
    }
}
