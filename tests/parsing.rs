//! Unit tests for REST type serialization/deserialization.

pub(crate) use cargo_husky as _;
use kalshi_fast::{
    ApplySubaccountTransferResponse, BookSide, BuySell, CreateSubaccountResponse, ErrorResponse,
    EventData, EventMetadata, EventStatus, GetAccountApiLimitsResponse,
    GetAccountEndpointCostsResponse, GetEventsParams, GetExchangeScheduleResponse,
    GetExchangeStatusResponse, GetFillsParams, GetFillsResponse, GetMarketOrderbookResponse,
    GetMarketsParams, GetOrderQueuePositionsParams, GetPositionsParams, GetSeriesFeeChangesParams,
    GetSeriesFeeChangesResponse, GetSettlementsParams, GetSettlementsResponse,
    GetSubaccountBalancesResponse, GetSubaccountTransfersParams, GetSubaccountTransfersResponse,
    GetTradesParams, GetTradesResponse, GetUserDataTimestampResponse, MarketMetadata, MarketStatus,
    MarketStatusConversionError, MarketStatusQuery, MveFilter, OrderStatus, PositionCountFilter,
    SelfTradePreventionType, TimeInForce, TradeTakerSide, YesNo,
};

fn market_fixture(ticker: &str) -> serde_json::Value {
    serde_json::json!({
        "ticker": ticker, "event_ticker": "EVT-1", "market_type": "binary",
        "yes_sub_title": "Yes", "no_sub_title": "No",
        "created_time": "2026-04-01T00:00:00Z", "updated_time": "2026-04-01T00:00:00Z",
        "open_time": "2026-04-01T00:00:00Z", "close_time": "2026-04-30T00:00:00Z",
        "latest_expiration_time": "2026-05-01T00:00:00Z",
        "settlement_timer_seconds": 60, "status": "active",
        "notional_value_dollars": "1.0000",
        "yes_bid_dollars": "0.5000", "yes_ask_dollars": "0.5500",
        "no_bid_dollars": "0.4500", "no_ask_dollars": "0.5000",
        "yes_bid_size_fp": "10.00", "yes_ask_size_fp": "11.00",
        "last_price_dollars": "0.5200", "previous_yes_bid_dollars": "0.5000",
        "previous_yes_ask_dollars": "0.5500", "previous_price_dollars": "0.5200",
        "volume_fp": "125.50", "volume_24h_fp": "101.25", "open_interest_fp": "500.00",
        "result": "", "can_close_early": false, "expiration_value": "",
        "rules_primary": "Market rules", "rules_secondary": "",
        "price_level_structure": "linear_cent",
        "price_ranges": [{"start": "0.0000", "end": "1.0000", "step": "0.0100"}],
        "settlement_bounds_type": "default"
    })
}

fn event_fixture() -> serde_json::Value {
    serde_json::json!({
        "event_ticker": "EVT-1", "series_ticker": "SER-1",
        "sub_title": "Sub", "title": "Title", "collateral_return_type": "MECNET",
        "mutually_exclusive": true, "settlement_sources": []
    })
}

// ============================================================================
// Enum Serialization Tests
// ============================================================================

#[test]
fn market_status_query_serializes_correctly() {
    assert_eq!(
        serde_json::to_string(&MarketStatusQuery::Open).unwrap(),
        "\"open\""
    );
    assert_eq!(
        serde_json::to_string(&MarketStatusQuery::Closed).unwrap(),
        "\"closed\""
    );
    assert_eq!(
        serde_json::to_string(&MarketStatusQuery::Settled).unwrap(),
        "\"settled\""
    );
    assert_eq!(
        serde_json::to_string(&MarketStatusQuery::Paused).unwrap(),
        "\"paused\""
    );
    assert_eq!(
        serde_json::to_string(&MarketStatusQuery::Unopened).unwrap(),
        "\"unopened\""
    );
}

#[test]
fn market_status_from_lifecycle_is_best_effort() {
    for (lifecycle, query) in [
        (MarketStatus::Initialized, MarketStatusQuery::Unopened),
        (MarketStatus::Inactive, MarketStatusQuery::Paused),
        (MarketStatus::Active, MarketStatusQuery::Open),
        (MarketStatus::Closed, MarketStatusQuery::Closed),
        (MarketStatus::Determined, MarketStatusQuery::Closed),
        (MarketStatus::Disputed, MarketStatusQuery::Closed),
        (MarketStatus::Amended, MarketStatusQuery::Closed),
        (MarketStatus::Finalized, MarketStatusQuery::Settled),
        (MarketStatus::Unknown, MarketStatusQuery::Unknown),
    ] {
        assert_eq!(MarketStatusQuery::from(lifecycle), query);
    }
}

#[test]
fn market_status_from_query_is_best_effort() {
    assert_eq!(
        MarketStatus::from(MarketStatusQuery::Unopened),
        MarketStatus::Initialized
    );
    assert_eq!(
        MarketStatus::from(MarketStatusQuery::Open),
        MarketStatus::Active
    );
    assert_eq!(
        MarketStatus::from(MarketStatusQuery::Paused),
        MarketStatus::Inactive
    );
    assert_eq!(
        MarketStatus::from(MarketStatusQuery::Closed),
        MarketStatus::Closed
    );
    assert_eq!(
        MarketStatus::from(MarketStatusQuery::Settled),
        MarketStatus::Finalized
    );
    assert_eq!(
        MarketStatus::from(MarketStatusQuery::Unknown),
        MarketStatus::Unknown
    );
}

#[test]
fn market_status_query_try_from_lifecycle_is_strict() {
    assert_eq!(
        MarketStatusQuery::try_from(&MarketStatus::Closed).unwrap(),
        MarketStatusQuery::Closed
    );
    assert_eq!(
        MarketStatusQuery::try_from(&MarketStatus::Unknown).unwrap(),
        MarketStatusQuery::Unknown
    );
    assert!(matches!(
        MarketStatusQuery::try_from(&MarketStatus::Active),
        Err(MarketStatusConversionError::LifecycleToQuery(
            MarketStatus::Active
        ))
    ));
}

#[test]
fn market_status_try_from_query_is_strict() {
    assert_eq!(
        MarketStatus::try_from(&MarketStatusQuery::Closed).unwrap(),
        MarketStatus::Closed
    );
    assert_eq!(
        MarketStatus::try_from(&MarketStatusQuery::Unknown).unwrap(),
        MarketStatus::Unknown
    );
    assert!(matches!(
        MarketStatus::try_from(&MarketStatusQuery::Open),
        Err(MarketStatusConversionError::QueryToLifecycle(
            MarketStatusQuery::Open
        ))
    ));
}

#[test]
fn event_status_serializes_correctly() {
    assert_eq!(
        serde_json::to_string(&EventStatus::Unopened).unwrap(),
        "\"unopened\""
    );
    assert_eq!(
        serde_json::to_string(&EventStatus::Open).unwrap(),
        "\"open\""
    );
    assert_eq!(
        serde_json::to_string(&EventStatus::Closed).unwrap(),
        "\"closed\""
    );
    assert_eq!(
        serde_json::to_string(&EventStatus::Settled).unwrap(),
        "\"settled\""
    );
}

#[test]
fn order_status_serializes_correctly() {
    assert_eq!(
        serde_json::to_string(&OrderStatus::Resting).unwrap(),
        "\"resting\""
    );
    assert_eq!(
        serde_json::to_string(&OrderStatus::Canceled).unwrap(),
        "\"canceled\""
    );
    assert_eq!(
        serde_json::to_string(&OrderStatus::Executed).unwrap(),
        "\"executed\""
    );
}

#[test]
fn yes_no_serializes_correctly() {
    assert_eq!(serde_json::to_string(&YesNo::Yes).unwrap(), "\"yes\"");
    assert_eq!(serde_json::to_string(&YesNo::No).unwrap(), "\"no\"");
}

#[test]
fn buy_sell_serializes_correctly() {
    assert_eq!(serde_json::to_string(&BuySell::Buy).unwrap(), "\"buy\"");
    assert_eq!(serde_json::to_string(&BuySell::Sell).unwrap(), "\"sell\"");
}

