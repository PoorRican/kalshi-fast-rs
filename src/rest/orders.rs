//! Order listing, event-order operations, queue positions, and order groups.
//!
//! All endpoints require authentication.

use crate::KalshiError;
use crate::rest::account::{EmptyResponse, SubaccountQueryParams};
use crate::rest::client::KalshiRestClient;
use crate::rest::pagination::{CursorPager, stream_items};
use crate::types::{
    BookSide, BuySell, ErrorResponse, FixedPointCount, FixedPointDollars, OrderStatus, OrderType,
    SelfTradePreventionType, TimeInForce, YesNo, deserialize_null_as_empty_vec, serialize_csv_opt,
};
use futures::stream::Stream;
use reqwest::Method;
use serde::{Deserialize, Serialize};

/// GET /portfolio/orders query params
#[derive(Debug, Clone, Default, Serialize)]
pub struct GetOrdersParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ticker: Option<String>,

    /// CSV, maximum 100 event tickers.
    #[serde(
        skip_serializing_if = "Option::is_none",
        serialize_with = "serialize_csv_opt"
    )]
    pub event_ticker: Option<Vec<String>>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_ts: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_ts: Option<i64>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<OrderStatus>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<u32>, // default 100, max 1000

    #[serde(skip_serializing_if = "Option::is_none")]
    pub cursor: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub subaccount: Option<u32>,
    /// Omit to include all exchange shards.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub exchange_index: Option<i32>,
}