#[test]
fn time_in_force_serializes_correctly() {
    assert_eq!(
        serde_json::to_string(&TimeInForce::FillOrKill).unwrap(),
        "\"fill_or_kill\""
    );
    assert_eq!(
        serde_json::to_string(&TimeInForce::GoodTillCanceled).unwrap(),
        "\"good_till_canceled\""
    );
    assert_eq!(
        serde_json::to_string(&TimeInForce::ImmediateOrCancel).unwrap(),
        "\"immediate_or_cancel\""
    );
}

#[test]
fn mve_filter_serializes_correctly() {
    assert_eq!(serde_json::to_string(&MveFilter::Only).unwrap(), "\"only\"");
    assert_eq!(
        serde_json::to_string(&MveFilter::Exclude).unwrap(),
        "\"exclude\""
    );
}

#[test]
fn self_trade_prevention_type_serializes_correctly() {
    assert_eq!(
        serde_json::to_string(&SelfTradePreventionType::TakerAtCross).unwrap(),
        "\"taker_at_cross\""
    );
    assert_eq!(
        serde_json::to_string(&SelfTradePreventionType::Maker).unwrap(),
        "\"maker\""
    );
}

// ============================================================================
// Request Params Serialization Tests
// ============================================================================

#[test]
fn get_markets_params_serializes_with_csv_fields() {
    let params = GetMarketsParams {
        limit: Some(50),
        status: Some(MarketStatusQuery::Open),
        event_ticker: Some("EVT1".into()),
        tickers: Some(vec!["TKR1".into(), "TKR2".into(), "TKR3".into()]),
        ..Default::default()
    };

    let json = serde_json::to_value(&params).unwrap();
    assert_eq!(json["limit"], 50);
    assert_eq!(json["status"], "open");
    assert_eq!(json["event_ticker"], "EVT1");
    assert_eq!(json["tickers"], "TKR1,TKR2,TKR3");
}

#[test]
fn get_markets_params_omits_none_fields() {
    let params = GetMarketsParams {
        limit: Some(100),
        ..Default::default()
    };

    let json = serde_json::to_value(&params).unwrap();
    assert_eq!(json["limit"], 100);
    assert!(json.get("cursor").is_none());
    assert!(json.get("event_ticker").is_none());
    assert!(json.get("status").is_none());
}

#[test]
fn get_events_params_serializes_correctly() {
    let params = GetEventsParams {
        limit: Some(100),
        status: Some(EventStatus::Open),
        with_nested_markets: Some(true),
        ..Default::default()
    };

    let json = serde_json::to_value(&params).unwrap();
    assert_eq!(json["limit"], 100);
    assert_eq!(json["status"], "open");
    assert_eq!(json["with_nested_markets"], true);
}

#[test]
fn get_positions_params_serializes_count_filter_csv() {
    let params = GetPositionsParams {
        count_filter: Some(vec![
            PositionCountFilter::Position,
            PositionCountFilter::TotalTraded,
        ]),
        ..Default::default()
    };

    let json = serde_json::to_value(&params).unwrap();
    assert_eq!(json["count_filter"], "position,total_traded");
}

#[test]
fn get_trades_params_serializes_correctly() {
    let params = GetTradesParams {
        ticker: Some("MKT-1".into()),
        min_ts: Some(1000),
        max_ts: Some(2000),
        limit: Some(5),
        ..Default::default()
    };

    let json = serde_json::to_value(&params).unwrap();
    assert_eq!(json["ticker"], "MKT-1");
    assert_eq!(json["min_ts"], 1000);
    assert_eq!(json["max_ts"], 2000);
    assert_eq!(json["limit"], 5);
}

#[test]
fn get_fills_params_serializes_correctly() {
    let params = GetFillsParams {
        limit: Some(10),
        ticker: Some(vec!["MKT-1".into(), "MKT-2".into()]),
        subaccount: Some(1),
        ..Default::default()
    };

    let json = serde_json::to_value(&params).unwrap();
    assert_eq!(json["limit"], 10);
    assert_eq!(json["ticker"], "MKT-1,MKT-2");
    assert_eq!(json["subaccount"], 1);
}

#[test]
fn get_settlements_params_serializes_correctly() {
    let params = GetSettlementsParams {
        limit: Some(10),
        event_ticker: Some("EVT-1".into()),
        ..Default::default()
    };

    let json = serde_json::to_value(&params).unwrap();
    assert_eq!(json["limit"], 10);
    assert_eq!(json["event_ticker"], "EVT-1");
}

// ============================================================================
// Model Deserialization Tests
// ============================================================================

#[test]
fn error_response_deserializes_details_string() {
    let json = r#"{"code":"bad","message":"oops","details":"extra info","service":"svc"}"#;
    let err: ErrorResponse = serde_json::from_str(json).unwrap();
    assert_eq!(err.code.as_deref(), Some("bad"));
    assert_eq!(err.details.as_deref(), Some("extra info"));
}

#[test]
fn get_series_fee_changes_params_serializes_correctly() {
    let params = GetSeriesFeeChangesParams {
        series_ticker: Some("SERIES-1".into()),
        show_historical: Some(true),
    };

    let json = serde_json::to_value(&params).unwrap();
    assert_eq!(json["series_ticker"], "SERIES-1");
    assert_eq!(json["show_historical"], true);
}

#[test]
fn get_subaccount_transfers_params_serializes_correctly() {
    let params = GetSubaccountTransfersParams {
        cursor: Some("c1".into()),
        limit: Some(20),
    };

    let json = serde_json::to_value(&params).unwrap();
    assert_eq!(json["cursor"], "c1");
    assert_eq!(json["limit"], 20);
}

#[test]
fn historical_params_serialize_correctly() {
    let markets = kalshi_fast::GetHistoricalMarketsParams {
        limit: Some(100),
        cursor: Some("c2".into()),
        tickers: Some("MKT-1,MKT-2".into()),
        series_ticker: None,
        event_ticker: Some("EVT-1".into()),
        mve_filter: Some(MveFilter::Exclude),
    };
    let markets_json = serde_json::to_value(&markets).unwrap();
    assert_eq!(markets_json["limit"], 100);
    assert_eq!(markets_json["cursor"], "c2");
    assert_eq!(markets_json["tickers"], "MKT-1,MKT-2");
    assert_eq!(markets_json["event_ticker"], "EVT-1");
    assert_eq!(markets_json["mve_filter"], "exclude");

    let fills = kalshi_fast::GetHistoricalFillsParams {
        ticker: Some("MKT-1".into()),
        max_ts: Some(1700000000),
        limit: Some(25),
        cursor: Some("c3".into()),
        ..Default::default()
    };
    let fills_json = serde_json::to_value(&fills).unwrap();
    assert_eq!(fills_json["ticker"], "MKT-1");
    assert_eq!(fills_json["max_ts"], 1700000000);
    assert_eq!(fills_json["limit"], 25);
    assert_eq!(fills_json["cursor"], "c3");

    let orders = kalshi_fast::GetHistoricalOrdersParams {
        ticker: Some("MKT-1".into()),
        max_ts: Some(1700000100),
        limit: Some(15),
        cursor: Some("c4".into()),
        ..Default::default()
    };
    let orders_json = serde_json::to_value(&orders).unwrap();
    assert_eq!(orders_json["ticker"], "MKT-1");
    assert_eq!(orders_json["max_ts"], 1700000100);
    assert_eq!(orders_json["limit"], 15);
    assert_eq!(orders_json["cursor"], "c4");

    let candlesticks = kalshi_fast::GetMarketCandlesticksHistoricalParams {
        start_ts: 1700000000,
        end_ts: 1700003600,
        period_interval: 60,
    };
    let candlesticks_json = serde_json::to_value(&candlesticks).unwrap();
    assert_eq!(candlesticks_json["start_ts"], 1700000000);
    assert_eq!(candlesticks_json["end_ts"], 1700003600);
    assert_eq!(candlesticks_json["period_interval"], 60);
}

// ============================================================================
// Response Deserialization Tests
// ============================================================================

#[test]
#[allow(deprecated)]
fn get_balance_response_deserializes() {
    let json = r#"{
        "balance": 100000,
        "portfolio_value": 50000,
        "portfolio_value_dollars": "500.0075",
        "balance_dollars": "1000.0000",
        "updated_ts": 1700000000
    }"#;

    let resp: kalshi_fast::GetBalanceResponse = serde_json::from_str(json).unwrap();
    assert_eq!(resp.balance, 100000);
    assert_eq!(resp.balance_dollars, "1000.0000");
    assert_eq!(resp.portfolio_value, Some(50000));
    assert_eq!(resp.portfolio_value_dollars.as_deref(), Some("500.0075"));
    assert_eq!(resp.updated_ts, 1700000000);

    // The deprecated integer may be dropped; the pre-rollout shape lacks the
    // dollar field. Both must still decode.
    let trimmed: kalshi_fast::GetBalanceResponse =
        serde_json::from_str(r#"{"balance":1,"balance_dollars":"0.0100","updated_ts":1}"#).unwrap();
    assert_eq!(trimmed.portfolio_value, None);
    assert_eq!(trimmed.portfolio_value_dollars, None);
}

#[test]
fn get_markets_response_deserializes() {
    let mut market = market_fixture("MKT-1");
    market["occurrence_datetime"] = "2026-04-16T18:30:00Z".into();
    let json = serde_json::json!({
        "markets": [market, market_fixture("MKT-2")],
        "cursor": "next_cursor_token"
    });
    let resp: kalshi_fast::GetMarketsResponse = serde_json::from_value(json).unwrap();
    assert_eq!(resp.markets.len(), 2);
    assert_eq!(resp.markets[0].event_ticker.as_deref(), Some("EVT-1"));
    assert_eq!(
        resp.markets[0].status,
        Some(kalshi_fast::MarketStatus::Active)
    );
    assert_eq!(resp.markets[0].volume_fp.as_deref(), Some("125.50"));
    assert_eq!(resp.markets[0].volume_24h_fp.as_deref(), Some("101.25"));
    assert_eq!(resp.markets[0].open_interest_fp.as_deref(), Some("500.00"));
    assert_eq!(
        resp.markets[0].occurrence_datetime.as_deref(),
        Some("2026-04-16T18:30:00Z")
    );
    assert_eq!(resp.cursor, Some("next_cursor_token".into()));
}

#[test]
fn get_series_response_deserializes() {
    let json = r#"{
        "series": {
            "ticker": "SERIES-1", "title": "Example Series", "frequency": "daily",
            "category": "Politics", "categories": ["Politics"], "tags": [],
            "settlement_sources": [], "contract_url": "https://example.com/contract",
            "contract_terms_url": "https://example.com/terms", "fee_type": "quadratic",
            "fee_multiplier": 1.0, "additional_prohibitions": []
        }
    }"#;

    let resp: kalshi_fast::GetSeriesResponse = serde_json::from_str(json).unwrap();
    assert_eq!(resp.series.ticker, "SERIES-1");
    assert_eq!(resp.series.title.as_deref(), Some("Example Series"));
}

#[test]
fn get_events_response_deserializes() {
    let json = serde_json::json!({"events": [event_fixture()], "cursor": ""});
    let resp: kalshi_fast::GetEventsResponse = serde_json::from_value(json).unwrap();
    assert_eq!(resp.events.len(), 1);
    assert!(resp.milestones.is_empty());
    assert_eq!(resp.cursor.as_deref(), Some(""));
}

#[test]
fn get_events_response_deserializes_with_milestones() {
    let json = r#"{
        "events": [{
            "event_ticker": "EVT-1", "series_ticker": "SER-1", "sub_title": "Sub",
            "title": "Title", "collateral_return_type": "MECNET",
            "mutually_exclusive": true, "settlement_sources": []
        }],
        "cursor": "next",
        "milestones": [{
            "id": "ms-1",
            "category": "politics",
            "type": "debate",
            "start_date": "2023-11-07T05:31:56Z",
            "related_event_tickers": ["EVT-1"],
            "title": "Debate Night",
            "notification_message": "Debate starts now",
            "details": {"network": "PBS"},
            "primary_event_tickers": ["EVT-1"],
            "last_updated_ts": "2023-11-07T05:31:56Z",
            "end_date": "2023-11-08T05:31:56Z",
            "source_id": "src-1",
            "source_ids": {"provider": "kalshi"}
        }]
    }"#;

    let resp: kalshi_fast::GetEventsResponse = serde_json::from_str(json).unwrap();
    assert_eq!(resp.events.len(), 1);
    assert_eq!(resp.cursor.as_deref(), Some("next"));
    assert_eq!(resp.milestones.len(), 1);
    assert_eq!(resp.milestones[0].id.as_deref(), Some("ms-1"));
    assert_eq!(resp.milestones[0].milestone_type.as_deref(), Some("debate"));
}

#[test]
#[allow(deprecated)]
fn get_event_response_deserializes_rich_schema_fields() {
    let mut event = event_fixture();
    event["category"] = "Politics".into();
    event["product_metadata"] = serde_json::json!({"category": "election"});
    event["strike_date"] = "2026-04-16T18:30:00Z".into();
    let mut market = market_fixture("MKT-1");
    market["occurrence_datetime"] = "2026-04-16T18:30:00Z".into();
    market["strike_type"] = "greater".into();
    market["floor_strike"] = 100.0.into();
    let json = serde_json::json!({"event": event, "markets": [market]});
    let resp: kalshi_fast::GetEventResponse = serde_json::from_value(json).unwrap();
    assert_eq!(resp.event.event_ticker, "EVT-1");
    assert_eq!(resp.event.collateral_return_type.as_deref(), Some("MECNET"));
    assert_eq!(resp.event.mutually_exclusive, Some(true));
    assert_eq!(resp.markets.len(), 1);
    assert_eq!(resp.markets[0].yes_bid_size_fp.as_deref(), Some("10.00"));
    assert_eq!(
        resp.markets[0].occurrence_datetime.as_deref(),
        Some("2026-04-16T18:30:00Z")
    );
    assert_eq!(resp.markets[0].strike_type.as_deref(), Some("greater"));
}

#[test]
fn batch_get_market_candlesticks_response_deserializes_typed() {
    let json = r#"{
        "markets": [{
            "market_ticker": "MKT-1",
            "candlesticks": [{
                "end_period_ts": 123,
                "yes_bid": {
                    "open_dollars": "0.1000",
                    "low_dollars": "0.0900",
                    "high_dollars": "0.1100",
                    "close_dollars": "0.1000"
                },
                "yes_ask": {
                    "open_dollars": "0.2000",
                    "low_dollars": "0.1900",
                    "high_dollars": "0.2100",
                    "close_dollars": "0.2000"
                },
                "price": {
                    "open_dollars": "0.1500",
                    "low_dollars": "0.1400",
                    "high_dollars": "0.1600",
                    "close_dollars": "0.1500",
                    "mean_dollars": "0.1505",
                    "previous_dollars": "0.1300",
                    "min_dollars": "0.1200",
                    "max_dollars": "0.1700"
                },
                "volume_fp": "10.00",
                "open_interest_fp": "20.00"
            }]
        }]
    }"#;

    let resp: kalshi_fast::BatchGetMarketCandlesticksResponse = serde_json::from_str(json).unwrap();
    assert_eq!(resp.markets.len(), 1);
    assert_eq!(resp.markets[0].market_ticker, "MKT-1");
    assert_eq!(resp.markets[0].candlesticks.len(), 1);
    assert_eq!(
        resp.markets[0].candlesticks[0]
            .price
            .mean_dollars
            .as_deref(),
        Some("0.1505")
    );
}

#[test]
fn get_event_candlesticks_response_deserializes_nested_market_arrays() {
    let json = r#"{
        "market_tickers": ["MKT-1"],
        "market_candlesticks": [[{
            "end_period_ts": 123,
            "yes_bid": {
                "open_dollars": "0.1000",
                "low_dollars": "0.0900",
                "high_dollars": "0.1100",
                "close_dollars": "0.1000"
            },
            "yes_ask": {
                "open_dollars": "0.2000",
                "low_dollars": "0.1900",
                "high_dollars": "0.2100",
                "close_dollars": "0.2000"
            },
            "price": {
                "open_dollars": "0.1500",
                "low_dollars": "0.1400",
                "high_dollars": "0.1600",
                "close_dollars": "0.1500",
                "mean_dollars": "0.1500",
                "previous_dollars": "0.1300",
                "min_dollars": "0.1200",
                "max_dollars": "0.1700"
            },
            "volume_fp": "10.00",
            "open_interest_fp": "20.00"
        }]],
        "adjusted_end_ts": 123
    }"#;

    let resp: kalshi_fast::GetEventCandlesticksResponse = serde_json::from_str(json).unwrap();
    assert_eq!(resp.market_tickers, vec!["MKT-1"]);
    assert_eq!(resp.market_candlesticks.len(), 1);
    assert_eq!(resp.market_candlesticks[0].len(), 1);
    assert_eq!(resp.market_candlesticks[0][0].open_interest_fp, "20.00");
}