impl GetOrdersParams {
    pub fn validate(&self) -> Result<(), KalshiError> {
        if let Some(limit) = self.limit
            && (limit == 0 || limit > 1000)
        {
            return Err(KalshiError::InvalidParams(
                "GET /portfolio/orders: limit must be 1..=1000".to_string(),
            ));
        }
        if let Some(evts) = &self.event_ticker
            && evts.len() > 100
        {
            return Err(KalshiError::InvalidParams(
                "GET /portfolio/orders: event_ticker supports up to 100 tickers".to_string(),
            ));
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Order {
    pub order_id: String,
    pub user_id: String,
    pub client_order_id: String,
    pub ticker: String,
    #[serde(default)]
    #[deprecated(note = "use outcome_side or book_side")]
    pub side: Option<YesNo>,
    #[serde(default)]
    #[deprecated(note = "use outcome_side or book_side")]
    pub action: Option<BuySell>,
    /// Normalized outcome side (yes | no).
    pub outcome_side: YesNo,
    /// Normalized book side (bid | ask).
    pub book_side: BookSide,
    #[serde(rename = "type")]
    pub order_type: OrderType,
    pub status: OrderStatus,
    pub yes_price_dollars: FixedPointDollars,
    pub no_price_dollars: FixedPointDollars,
    pub fill_count_fp: FixedPointCount,
    pub remaining_count_fp: FixedPointCount,
    pub initial_count_fp: FixedPointCount,
    pub taker_fill_cost_dollars: FixedPointDollars,
    pub maker_fill_cost_dollars: FixedPointDollars,
    pub taker_fees_dollars: FixedPointDollars,
    pub maker_fees_dollars: FixedPointDollars,
    #[serde(default)]
    pub expiration_time: Option<String>,
    #[serde(default)]
    pub created_time: Option<String>,
    #[serde(default)]
    pub last_update_time: Option<String>,
    #[serde(default)]
    pub order_group_id: Option<String>,
    #[serde(default)]
    pub cancel_order_on_pause: Option<bool>,
    #[serde(default)]
    pub self_trade_prevention_type: Option<SelfTradePreventionType>,
    #[serde(default, rename = "subaccount_number")]
    pub subaccount_number: Option<u32>,
    #[serde(default)]
    pub exchange_index: Option<i32>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct GetOrdersResponse {
    #[serde(default, deserialize_with = "deserialize_null_as_empty_vec")]
    pub orders: Vec<Order>,
    #[serde(default)]
    pub cursor: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct GetOrderResponse {
    pub order: Order,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct GetOrderQueuePositionsParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub market_tickers: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub event_ticker: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subaccount: Option<u32>,
}

impl GetOrderQueuePositionsParams {
    pub fn validate(&self) -> Result<(), KalshiError> {
        Ok(())
    }
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct GetOrderQueuePositionsResponse {
    #[serde(default, deserialize_with = "deserialize_null_as_empty_vec")]
    pub queue_positions: Vec<OrderQueuePosition>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct OrderQueuePosition {
    pub order_id: String,
    pub market_ticker: String,
    pub queue_position_fp: FixedPointCount,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct GetOrderQueuePositionResponse {
    pub queue_position_fp: FixedPointCount,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct GetOrderGroupsResponse {
    #[serde(default, deserialize_with = "deserialize_null_as_empty_vec")]
    pub order_groups: Vec<OrderGroup>,
}

/// How much each contract filled in a market counts toward its order group's
/// rolling 15-second limit. Prediction markets only.
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct OrderGroupMultiplier {
    pub market_ticker: String,
    pub subaccount_number: u32,
    /// 0 to 10,000; `0` exempts the market. Markets without a multiplier
    /// count 1 per contract.
    pub multiplier: u32,
    pub exchange_index: i32,
    pub last_updated_ts: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct GetOrderGroupMultipliersResponse {
    pub order_group_multipliers: Vec<OrderGroupMultiplier>,
}

/// Applies to fills after the update; `1` restores the default. Multipliers
/// are cleared when the market settles.
#[derive(Debug, Clone, Serialize)]
pub struct UpdateOrderGroupMultiplierRequest {
    pub market_ticker: String,
    pub multiplier: u32,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct OrderGroup {
    pub id: String,
    #[serde(default)]
    pub contracts_limit_fp: Option<FixedPointCount>,
    pub is_auto_cancel_enabled: bool,
    #[serde(default)]
    pub exchange_index: Option<i32>,
}

#[derive(Debug, Clone, Serialize, Default)]
pub struct CreateOrderGroupRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subaccount: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub contracts_limit: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub contracts_limit_fp: Option<FixedPointCount>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub exchange_index: Option<i32>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct CreateOrderGroupResponse {
    pub order_group_id: String,
    /// 0 = primary account, 1–63 = subaccount.
    pub subaccount: u32,
    #[serde(default)]
    pub exchange_index: Option<i32>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct GetOrderGroupResponse {
    pub is_auto_cancel_enabled: bool,
    #[serde(default)]
    pub contracts_limit_fp: Option<FixedPointCount>,
    #[serde(default, deserialize_with = "deserialize_null_as_empty_vec")]
    pub orders: Vec<String>,
    #[serde(default)]
    pub exchange_index: Option<i32>,
}

#[derive(Debug, Clone, Serialize, Default)]
pub struct UpdateOrderGroupLimitRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub contracts_limit: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub contracts_limit_fp: Option<FixedPointCount>,
}

// ---------------------------------------------------------------------------
// V2 event-order endpoints  (/portfolio/events/orders/*)
// ---------------------------------------------------------------------------

/// Create Order (V2) body. Uses `BookSide` + single fixed-point price.
///
/// Required: `ticker`, `side`, `count`, `price`, `time_in_force`, `self_trade_prevention_type`.
#[derive(Debug, Clone, Serialize)]
pub struct CreateOrderV2Request {
    pub ticker: String,
    pub side: BookSide,
    pub count: FixedPointCount,
    pub price: FixedPointDollars,
    pub time_in_force: TimeInForce,
    pub self_trade_prevention_type: SelfTradePreventionType,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub client_order_id: Option<String>,
    /// Unix seconds; combine with `time_in_force: good_till_canceled` for GTT.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expiration_time: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub post_only: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cancel_order_on_pause: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reduce_only: Option<bool>,
    /// 0 = primary; 1–63 = subaccount.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subaccount: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub order_group_id: Option<String>,
    /// Omit to auto-route by ticker, or use -1 to require auto-routing.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub exchange_index: Option<i32>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct CreateOrderV2Response {
    pub order_id: String,
    #[serde(default)]
    pub client_order_id: Option<String>,
    pub fill_count: FixedPointCount,
    pub remaining_count: FixedPointCount,
    #[serde(default)]
    pub average_fill_price: Option<FixedPointDollars>,
    #[serde(default)]
    pub average_fee_paid: Option<FixedPointDollars>,
    pub ts_ms: i64,
}

/// Query params for Cancel Order (V2).
#[derive(Debug, Clone, Default, Serialize)]
pub struct CancelOrderV2Params {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subaccount: Option<u32>,
    /// Omit for default routing, or use -1 to require routing by `market_ticker`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub exchange_index: Option<i32>,
    /// Required for auto-routing; an order ID alone cannot identify the shard.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub market_ticker: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct CancelOrderV2Response {
    pub order_id: String,
    #[serde(default)]
    pub client_order_id: Option<String>,
    pub reduced_by: FixedPointCount,
    pub ts_ms: i64,
}

/// Amend Order (V2) body. Uses `BookSide` + single fixed-point price.
///
/// Required: `ticker`, `side`, `price`, `count`.
#[derive(Debug, Clone, Serialize)]
pub struct AmendOrderV2Request {
    pub ticker: String,
    pub side: BookSide,
    pub price: FixedPointDollars,
    pub count: FixedPointCount,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub client_order_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_client_order_id: Option<String>,
    /// Omit to preserve the current expiry; use 0 to clear it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expiration_time: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub exchange_index: Option<i32>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct AmendOrderV2Response {
    pub order_id: String,
    #[serde(default)]
    pub client_order_id: Option<String>,
    #[serde(default)]
    pub remaining_count: Option<FixedPointCount>,
    #[serde(default)]
    pub fill_count: Option<FixedPointCount>,
    #[serde(default)]
    pub average_fill_price: Option<FixedPointDollars>,
    #[serde(default)]
    pub average_fee_paid: Option<FixedPointDollars>,
    pub ts_ms: i64,
}

/// Decrease Order (V2) body. Fixed-point strings only; no integer variants.
///
/// Exactly one of `reduce_by` or `reduce_to` must be provided.
#[derive(Debug, Clone, Serialize, Default)]
pub struct DecreaseOrderV2Request {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reduce_by: Option<FixedPointCount>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reduce_to: Option<FixedPointCount>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub exchange_index: Option<i32>,
    /// Required when explicitly requesting auto-routing with exchange index -1.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub market_ticker: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct DecreaseOrderV2Response {
    pub order_id: String,
    #[serde(default)]
    pub client_order_id: Option<String>,
    pub remaining_count: FixedPointCount,
    pub ts_ms: i64,
}

#[derive(Debug, Clone, Serialize)]
pub struct BatchCreateOrdersV2Request {
    pub orders: Vec<CreateOrderV2Request>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct BatchCreateOrderV2OrderResponse {
    #[serde(default)]
    pub order_id: Option<String>,
    #[serde(default)]
    pub client_order_id: Option<String>,
    #[serde(default)]
    pub fill_count: Option<FixedPointCount>,
    #[serde(default)]
    pub remaining_count: Option<FixedPointCount>,
    #[serde(default)]
    pub average_fill_price: Option<FixedPointDollars>,
    #[serde(default)]
    pub average_fee_paid: Option<FixedPointDollars>,
    #[serde(default)]
    pub ts_ms: Option<i64>,
    #[serde(default)]
    pub error: Option<ErrorResponse>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct BatchCreateOrdersV2Response {
    #[serde(default, deserialize_with = "deserialize_null_as_empty_vec")]
    pub orders: Vec<BatchCreateOrderV2OrderResponse>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BatchCancelOrderV2RequestOrder {
    pub order_id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subaccount: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub exchange_index: Option<i32>,
    /// Required for auto-routing; an order ID alone cannot identify the shard.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub market_ticker: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct BatchCancelOrdersV2Request {
    pub orders: Vec<BatchCancelOrderV2RequestOrder>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct BatchCancelOrderV2OrderResponse {
    pub order_id: String,
    #[serde(default)]
    pub client_order_id: Option<String>,
    pub reduced_by: FixedPointCount,
    #[serde(default)]
    pub ts_ms: Option<i64>,
    #[serde(default)]
    pub error: Option<ErrorResponse>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct BatchCancelOrdersV2Response {
    #[serde(default, deserialize_with = "deserialize_null_as_empty_vec")]
    pub orders: Vec<BatchCancelOrderV2OrderResponse>,
}

#[derive(Serialize)]
struct SubaccountOnlyQuery {
    #[serde(skip_serializing_if = "Option::is_none")]
    subaccount: Option<u32>,
}

impl KalshiRestClient {
    /// List orders with optional filters. Supports cursor pagination.
    ///
    /// **Requires auth.**
    pub async fn get_orders(
        &self,
        params: GetOrdersParams,
    ) -> Result<GetOrdersResponse, KalshiError> {
        params.validate()?;
        let path = Self::full_path("/portfolio/orders");
        self.send(Method::GET, &path, Some(&params), Option::<&()>::None, true)
            .await
    }

    pub async fn get_order(&self, order_id: &str) -> Result<GetOrderResponse, KalshiError> {
        let path = Self::full_path(&format!("/portfolio/orders/{order_id}"));
        self.send(
            Method::GET,
            &path,
            Option::<&()>::None,
            Option::<&()>::None,
            true,
        )
        .await
    }

    pub async fn get_order_queue_positions(
        &self,
        params: GetOrderQueuePositionsParams,
    ) -> Result<GetOrderQueuePositionsResponse, KalshiError> {
        params.validate()?;
        let path = Self::full_path("/portfolio/orders/queue_positions");
        self.send(Method::GET, &path, Some(&params), Option::<&()>::None, true)
            .await
    }

    pub async fn get_order_queue_position(
        &self,
        order_id: &str,
    ) -> Result<GetOrderQueuePositionResponse, KalshiError> {
        let path = Self::full_path(&format!("/portfolio/orders/{order_id}/queue_position"));
        self.send(
            Method::GET,
            &path,
            Option::<&()>::None,
            Option::<&()>::None,
            true,
        )
        .await
    }

    pub async fn get_order_groups(
        &self,
        subaccount: Option<u32>,
    ) -> Result<GetOrderGroupsResponse, KalshiError> {
        let path = Self::full_path("/portfolio/order_groups");
        let params = SubaccountOnlyQuery { subaccount };
        self.send(Method::GET, &path, Some(&params), Option::<&()>::None, true)
            .await
    }

    /// List the order group multipliers set on a subaccount, or on all
    /// subaccounts when `subaccount` is omitted.
    ///
    /// **Requires auth.**
    pub async fn get_order_group_multipliers(
        &self,
        subaccount: Option<u32>,
    ) -> Result<GetOrderGroupMultipliersResponse, KalshiError> {
        let path = Self::full_path("/portfolio/order_group_multipliers");
        let params = SubaccountOnlyQuery { subaccount };
        self.send(Method::GET, &path, Some(&params), Option::<&()>::None, true)
            .await
    }

    /// Set a market's order group multiplier for a subaccount (default 0).
    ///
    /// **Requires auth.**
    pub async fn update_order_group_multiplier(
        &self,
        subaccount: Option<u32>,
        body: UpdateOrderGroupMultiplierRequest,
    ) -> Result<EmptyResponse, KalshiError> {
        let path = Self::full_path("/portfolio/order_group_multipliers");
        let params = SubaccountOnlyQuery { subaccount };
        self.send(Method::PUT, &path, Some(&params), Some(&body), true)
            .await
    }

    pub async fn create_order_group(
        &self,
        body: CreateOrderGroupRequest,
    ) -> Result<CreateOrderGroupResponse, KalshiError> {
        let path = Self::full_path("/portfolio/order_groups/create");
        self.send(Method::POST, &path, Option::<&()>::None, Some(&body), true)
            .await
    }

    pub async fn get_order_group(
        &self,
        order_group_id: &str,
        subaccount: Option<u32>,
    ) -> Result<GetOrderGroupResponse, KalshiError> {
        let path = Self::full_path(&format!("/portfolio/order_groups/{order_group_id}"));
        let params = SubaccountOnlyQuery { subaccount };
        self.send(Method::GET, &path, Some(&params), Option::<&()>::None, true)
            .await
    }

    pub async fn delete_order_group(
        &self,
        order_group_id: &str,
        params: SubaccountQueryParams,
    ) -> Result<EmptyResponse, KalshiError> {
        let path = Self::full_path(&format!("/portfolio/order_groups/{order_group_id}"));
        self.send(
            Method::DELETE,
            &path,
            Some(&params),
            Option::<&()>::None,
            true,
        )
        .await
    }

    pub async fn update_order_group_limit(
        &self,
        order_group_id: &str,
        params: SubaccountQueryParams,
        body: UpdateOrderGroupLimitRequest,
    ) -> Result<EmptyResponse, KalshiError> {
        let path = Self::full_path(&format!("/portfolio/order_groups/{order_group_id}/limit"));
        self.send(Method::PUT, &path, Some(&params), Some(&body), true)
            .await
    }

    pub async fn reset_order_group(
        &self,
        order_group_id: &str,
        params: SubaccountQueryParams,
    ) -> Result<EmptyResponse, KalshiError> {
        let path = Self::full_path(&format!("/portfolio/order_groups/{order_group_id}/reset"));
        let body = EmptyResponse::default();
        self.send(Method::PUT, &path, Some(&params), Some(&body), true)
            .await
    }

    pub async fn trigger_order_group(
        &self,
        order_group_id: &str,
        params: SubaccountQueryParams,
    ) -> Result<EmptyResponse, KalshiError> {
        let path = Self::full_path(&format!("/portfolio/order_groups/{order_group_id}/trigger"));
        let body = EmptyResponse::default();
        self.send(Method::PUT, &path, Some(&params), Some(&body), true)
            .await
    }

    // --- V2 event-order endpoints ---

    /// Place a new order via the V2 event-order endpoint.
    ///
    /// Uses `BookSide` + single fixed-point `price`.
    ///
    /// **Requires auth.**
    pub async fn create_order_v2(
        &self,
        body: CreateOrderV2Request,
    ) -> Result<CreateOrderV2Response, KalshiError> {
        let path = Self::full_path("/portfolio/events/orders");
        self.send(Method::POST, &path, Option::<&()>::None, Some(&body), true)
            .await
    }

    /// Cancel all resting event orders across shards. Omitting `subaccount`
    /// includes every subaccount. Newly placed orders may also be cancelled
    /// during the minute after this request.
    pub async fn cancel_all_orders(
        &self,
        subaccount: Option<u32>,
    ) -> Result<EmptyResponse, KalshiError> {
        let path = Self::full_path("/portfolio/events/orders");
        let params = SubaccountOnlyQuery { subaccount };
        self.send(
            Method::DELETE,
            &path,
            Some(&params),
            Option::<&()>::None,
            true,
        )
        .await
    }

    /// Cancel an order via the V2 event-order endpoint.
    ///
    /// **Requires auth.**
    pub async fn cancel_order_v2(
        &self,
        order_id: &str,
        params: CancelOrderV2Params,
    ) -> Result<CancelOrderV2Response, KalshiError> {
        let path = Self::full_path(&format!("/portfolio/events/orders/{order_id}"));
        self.send(
            Method::DELETE,
            &path,
            Some(&params),
            Option::<&()>::None,
            true,
        )
        .await
    }

    /// Amend an order via the V2 event-order endpoint.
    ///
    /// **Requires auth.**
    pub async fn amend_order_v2(
        &self,
        order_id: &str,
        subaccount: Option<u32>,
        body: AmendOrderV2Request,
    ) -> Result<AmendOrderV2Response, KalshiError> {
        let path = Self::full_path(&format!("/portfolio/events/orders/{order_id}/amend"));
        let params = SubaccountOnlyQuery { subaccount };
        self.send(Method::POST, &path, Some(&params), Some(&body), true)
            .await
    }

    /// Decrease an order via the V2 event-order endpoint.
    ///
    /// Provide exactly one of `reduce_by` or `reduce_to` in the body.
    ///
    /// **Requires auth.**
    pub async fn decrease_order_v2(
        &self,
        order_id: &str,
        subaccount: Option<u32>,
        body: DecreaseOrderV2Request,
    ) -> Result<DecreaseOrderV2Response, KalshiError> {
        let path = Self::full_path(&format!("/portfolio/events/orders/{order_id}/decrease"));
        let params = SubaccountOnlyQuery { subaccount };
        self.send(Method::POST, &path, Some(&params), Some(&body), true)
            .await
    }

    /// Submit a batch of orders via the V2 event-order endpoint.
    ///
    /// **Requires auth.**
    pub async fn batch_create_orders_v2(
        &self,
        body: BatchCreateOrdersV2Request,
    ) -> Result<BatchCreateOrdersV2Response, KalshiError> {
        let path = Self::full_path("/portfolio/events/orders/batched");
        self.send(Method::POST, &path, Option::<&()>::None, Some(&body), true)
            .await
    }

    /// Cancel a batch of orders via the V2 event-order endpoint.
    ///
    /// **Requires auth.**
    pub async fn batch_cancel_orders_v2(
        &self,
        body: BatchCancelOrdersV2Request,
    ) -> Result<BatchCancelOrdersV2Response, KalshiError> {
        let path = Self::full_path("/portfolio/events/orders/batched");
        self.send(
            Method::DELETE,
            &path,
            Option::<&()>::None,
            Some(&body),
            true,
        )
        .await
    }

    /// Create a pager for iterating over orders page by page.
    ///
    /// **Requires auth.** See [`CursorPager`].
    pub fn orders_pager(&self, params: GetOrdersParams) -> CursorPager<Order> {
        let client = self.clone();
        let base_params = params.clone();
        CursorPager::new(params.cursor.clone(), move |cursor| {
            let client = client.clone();
            let mut page_params = base_params.clone();
            page_params.cursor = cursor;
            Box::pin(async move {
                let resp = client.get_orders(page_params).await?;
                Ok((resp.orders, resp.cursor))
            })
        })
    }

    /// Stream orders one by one.
    ///
    /// **Requires auth.**
    pub fn stream_orders(
        &self,
        params: GetOrdersParams,
        max_items: Option<usize>,
    ) -> impl Stream<Item = Result<Order, KalshiError>> + Send {
        stream_items(self.orders_pager(params), max_items)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn orders_filter_accepts_published_boundaries() {
        let mut params = GetOrdersParams {
            event_ticker: Some((0..100).map(|i| format!("EVENT-{i}")).collect()),
            limit: Some(1000),
            subaccount: Some(63),
            ..Default::default()
        };
        assert!(params.validate().is_ok());
        params
            .event_ticker
            .as_mut()
            .unwrap()
            .push("EVENT-100".into());
        assert!(params.validate().is_err());
        params.event_ticker = None;
        params.limit = Some(1001);
        assert!(params.validate().is_err());
    }

    #[test]
    fn expiry_clear_is_distinct_from_preserve() {
        let mut request = AmendOrderV2Request {
            ticker: "TEST-MARKET".into(),
            side: BookSide::Bid,
            price: "0.5000".into(),
            count: "10.00".into(),
            client_order_id: None,
            updated_client_order_id: None,
            expiration_time: None,
            exchange_index: Some(-1),
        };
        let preserve = serde_json::to_value(&request).unwrap();
        assert!(preserve.get("expiration_time").is_none());
        request.expiration_time = Some(0);
        let clear = serde_json::to_value(&request).unwrap();
        assert_eq!(clear["expiration_time"], 0);
        assert_eq!(clear["exchange_index"], -1);
    }

    #[test]
    fn routing_supports_negative_one_and_market_ticker() {
        let cancel = CancelOrderV2Params {
            subaccount: None,
            exchange_index: Some(-1),
            market_ticker: Some("TEST-MARKET".into()),
        };
        let decrease = DecreaseOrderV2Request {
            reduce_by: Some("1.00".into()),
            exchange_index: Some(-1),
            market_ticker: Some("TEST-MARKET".into()),
            ..Default::default()
        };
        let batch = BatchCancelOrderV2RequestOrder {
            order_id: "order".into(),
            subaccount: None,
            exchange_index: Some(-1),
            market_ticker: Some("TEST-MARKET".into()),
        };
        for value in [
            serde_json::to_value(cancel).unwrap(),
            serde_json::to_value(decrease).unwrap(),
            serde_json::to_value(batch).unwrap(),
        ] {
            assert_eq!(value["exchange_index"], -1);
            assert_eq!(value["market_ticker"], "TEST-MARKET");
        }
    }

    #[test]
    fn group_details_contain_order_ids_and_fixed_point_limit() {
        let group: GetOrderGroupResponse = serde_json::from_value(json!({
            "is_auto_cancel_enabled": true,
            "contracts_limit_fp": "100.00",
            "orders": ["order-1", "order-2"],
            "exchange_index": 2
        }))
        .unwrap();
        assert_eq!(group.orders, ["order-1", "order-2"]);
        assert_eq!(group.contracts_limit_fp.as_deref(), Some("100.00"));
        assert_eq!(group.exchange_index, Some(2));
    }

    #[test]
    fn order_group_multiplier_request_and_listing() {
        let request = UpdateOrderGroupMultiplierRequest {
            market_ticker: "MARKET".into(),
            multiplier: 0,
        };
        assert_eq!(
            serde_json::to_value(request).unwrap(),
            json!({"market_ticker": "MARKET", "multiplier": 0})
        );
        let value = json!({"order_group_multipliers": [{
            "market_ticker": "MARKET", "subaccount_number": 0,
            "multiplier": 10000, "exchange_index": 2,
            "last_updated_ts": "2026-12-11T00:00:00Z"
        }]});
        let listing: GetOrderGroupMultipliersResponse =
            serde_json::from_value(value.clone()).unwrap();
        assert_eq!(listing.order_group_multipliers[0].multiplier, 10000);
        assert_eq!(listing.order_group_multipliers[0].subaccount_number, 0);
        assert_eq!(listing.order_group_multipliers[0].exchange_index, 2);
        let mut missing = value;
        missing["order_group_multipliers"][0]
            .as_object_mut()
            .unwrap()
            .remove("multiplier");
        assert!(serde_json::from_value::<GetOrderGroupMultipliersResponse>(missing).is_err());
        assert!(serde_json::from_value::<GetOrderGroupMultipliersResponse>(json!({})).is_err());
    }

    #[test]
    #[allow(deprecated)]
    fn order_legacy_direction_is_optional() {
        let value = json!({
            "order_id": "o", "user_id": "u", "client_order_id": "c", "ticker": "T",
            "outcome_side": "no", "book_side": "ask", "type": "limit",
            "status": "resting", "yes_price_dollars": "0.4000",
            "no_price_dollars": "0.6000", "fill_count_fp": "0.00",
            "remaining_count_fp": "1.00", "initial_count_fp": "1.00",
            "taker_fill_cost_dollars": "0.0000", "maker_fill_cost_dollars": "0.0000",
            "taker_fees_dollars": "0.0000", "maker_fees_dollars": "0.0000"
        });
        let order: Order = serde_json::from_value(value.clone()).unwrap();
        assert!(order.side.is_none());
        assert!(order.action.is_none());
        assert!(matches!(order.book_side, BookSide::Ask));
        let mut legacy = value;
        legacy["side"] = json!("no");
        legacy["action"] = json!("buy");
        let order: Order = serde_json::from_value(legacy).unwrap();
        assert!(matches!(order.side, Some(YesNo::No)));
        assert!(matches!(order.action, Some(BuySell::Buy)));
    }
}