#[test]
fn batch_get_market_candlesticks_response_deserializes_synthetic_null_ohlc() {
    let json = r#"{
        "markets": [{
            "market_ticker": "MKT-1",
            "candlesticks": [{
                "end_period_ts": 124,
                "yes_bid": {
                    "open_dollars": "0.1000",
                    "low_dollars": "0.0900",
                    "high_dollars": "0.1100",
                    "close_dollars": "0.1000"
                },
                "yes_ask": {
                    "open_dollars": "0.2000",
                    "low_dollars": "0.1900",
                    "high_dollars": "0.2100",
                    "close_dollars": "0.2000"
                },
                "price": {
                    "open_dollars": null,
                    "low_dollars": null,
                    "high_dollars": null,
                    "close_dollars": null,
                    "mean_dollars": null,
                    "previous_dollars": null,
                    "min_dollars": null,
                    "max_dollars": null
                },
                "volume_fp": "0.00",
                "open_interest_fp": "0.00"
            }]
        }]
    }"#;

    let resp: kalshi_fast::BatchGetMarketCandlesticksResponse = serde_json::from_str(json).unwrap();
    let candle = &resp.markets[0].candlesticks[0];
    assert_eq!(candle.yes_bid.open_dollars.as_deref(), Some("0.1000"));
    assert_eq!(candle.yes_ask.close_dollars.as_deref(), Some("0.2000"));
    assert_eq!(candle.price.open_dollars, None);
    assert_eq!(candle.price.mean_dollars, None);
}

#[test]
fn get_market_candlesticks_historical_response_deserializes() {
    let json = r#"{
        "ticker": "MKT-1",
        "candlesticks": [{
            "end_period_ts": 1700003600,
            "yes_bid": {
                "open": "0.1000",
                "low": "0.0900",
                "high": "0.1100",
                "close": "0.1000"
            },
            "yes_ask": {
                "open": "0.2000",
                "low": "0.1900",
                "high": "0.2100",
                "close": "0.2000"
            },
            "price": {
                "open": "0.1500",
                "low": "0.1400",
                "high": "0.1600",
                "close": "0.1500",
                "mean": "0.1500",
                "previous": "0.1400"
            },
            "volume": "10.00",
            "open_interest": "20.00"
        }]
    }"#;

    let resp: kalshi_fast::GetMarketCandlesticksHistoricalResponse =
        serde_json::from_str(json).unwrap();
    assert_eq!(resp.ticker, "MKT-1");
    assert_eq!(resp.candlesticks.len(), 1);
    assert_eq!(resp.candlesticks[0].yes_bid.open, "0.1000");
    assert_eq!(resp.candlesticks[0].price.mean.as_deref(), Some("0.1500"));
    assert_eq!(resp.candlesticks[0].volume, "10.00");
}

#[test]
fn get_historical_cutoff_response_deserializes() {
    let json = r#"{
        "market_settled_ts": "2025-01-01T00:00:00Z",
        "trades_created_ts": "2025-01-02T00:00:00Z",
        "orders_updated_ts": "2025-01-03T00:00:00Z"
    }"#;

    let resp: kalshi_fast::GetHistoricalCutoffResponse = serde_json::from_str(json).unwrap();
    assert_eq!(resp.market_settled_ts, "2025-01-01T00:00:00Z");
    assert_eq!(resp.trades_created_ts, "2025-01-02T00:00:00Z");
    assert_eq!(resp.orders_updated_ts, "2025-01-03T00:00:00Z");
}

#[test]
fn get_positions_response_deserializes() {
    let json = r#"{
        "market_positions": [{
            "ticker": "MKT-1",
            "total_traded_dollars": "12.3400",
            "position_fp": "5.00",
            "market_exposure_dollars": "3.2100",
            "realized_pnl_dollars": "1.1100",
            "exchange_index": 0,
            "fees_paid_dollars": "0.2200",
            "last_updated_ts": "2026-04-16T12:00:00Z",
            "netting_enabled": false
        }],
        "event_positions": [{
            "event_ticker": "EVT-1",
            "total_cost_dollars": "12.3400",
            "total_cost_shares_fp": "10.00",
            "event_exposure_dollars": "3.2100",
            "realized_pnl_dollars": "1.1100",
            "fees_paid_dollars": "0.2200"
        }],
        "cursor": "abc123"
    }"#;

    let resp: kalshi_fast::GetPositionsResponse = serde_json::from_str(json).unwrap();
    assert_eq!(resp.market_positions.len(), 1);
    assert_eq!(resp.market_positions[0].position_fp, "5.00");
    assert_eq!(resp.event_positions.len(), 1);
    assert_eq!(resp.cursor, Some("abc123".into()));
}

#[test]
fn positions_page_from_response() {
    let json = r#"{
        "market_positions": [{
            "ticker": "MKT-1",
            "total_traded_dollars": "12.3400",
            "position_fp": "5.00",
            "market_exposure_dollars": "3.2100",
            "realized_pnl_dollars": "1.1100",
            "exchange_index": 0,
            "fees_paid_dollars": "0.2200",
            "last_updated_ts": "2026-04-16T12:00:00Z",
            "netting_enabled": false
        }],
        "event_positions": [{
            "event_ticker": "EVT-1",
            "total_cost_dollars": "12.3400",
            "total_cost_shares_fp": "10.00",
            "event_exposure_dollars": "3.2100",
            "realized_pnl_dollars": "1.1100",
            "fees_paid_dollars": "0.2200"
        }],
        "cursor": "abc123"
    }"#;

    let resp: kalshi_fast::GetPositionsResponse = serde_json::from_str(json).unwrap();
    let page: kalshi_fast::PositionsPage = resp.into();
    assert_eq!(page.market_positions.len(), 1);
    assert_eq!(page.event_positions.len(), 1);
    assert_eq!(page.event_positions[0].total_cost_shares_fp, "10.00");
}

#[test]
fn get_market_orderbook_response_deserializes() {
    let json = r#"{
        "orderbook_fp": {
            "yes_dollars": [["0.50", "100.00"]],
            "no_dollars": [["0.49", "200.00"]]
        }
    }"#;

    let resp: GetMarketOrderbookResponse = serde_json::from_str(json).unwrap();
    assert_eq!(resp.orderbook_fp.yes_dollars.len(), 1);
}

#[test]
fn get_trades_response_deserializes() {
    let json = r#"{
        "trades": [{
            "trade_id": "t1",
            "ticker": "MKT-1",
            "count_fp": "2.00",
            "yes_price_dollars": "0.5500",
            "no_price_dollars": "0.4500",
            "taker_side": "yes",
            "taker_outcome_side": "yes",
            "taker_book_side": "bid",
            "is_block_trade": false,
            "created_time": "2026-04-16T12:00:00Z"
        }],
        "cursor": "c1"
    }"#;

    let resp: GetTradesResponse = serde_json::from_str(json).unwrap();
    assert_eq!(resp.trades.len(), 1);
    assert_eq!(resp.trades[0].count_fp, "2.00");
    // Normalized direction fields added 2026-05-07.
    assert!(matches!(
        resp.trades[0].taker_outcome_side,
        TradeTakerSide::Yes
    ));
    assert!(matches!(resp.trades[0].taker_book_side, BookSide::Bid));
    assert_eq!(resp.cursor, Some("c1".into()));
}

#[test]
fn get_exchange_status_response_deserializes() {
    let json = r#"{
        "exchange_active": true,
        "trading_active": false,
        "exchange_estimated_resume_time": "2025-01-01T00:00:00Z"
    }"#;

    let resp: GetExchangeStatusResponse = serde_json::from_str(json).unwrap();
    assert!(resp.exchange_active);
    assert!(!resp.trading_active);
    assert_eq!(
        resp.exchange_estimated_resume_time.as_deref(),
        Some("2025-01-01T00:00:00Z")
    );
}

#[test]
fn get_exchange_schedule_response_deserializes() {
    let json = r#"{
        "schedule": {
            "standard_hours": [
                {
                    "start_time":"09:00",
                    "end_time":"17:00",
                    "monday":[{"open_time":"09:00","close_time":"17:00"}]
                }
            ],
            "maintenance_windows": [
                {"start_datetime":"2025-01-01T00:00:00Z","end_datetime":"2025-01-01T01:00:00Z"}
            ]
        }
    }"#;

    let resp: GetExchangeScheduleResponse = serde_json::from_str(json).unwrap();
    assert_eq!(resp.schedule.standard_hours.len(), 1);
    assert_eq!(resp.schedule.maintenance_windows.len(), 1);
}

#[test]
fn get_user_data_timestamp_response_deserializes() {
    let json = r#"{"as_of_time":"2025-01-01T00:00:00Z"}"#;

    let resp: GetUserDataTimestampResponse = serde_json::from_str(json).unwrap();
    assert_eq!(resp.as_of_time, "2025-01-01T00:00:00Z");
}

#[test]
fn get_series_fee_changes_response_deserializes() {
    let json = r#"{
        "series_fee_change_arr": [
            {"id":"fee-1","series_ticker":"SERIES-1","fee_type":"quadratic_with_combo_maker_fees","fee_multiplier":0.5,"scheduled_ts":"2025-01-01T00:00:00Z"}
        ]
    }"#;

    let resp: GetSeriesFeeChangesResponse = serde_json::from_str(json).unwrap();
    assert_eq!(resp.series_fee_change_arr.len(), 1);
    assert!(matches!(
        resp.series_fee_change_arr[0].fee_type,
        kalshi_fast::FeeType::QuadraticWithComboMakerFees
    ));
    assert_eq!(resp.series_fee_change_arr[0].series_ticker, "SERIES-1");
    assert_eq!(resp.series_fee_change_arr[0].id, "fee-1");
    assert_eq!(resp.series_fee_change_arr[0].fee_multiplier, 0.5);
    assert_eq!(
        resp.series_fee_change_arr[0].scheduled_ts,
        "2025-01-01T00:00:00Z"
    );
}

#[test]
fn get_fills_response_deserializes() {
    let json = r#"{
        "fills": [{
            "fill_id": "f1",
            "order_id": "o1",
            "trade_id": "t1",
            "ticker": "MKT-1",
            "exchange_index": 0,
            "outcome_side": "yes",
            "book_side": "bid",
            "market_ticker": "MKT-1",
            "side": "yes",
            "action": "buy",
            "count_fp": "1.00",
            "yes_price_dollars": "0.5500",
            "no_price_dollars": "0.4500",
            "is_taker": true,
            "fee_cost": "0.0100"
        }],
        "cursor": "c1"
    }"#;

    let resp: GetFillsResponse = serde_json::from_str(json).unwrap();
    assert_eq!(resp.fills.len(), 1);
    assert_eq!(resp.cursor, "c1");
}

#[test]
fn get_settlements_response_deserializes() {
    let json = r#"{
        "settlements": [{
            "ticker": "MKT-1",
            "exchange_index": 0,
            "event_ticker": "EVT-1",
            "market_result": "yes",
            "yes_count_fp": "1.00",
            "yes_total_cost_dollars": "0.5500",
            "no_count_fp": "0.00",
            "no_total_cost_dollars": "0.0000",
            "revenue": 100,
            "settled_time": "2026-04-02T00:00:00Z",
            "fee_cost": "0.0100"
        }],
        "cursor": ""
    }"#;

    let resp: GetSettlementsResponse = serde_json::from_str(json).unwrap();
    assert_eq!(resp.settlements.len(), 1);
    assert_eq!(resp.cursor.as_deref(), Some(""));
}

#[test]
fn get_account_api_limits_response_deserializes() {
    let json = r#"{
        "usage_tier": "basic",
        "read":  {"refill_rate": 20, "bucket_capacity": 200},
        "write": {"refill_rate": 10, "bucket_capacity": 20},
        "grants": [
            {"exchange_instance":"event_contract","level":"premier","source":"volume"},
            {"exchange_instance":"margined","level":"paragon","expires_ts":9999999999,"source":"manual"}
        ]
    }"#;

    let resp: GetAccountApiLimitsResponse = serde_json::from_str(json).unwrap();
    assert_eq!(resp.usage_tier, "basic");
    assert_eq!(resp.read.refill_rate, 20);
    assert_eq!(resp.read.bucket_capacity, 200);
    assert_eq!(resp.write.refill_rate, 10);
    assert_eq!(resp.grants.len(), 2);
    assert_eq!(resp.grants[0].level, "premier");
    assert_eq!(resp.grants[0].source, "volume");
    assert!(resp.grants[0].expires_ts.is_none());
    assert_eq!(resp.grants[1].expires_ts, Some(9999999999));
}

#[test]
fn get_account_api_limits_response_tolerates_missing_grants() {
    // Defensive: a payload without `grants` should still parse (empty vec).
    let json = r#"{
        "usage_tier": "basic",
        "read":  {"refill_rate": 20, "bucket_capacity": 200},
        "write": {"refill_rate": 10, "bucket_capacity": 20}
    }"#;
    let resp: GetAccountApiLimitsResponse = serde_json::from_str(json).unwrap();
    assert!(resp.grants.is_empty());
}

#[test]
fn get_account_endpoint_costs_response_deserializes() {
    let json = r#"{
        "default_cost": 10,
        "endpoint_costs": [
            {"method":"POST","path":"/portfolio/events/orders","cost":100},
            {"method":"DELETE","path":"/portfolio/events/orders/batched","cost":50}
        ]
    }"#;

    let resp: GetAccountEndpointCostsResponse = serde_json::from_str(json).unwrap();
    assert_eq!(resp.default_cost, 10);
    assert_eq!(resp.endpoint_costs.len(), 2);
    assert_eq!(resp.endpoint_costs[0].method, "POST");
    assert_eq!(resp.endpoint_costs[0].path, "/portfolio/events/orders");
    assert_eq!(resp.endpoint_costs[0].cost, 100);

    // Tolerates missing/null endpoint_costs.
    let resp: GetAccountEndpointCostsResponse =
        serde_json::from_str(r#"{"default_cost": 10}"#).unwrap();
    assert!(resp.endpoint_costs.is_empty());
}

#[test]
fn get_subaccount_balances_response_deserializes() {
    let json = r#"{
        "subaccount_balances": [{"subaccount_number":1,"exchange_index":0,"balance":"100.0000","updated_ts":1700000000}]
    }"#;

    let resp: GetSubaccountBalancesResponse = serde_json::from_str(json).unwrap();
    assert_eq!(resp.subaccount_balances.len(), 1);
    assert_eq!(resp.subaccount_balances[0].balance, "100.0000");
}

#[test]
fn create_subaccount_response_deserializes() {
    let json = r#"{"subaccount_number": 2}"#;

    let resp: CreateSubaccountResponse = serde_json::from_str(json).unwrap();
    assert_eq!(resp.subaccount_number, 2);
}

#[test]
fn get_subaccount_transfers_response_deserializes() {
    let json = r#"{
        "transfers": [
            {"transfer_id":"t1","from_subaccount":0,"to_subaccount":1,"amount_cents":100,"created_ts":1700000000,"exchange_index":0}
        ],
        "cursor": "c1"
    }"#;

    let resp: GetSubaccountTransfersResponse = serde_json::from_str(json).unwrap();
    assert_eq!(resp.transfers[0].transfer_id, "t1");
    assert_eq!(resp.cursor, Some("c1".into()));
}

#[test]
fn apply_subaccount_transfer_response_deserializes() {
    let json = r#"{}"#;
    let _resp: ApplySubaccountTransferResponse = serde_json::from_str(json).unwrap();
}

// ============================================================================
// Validation Tests
// ============================================================================

#[test]
fn get_markets_params_validates_limit_bounds() {
    // Zero is valid.
    let params = GetMarketsParams {
        limit: Some(0),
        ..Default::default()
    };
    assert!(params.validate().is_ok());

    // Over 1000 is invalid
    let params = GetMarketsParams {
        limit: Some(1001),
        ..Default::default()
    };
    assert!(params.validate().is_err());

    // 1000 is valid
    let params = GetMarketsParams {
        limit: Some(1000),
        ..Default::default()
    };
    assert!(params.validate().is_ok());

    // 1 is valid
    let params = GetMarketsParams {
        limit: Some(1),
        ..Default::default()
    };
    assert!(params.validate().is_ok());
}

#[test]
fn get_markets_params_validates_timestamp_mutual_exclusion() {
    // created_ts and close_ts together is invalid
    let params = GetMarketsParams {
        min_created_ts: Some(1000),
        min_close_ts: Some(2000),
        ..Default::default()
    };
    assert!(params.validate().is_err());

    // created_ts and settled_ts together is invalid
    let params = GetMarketsParams {
        max_created_ts: Some(1000),
        min_settled_ts: Some(2000),
        ..Default::default()
    };
    assert!(params.validate().is_err());

    // min_updated_ts cannot combine with other filters
    let params = GetMarketsParams {
        min_updated_ts: Some(1000),
        status: Some(MarketStatusQuery::Open),
        ..Default::default()
    };
    assert!(params.validate().is_err());

    // min_updated_ts with mve_filter=only is invalid
    let params = GetMarketsParams {
        min_updated_ts: Some(1000),
        mve_filter: Some(MveFilter::Only),
        ..Default::default()
    };
    assert!(params.validate().is_err());

    // min_updated_ts with mve_filter=exclude is valid
    let params = GetMarketsParams {
        min_updated_ts: Some(1000),
        mve_filter: Some(MveFilter::Exclude),
        ..Default::default()
    };
    assert!(params.validate().is_ok());
}

#[test]
fn get_events_params_validates_limit_bounds() {
    let params = GetEventsParams {
        limit: Some(0),
        ..Default::default()
    };
    assert!(params.validate().is_err());

    let params = GetEventsParams {
        limit: Some(201),
        ..Default::default()
    };
    assert!(params.validate().is_err());

    let params = GetEventsParams {
        limit: Some(200),
        ..Default::default()
    };
    assert!(params.validate().is_ok());
}

#[test]
fn get_order_queue_positions_params_allows_unfiltered_requests() {
    assert!(GetOrderQueuePositionsParams::default().validate().is_ok());
}

// ============================================================================
// Optional Field Deserialization Tests (image_url / color_code)
// ============================================================================

#[test]
fn event_metadata_deserializes_with_all_fields() {
    let json = r##"{
        "image_url": "https://example.com/img.png",
        "featured_image_url": "https://example.com/feat.png",
        "market_details": [{"market_ticker": "MKT-1", "image_url": "https://example.com/m.png", "color_code": "#FF0000"}],
        "settlement_sources": [],
        "new_field_from_changelog": "kept"
    }"##;

    let meta: EventMetadata = serde_json::from_str(json).unwrap();
    assert_eq!(
        meta.image_url.as_deref(),
        Some("https://example.com/img.png")
    );
    assert_eq!(
        meta.featured_image_url.as_deref(),
        Some("https://example.com/feat.png")
    );
    assert_eq!(meta.market_details.len(), 1);
    assert_eq!(meta.market_details[0].market_ticker, "MKT-1");
    assert_eq!(
        meta.market_details[0].image_url.as_deref(),
        Some("https://example.com/m.png")
    );
    assert_eq!(
        meta.market_details[0].color_code.as_deref(),
        Some("#FF0000")
    );
    assert_eq!(
        meta.extra
            .get("new_field_from_changelog")
            .and_then(|v| v.as_str()),
        Some("kept")
    );
}

#[test]
fn event_metadata_deserializes_without_image_url() {
    let json = r#"{
        "market_details": [],
        "settlement_sources": []
    }"#;

    let meta: EventMetadata = serde_json::from_str(json).unwrap();
    assert!(meta.image_url.is_none());
    assert!(meta.featured_image_url.is_none());
}

#[test]
fn market_metadata_deserializes_without_image_url() {
    let json = r#"{"market_ticker": "MKT-1"}"#;

    let meta: MarketMetadata = serde_json::from_str(json).unwrap();
    assert_eq!(meta.market_ticker, "MKT-1");
    assert!(meta.image_url.is_none());
    assert!(meta.color_code.is_none());
}

#[test]
fn event_data_deserializes_with_partial_product_metadata() {
    let mut json = event_fixture();
    json["product_metadata"] = serde_json::json!({
        "market_details": [], "settlement_sources": [], "new_product_flag": true
    });
    let event: EventData = serde_json::from_value(json).unwrap();
    assert_eq!(event.event_ticker, "EVT-1");
    let meta = event.product_metadata.unwrap();
    assert_eq!(
        meta.get("new_product_flag").and_then(|v| v.as_bool()),
        Some(true)
    );
}

#[test]
#[allow(deprecated)]
fn get_event_response_deserializes_nested_event_markets() {
    let mut event = event_fixture();
    let mut nested_market = market_fixture("MKT-NESTED-1");
    nested_market["yes_bid_dollars"] = "0.5600".into();
    let mut top_market = market_fixture("MKT-TOP-1");
    top_market["yes_bid_dollars"] = "0.6600".into();
    event["markets"] = serde_json::json!([nested_market]);
    let json = serde_json::json!({"event": event, "markets": [top_market]});
    let resp: kalshi_fast::GetEventResponse = serde_json::from_value(json).unwrap();
    let nested = resp.event.markets.as_ref().unwrap();
    assert_eq!(nested.len(), 1);
    assert_eq!(nested[0].ticker, "MKT-NESTED-1");
    assert_eq!(resp.markets.len(), 1);
    assert_eq!(resp.markets[0].ticker, "MKT-TOP-1");
}

#[test]
fn get_api_keys_response_deserializes_typed() {
    let json = r#"{
        "api_keys": [{
            "api_key_id": "key-1",
            "name": "test key",
            "scopes": ["read", "write"]
        }]
    }"#;

    let resp: kalshi_fast::GetApiKeysResponse = serde_json::from_str(json).unwrap();
    assert_eq!(resp.api_keys.len(), 1);
    assert_eq!(resp.api_keys[0].api_key_id, "key-1");
    assert_eq!(resp.api_keys[0].scopes, vec!["read", "write"]);
}

#[test]
fn quotes_and_rfqs_responses_deserialize_typed() {
    let quotes_json = r#"{
        "quotes": [{
            "id": "q-1",
            "rfq_id": "r-1",
            "creator_id": "u-1",
            "rfq_creator_id": "u-2",
            "market_ticker": "MKT-1",
            "contracts_fp": "10.00",
            "yes_bid_dollars": "0.4400",
            "no_bid_dollars": "0.5600",
            "created_ts": "2023-11-07T05:31:56Z",
            "updated_ts": "2023-11-07T05:31:56Z",
            "status": "open",
            "rfq_target_cost_dollars": "100.0000"
        }]
    }"#;
    let quotes: kalshi_fast::GetQuotesResponse = serde_json::from_str(quotes_json).unwrap();
    assert_eq!(quotes.quotes.len(), 1);
    assert_eq!(quotes.quotes[0].rfq_creator_id, "u-2");
    assert_eq!(
        quotes.quotes[0].rfq_target_cost_dollars.as_deref(),
        Some("100.0000")
    );

    let rfqs_json = r#"{
        "rfqs": [{
            "id": "r-1",
            "creator_id": "u-1",
            "market_ticker": "MKT-1",
            "contracts_fp": "10.00",
            "target_cost_dollars": "100.0000",
            "status": "open",
            "created_ts": "2023-11-07T05:31:56Z"
        }]
    }"#;
    let rfqs: kalshi_fast::GetRFQsResponse = serde_json::from_str(rfqs_json).unwrap();
    assert_eq!(rfqs.rfqs.len(), 1);
    assert_eq!(
        rfqs.rfqs[0].target_cost_dollars.as_deref(),
        Some("100.0000")
    );
}

#[test]
fn multivariate_collections_response_deserializes_typed() {
    let json = r#"{
        "multivariate_contracts": [{
            "collection_ticker": "COL-1",
            "series_ticker": "SER-1",
            "title": "Collection",
            "description": "Desc",
            "open_date": "2023-11-07T05:31:56Z",
            "close_date": "2023-11-07T05:31:56Z",
            "associated_events": [{
                "ticker": "EVT-1",
                "is_yes_only": false,
                "active_quoters": ["u-1"]
            }],
            "associated_event_tickers": ["EVT-1"],
            "is_ordered": false,
            "is_single_market_per_event": true,
            "is_all_yes": false,
            "size_min": 1,
            "size_max": 2,
            "functional_description": "f(x)",
            "price_level_structure": "linear_cent",
            "price_ranges": [{"start":"0.0000","end":"1.0000","step":"0.0100"}]
        }]
    }"#;

    let resp: kalshi_fast::GetMultivariateEventCollectionsResponse =
        serde_json::from_str(json).unwrap();
    assert_eq!(resp.multivariate_contracts.len(), 1);
    assert_eq!(
        resp.multivariate_contracts[0].associated_events[0].ticker,
        "EVT-1"
    );
}

#[test]
fn fills_deserialize_current_schema() {
    let json = r#"{
        "fills": [{
            "fill_id": "f-1",
            "order_id": "o-1",
            "trade_id": "t-1",
            "ticker": "MKT-1",
            "market_ticker": "MKT-1",
            "exchange_index": 0,
            "outcome_side": "yes",
            "book_side": "bid",
            "side": "yes",
            "action": "buy",
            "count_fp": "1.00",
            "yes_price_dollars": "0.5500",
            "no_price_dollars": "0.4500",
            "is_taker": true,
            "fee_cost": "0.0100",
            "ts": 1771113600
        }],
        "cursor": ""
    }"#;
    let current: kalshi_fast::GetFillsResponse = serde_json::from_str(json).unwrap();
    assert_eq!(current.fills[0].yes_price_dollars, "0.5500");
    assert_eq!(current.fills[0].no_price_dollars, "0.4500");
    assert_eq!(current.fills[0].ts, Some(1771113600));
}

#[test]
#[allow(deprecated)]
fn settlements_deserialize_current_schema() {
    let json = r#"{
        "settlements": [{
            "ticker": "MKT-1",
            "exchange_index": 0,
            "event_ticker": "EVT-1",
            "market_result": "scalar",
            "yes_count_fp": "1.00",
            "yes_total_cost_dollars": "0.5500",
            "no_count_fp": "0.00",
            "no_total_cost_dollars": "0.0000",
            "revenue": 100,
            "revenue_dollars": "1.0081",
            "settled_time": "2026-04-02T00:00:00Z",
            "fee_cost": "0.0100",
            "value": 99,
            "value_dollars": "0.9981"
        }, {
            "ticker": "MKT-2",
            "exchange_index": 0,
            "event_ticker": "EVT-1",
            "market_result": "",
            "yes_count_fp": "0.00",
            "yes_total_cost_dollars": "0.0000",
            "no_count_fp": "0.00",
            "no_total_cost_dollars": "0.0000",
            "settled_time": "2026-04-02T00:00:00Z",
            "fee_cost": "0.0000"
        }]
    }"#;
    let current: kalshi_fast::GetSettlementsResponse = serde_json::from_str(json).unwrap();
    assert_eq!(current.settlements[0].yes_total_cost_dollars, "0.5500");
    assert_eq!(current.settlements[0].no_total_cost_dollars, "0.0000");
    assert_eq!(current.settlements[0].revenue, Some(100));
    assert_eq!(
        current.settlements[0].revenue_dollars.as_deref(),
        Some("1.0081")
    );
    assert_eq!(
        current.settlements[0].value_dollars.as_deref(),
        Some("0.9981")
    );
    // Deprecated cents fields may be dropped; an absent value is not "0.0000".
    assert_eq!(current.settlements[1].revenue, None);
    assert_eq!(current.settlements[1].value_dollars, None);
    assert_eq!(
        current.settlements[1].market_result,
        kalshi_fast::SettlementResult::Unset
    );
    assert_eq!(
        current.settlements[0].market_result,
        kalshi_fast::SettlementResult::Scalar
    );
    assert_eq!(current.settlements[0].value, Some(99));
}

#[test]
fn queue_positions_forecast_and_structured_targets_deserialize_typed() {
    let queue_json = r#"{
        "queue_positions": [{
            "order_id": "o-1",
            "market_ticker": "MKT-1",
            "queue_position_fp": "4.00"
        }]
    }"#;
    let queue: kalshi_fast::GetOrderQueuePositionsResponse =
        serde_json::from_str(queue_json).unwrap();
    assert_eq!(queue.queue_positions.len(), 1);
    assert_eq!(queue.queue_positions[0].queue_position_fp, "4.00");

    let forecast_json = r#"{
        "forecast_history": [{
            "event_ticker": "EVT-1",
            "end_period_ts": 123,
            "period_interval": 60,
            "percentile_points": [{
                "percentile": 5000,
                "raw_numerical_forecast": 12.3,
                "numerical_forecast": 12.3,
                "formatted_forecast": "12.3"
            }]
        }]
    }"#;
    let forecast: kalshi_fast::GetEventForecastPercentilesHistoryResponse =
        serde_json::from_str(forecast_json).unwrap();
    assert_eq!(forecast.forecast_history.len(), 1);
    assert_eq!(forecast.forecast_history[0].percentile_points.len(), 1);

    let targets_json = r#"{
        "structured_targets": [{
            "id": "st-1",
            "name": "Target 1",
            "type": "politics",
            "details": {"k":"v"},
            "source_id": "source-1",
            "source_ids": {"alt":"a-1"},
            "last_updated_ts": "2023-11-07T05:31:56Z"
        }]
    }"#;
    let targets: kalshi_fast::GetStructuredTargetsResponse =
        serde_json::from_str(targets_json).unwrap();
    assert_eq!(targets.structured_targets.len(), 1);
    assert_eq!(
        targets.structured_targets[0].target_type.as_deref(),
        Some("politics")
    );
}

// ============================================================================
// 2026-12 refresh: removed, deprecated and new shapes
// ============================================================================

#[test]
fn market_drops_removed_fields_and_reads_allowed_leg_misses() {
    let mut market = market_fixture("KXMVE-1");
    // Removed upstream; a stray legacy key lands in `extra`, not a typed field.
    market["expiration_time"] = "2026-05-01T00:00:00Z".into();
    market["mve_collection_ticker"] = "KXMVE-C".into();
    market["allowed_leg_misses"] = 2.into();
    let market: kalshi_fast::Market = serde_json::from_value(market).unwrap();
    assert_eq!(market.allowed_leg_misses, Some(2));
    assert_eq!(
        market.latest_expiration_time.as_deref(),
        Some("2026-05-01T00:00:00Z")
    );
    assert!(market.extra.contains_key("expiration_time"));

    let single: kalshi_fast::Market = serde_json::from_value(market_fixture("MKT-1")).unwrap();
    assert_eq!(single.allowed_leg_misses, None);
}

#[test]
#[allow(deprecated)]
fn multivariate_collection_tolerates_removal_of_deprecated_flags() {
    let mut collection = serde_json::json!({
        "collection_ticker": "KXMVE-C", "series_ticker": "KXMVE", "title": "t",
        "description": "d", "open_date": "2026-01-01T00:00:00Z",
        "close_date": "2027-01-01T00:00:00Z",
        "associated_events": [{"ticker": "EVT-1", "is_yes_only": true}],
        "associated_event_tickers": ["EVT-1"], "is_ordered": false,
        "is_single_market_per_event": true, "is_all_yes": true,
        "size_min": 2, "size_max": 10, "functional_description": "f",
        "price_level_structure": "linear_cent", "price_ranges": [],
        "allowed_leg_misses": 1
    });
    let full: kalshi_fast::MultivariateEventCollection =
        serde_json::from_value(collection.clone()).unwrap();
    assert_eq!(full.allowed_leg_misses, Some(1));
    assert_eq!(full.is_ordered, Some(false));
    assert_eq!(full.is_all_yes, Some(true));

    let object = collection.as_object_mut().unwrap();
    for deprecated in [
        "associated_event_tickers",
        "is_ordered",
        "is_single_market_per_event",
        "is_all_yes",
        "allowed_leg_misses",
    ] {
        object.remove(deprecated);
    }
    let trimmed: kalshi_fast::MultivariateEventCollection =
        serde_json::from_value(collection).unwrap();
    assert!(trimmed.associated_event_tickers.is_empty());
    assert_eq!(trimmed.is_single_market_per_event, None);
    // Absent means the rule is unknown, not a standard collection.
    assert_eq!(trimmed.allowed_leg_misses, None);
}

#[test]
#[allow(deprecated)]
fn positions_and_resting_value_follow_current_schema() {
    let positions: kalshi_fast::GetPositionsResponse = serde_json::from_value(serde_json::json!({
        "market_positions": [{
            "ticker": "MKT-1", "exchange_index": 0, "total_traded_dollars": "1.0000",
            "position_fp": "1.00", "market_exposure_dollars": "0.5000",
            "realized_pnl_dollars": "0.0000", "fees_paid_dollars": "0.0100",
            "last_updated_ts": "2026-12-01T00:00:00Z", "netting_enabled": true
        }],
        "event_positions": []
    }))
    .unwrap();
    assert!(positions.market_positions[0].netting_enabled);

    let params = GetPositionsParams {
        sort_by: Some(kalshi_fast::PositionsSortBy::EventTicker),
        ..Default::default()
    };
    assert_eq!(
        serde_json::to_value(&params).unwrap(),
        serde_json::json!({"sort_by": "event_ticker"})
    );

    let resting: kalshi_fast::GetPortfolioRestingOrderTotalValueResponse =
        serde_json::from_value(serde_json::json!({
            "total_resting_order_value": 12,
            "total_resting_order_value_dollars": "0.1281",
            "resting_order_value_breakdown": [{"exchange_index": 0, "balance": "0.1281"}]
        }))
        .unwrap();
    assert_eq!(resting.total_resting_order_value, Some(12));
    assert_eq!(
        resting.total_resting_order_value_dollars.as_deref(),
        Some("0.1281")
    );

    for (raw, expected) in [
        ("bank_transfer", kalshi_fast::PaymentType::BankTransfer),
        ("cash_voucher", kalshi_fast::PaymentType::CashVoucher),
        ("future_rail", kalshi_fast::PaymentType::Unknown),
    ] {
        let parsed: kalshi_fast::PaymentType =
            serde_json::from_value(serde_json::json!(raw)).unwrap();
        assert_eq!(parsed, expected);
    }
}

#[test]
fn new_public_listing_endpoints_decode_production_shapes() {
    // Trimmed from production responses fetched 2026-12-22.
    let schedules: kalshi_fast::GetIncentiveSchedulesResponse =
        serde_json::from_value(serde_json::json!({"schedules": [{
            "all_markets": false, "description": "Expected to continue; not promised",
            "discount_factor_bps": 5000, "ends": "2027-01-01T05:00:00Z",
            "event_ticker": "CONTROLH-2028", "event_title": "2028 U.S. House winner?",
            "incentive_type": "liquidity", "posted_ts": "2026-12-21T17:11:14.843529Z",
            "reward": 1000000, "series_category": "Elections", "series_ticker": "CONTROLH",
            "series_title": "House winner", "source": "series_lip_recurring_events",
            "target_size_fp": "1000.00", "updated_ts": "2026-12-22T09:11:20.749715Z",
            "window_days": 7
        }]}))
        .unwrap();
    assert_eq!(schedules.schedules[0].window_days, 7);
    assert!(!schedules.schedules[0].all_markets);

    let dlp: kalshi_fast::GetDlpProgramsResponse = serde_json::from_value(serde_json::json!({
        "bidding_periods": [{
            "id": "b", "category": "Crypto", "title": "t", "series_tickers": ["KXBTC"],
            "period_start": "2027-01-01T00:00:00Z", "period_end": "2027-02-01T00:00:00Z",
            "target_dlps": 3, "closes_ts": "2026-12-28T00:00:00Z"
        }],
        "incentivized_series": []
    }))
    .unwrap();
    assert_eq!(dlp.bidding_periods[0].target_dlps, 3);
    assert!(dlp.incentivized_series.is_empty());

    let weather: kalshi_fast::GetWeatherPointAvailabilityResponse =
        serde_json::from_value(serde_json::json!({
            "domains": [{"east": -60.005, "name": "conus", "north": 54.995,
                         "south": 20.005, "west": -129.995}],
            "enabled": true, "max_window_days": 2, "max_window_hours": 24,
            "variables": [{"domains": ["conus"], "variable": "precip_total"}]
        }))
        .unwrap();
    assert_eq!(
        weather.variables[0].variable,
        kalshi_fast::WeatherPointVariable::PrecipTotal
    );
    assert_eq!(weather.max_window_days, 2);

    let concerts: kalshi_fast::GetConcertCancellationAvailabilityResponse =
        serde_json::from_value(serde_json::json!({
            "covers": ["postponed", "cancelled", "either"], "enabled": true,
            "max_days_ahead": 180,
            "metros": [{"id": "jambase:1", "latitude": 40.6943, "longitude": -73.9249,
                        "name": "New York", "upcoming_shows": 82}]
        }))
        .unwrap();
    assert_eq!(concerts.covers.len(), 3);
    assert_eq!(concerts.metros[0].upcoming_shows, 82);
}

#[test]
fn on_request_market_and_order_group_multiplier_requests_serialize() {
    let weather = kalshi_fast::CreateWeatherPointMarketRequest {
        latitude: 40.785,
        longitude: -73.965,
        variable: kalshi_fast::WeatherPointVariable::PrecipHours,
        strike_type: kalshi_fast::WeatherPointStrikeType::Greater,
        floor_value: Some(2),
        cap_value: None,
        date: "2026-11-23".into(),
        end_date: Some("2026-11-24".into()),
        start_hour: 23,
        end_hour: 3,
        timezone: "America/New_York".into(),
    };
    assert_eq!(
        serde_json::to_value(&weather).unwrap(),
        serde_json::json!({
            "latitude": 40.785, "longitude": -73.965, "variable": "precip_hours",
            "strike_type": "greater", "floor_value": 2, "date": "2026-11-23",
            "end_date": "2026-11-24", "start_hour": 23, "end_hour": 3,
            "timezone": "America/New_York"
        })
    );
    let created: kalshi_fast::CreateWeatherPointMarketResponse =
        serde_json::from_value(serde_json::json!({
            "event_ticker": "KXRFQRAINHOURS-E", "market_ticker": "KXRFQRAINHOURS-M",
            "created": false, "latitude": 40.785, "longitude": -73.965
        }))
        .unwrap();
    assert!(!created.created);

    let concert = kalshi_fast::CreateConcertCancellationMarketRequest {
        jambase_event_id: "jambase:123".into(),
        scheduled_date: "2027-01-15".into(),
        cover: kalshi_fast::ConcertCover::Either,
    };
    assert_eq!(serde_json::to_value(&concert).unwrap()["cover"], "either");

    let multiplier = kalshi_fast::UpdateOrderGroupMultiplierRequest {
        market_ticker: "MKT-1".into(),
        multiplier: 0,
    };
    assert_eq!(
        serde_json::to_value(&multiplier).unwrap(),
        serde_json::json!({"market_ticker": "MKT-1", "multiplier": 0})
    );
    let listed: kalshi_fast::GetOrderGroupMultipliersResponse =
        serde_json::from_value(serde_json::json!({"order_group_multipliers": [{
            "market_ticker": "MKT-1", "subaccount_number": 0, "multiplier": 250,
            "exchange_index": 0, "last_updated_ts": "2026-12-17T00:00:00Z"
        }]}))
        .unwrap();
    assert_eq!(listed.order_group_multipliers[0].multiplier, 250);

    let stats: kalshi_fast::GetQuoteStatsResponse = serde_json::from_value(serde_json::json!({
        "single": {"accepted_count": 10, "confirmed_count": 9, "penalized_count": 1},
        "batch": {"accepted_count": 0, "confirmed_count": 0, "penalized_count": 0}
    }))
    .unwrap();
    assert_eq!(stats.single.penalized_count, 1);
    assert_eq!(stats.last_burst_started_ts, None);
}
