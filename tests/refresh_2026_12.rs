//! Offline parsing checks for the 2026-12-25 upstream refresh.
//!
//! WebSocket frames marked "published example" are replayed verbatim from the
//! Kalshi AsyncAPI documents fetched on 2026-12-25.
#![allow(deprecated)]

pub(crate) use cargo_husky as _;
use kalshi_fast::margin::ws::message::{MarginLastUpdateReason, MarginWsSubaccountType};
use kalshi_fast::margin::{MarginChannel, MarginDataMessage};
use kalshi_fast::*;
use serde_json::json;

#[test]
fn deprecated_cent_fields_are_optional_and_dollar_fields_are_read() {
    // A future payload that has dropped the deprecated integer fields.
    let balance: GetBalanceResponse = serde_json::from_value(json!({
        "balance": 100000, "balance_dollars": "1000.0000",
        "portfolio_value_dollars": "500.123400", "updated_ts": 1
    }))
    .unwrap();
    assert_eq!(balance.portfolio_value, None);
    assert_eq!(
        balance.portfolio_value_dollars.as_deref(),
        Some("500.123400")
    );

    let resting: GetPortfolioRestingOrderTotalValueResponse = serde_json::from_value(json!({
        "total_resting_order_value": 12,
        "total_resting_order_value_dollars": "0.1299",
        "resting_order_value_breakdown": []
    }))
    .unwrap();
    assert_eq!(resting.total_resting_order_value, Some(12));
    assert_eq!(
        resting.total_resting_order_value_dollars.as_deref(),
        Some("0.1299")
    );

    // Scalar combo paying a fraction of a cent: the cent fields read 0.
    let settlement: Settlement = serde_json::from_value(json!({
        "ticker": "T", "exchange_index": 0, "event_ticker": "E", "market_result": "scalar",
        "yes_count_fp": "1.00", "yes_total_cost_dollars": "0.0050",
        "no_count_fp": "0.00", "no_total_cost_dollars": "0.0000",
        "revenue": 0, "revenue_dollars": "0.0081",
        "settled_time": "2026-12-04T00:00:00Z", "fee_cost": "0.0000",
        "value": 0, "value_dollars": "0.0081"
    }))
    .unwrap();
    assert_eq!(settlement.revenue, Some(0));
    assert_eq!(settlement.revenue_dollars.as_deref(), Some("0.0081"));
    assert_eq!(settlement.value_dollars.as_deref(), Some("0.0081"));

    // No recorded settlement value: both value fields are omitted.
    let unset: Settlement = serde_json::from_value(json!({
        "ticker": "T", "exchange_index": 0, "event_ticker": "E", "market_result": "",
        "yes_count_fp": "0.00", "yes_total_cost_dollars": "0.0000",
        "no_count_fp": "0.00", "no_total_cost_dollars": "0.0000",
        "revenue_dollars": "0.0000",
        "settled_time": "2026-12-04T00:00:00Z", "fee_cost": "0.0000"
    }))
    .unwrap();
    assert_eq!(unset.market_result, SettlementResult::Unspecified);
    assert_eq!(unset.revenue, None);
    assert_eq!(unset.value, None);
    assert_eq!(unset.value_dollars, None);
}

#[test]
fn market_drops_removed_fields_and_reads_allowed_leg_misses() {
    let market: Market = serde_json::from_value(json!({
        "ticker": "KXMVE-1", "event_ticker": "KXMVE", "mve_collection_ticker": "C",
        "allowed_leg_misses": 1, "latest_expiration_time": "2026-12-31T00:00:00Z",
        "expiration_time": "2026-12-31T00:00:00Z", "functional_strike": "x"
    }))
    .unwrap();
    assert_eq!(market.allowed_leg_misses, Some(1));
    // Removed upstream on 2026-11-19 / 2026-12-17: no longer typed fields.
    assert!(market.extra.contains_key("expiration_time"));
    assert!(market.extra.contains_key("functional_strike"));

    let single: Market =
        serde_json::from_value(json!({"ticker": "T", "event_ticker": "E"})).unwrap();
    assert_eq!(single.allowed_leg_misses, None);
}

#[test]
fn positions_carry_netting_flag_and_sort_by_serializes() {
    let position: MarketPosition = serde_json::from_value(json!({
        "ticker": "T", "exchange_index": 0, "total_traded_dollars": "1.0000",
        "position_fp": "1.00", "market_exposure_dollars": "0.5000",
        "realized_pnl_dollars": "0.0000", "fees_paid_dollars": "0.0000",
        "last_updated_ts": "2026-11-05T00:00:00Z", "netting_enabled": true
    }))
    .unwrap();
    assert_eq!(position.netting_enabled, Some(true));

    let params = GetPositionsParams {
        sort_by: Some(PositionsSortBy::EventTicker),
        ..Default::default()
    };
    assert_eq!(
        serde_json::to_value(params).unwrap(),
        json!({"sort_by": "event_ticker"})
    );
}

#[test]
fn payment_types_accept_new_and_future_values() {
    for (wire, expected) in [
        ("bank_transfer", PaymentType::BankTransfer),
        ("cash_voucher", PaymentType::CashVoucher),
        ("points", PaymentType::Points),
        ("something_new", PaymentType::Unknown),
    ] {
        let deposit: Deposit = serde_json::from_value(json!({
            "id": "d", "status": "applied", "type": wire,
            "amount_cents": 1, "fee_cents": 0, "created_ts": 1
        }))
        .unwrap();
        assert_eq!(deposit.payment_type, expected);
    }
}

#[test]
fn collection_and_event_tolerate_removal_of_deprecated_fields() {
    let collection: MultivariateEventCollection = serde_json::from_value(json!({
        "collection_ticker": "C", "series_ticker": "S", "title": "t", "description": "d",
        "open_date": "2026-01-01T00:00:00Z", "close_date": "2027-01-01T00:00:00Z",
        "associated_events": [], "size_min": 2, "size_max": 5,
        "functional_description": "f", "price_level_structure": "linear_cent",
        "price_ranges": [], "allowed_leg_misses": 0
    }))
    .unwrap();
    assert_eq!(collection.allowed_leg_misses, Some(0));
    assert_eq!(collection.is_ordered, None);
    assert_eq!(collection.associated_event_tickers, None);

    let event: GetEventResponse =
        serde_json::from_value(json!({"event": {"event_ticker": "E", "series_ticker": "S"}}))
            .unwrap();
    assert!(event.markets.is_none());
}

#[test]
fn new_predictions_endpoints_decode() {
    let multipliers: GetOrderGroupMultipliersResponse = serde_json::from_value(json!({
        "order_group_multipliers": [{
            "market_ticker": "T", "subaccount_number": 0, "multiplier": 0,
            "exchange_index": 0, "last_updated_ts": "2026-12-17T00:00:00Z"
        }]
    }))
    .unwrap();
    assert_eq!(multipliers.order_group_multipliers[0].multiplier, 0);

    let stats: GetQuoteStatsResponse = serde_json::from_value(json!({
        "single": {"accepted_count": 3, "confirmed_count": 2, "penalized_count": 1},
        "batch": {"accepted_count": 0, "confirmed_count": 0, "penalized_count": 0}
    }))
    .unwrap();
    assert_eq!(stats.single.penalized_count, 1);
    assert!(stats.last_burst_started_ts.is_none());

    let schedules: GetIncentiveSchedulesResponse = serde_json::from_value(json!({
        "schedules": [{
            "series_ticker": "S", "series_title": "t", "series_category": "c",
            "event_ticker": "", "event_title": "", "incentive_type": "liquidity",
            "source": "job", "reward": 100, "window_days": 0, "ends": null,
            "description": "d", "all_markets": true,
            "posted_ts": "2026-11-19T00:00:00Z", "updated_ts": "2026-11-19T00:00:00Z"
        }]
    }))
    .unwrap();
    assert!(schedules.schedules[0].all_markets && schedules.schedules[0].ends.is_none());

    let dlp: GetDlpProgramsResponse = serde_json::from_value(json!({
        "bidding_periods": [{
            "id": "1", "category": "c", "title": "t", "series_tickers": ["S"],
            "period_start": "2027-01-01T00:00:00Z", "period_end": "2027-02-01T00:00:00Z",
            "target_dlps": 3, "closes_ts": "2026-12-30T00:00:00Z"
        }],
        "incentivized_series": [{
            "id": "2", "category": "c", "title": "t", "series_tickers": ["S"],
            "period_start": "2026-12-01T00:00:00Z", "period_end": "2027-01-01T00:00:00Z",
            "selected_dlps": 2
        }]
    }))
    .unwrap();
    assert_eq!(dlp.bidding_periods[0].target_dlps, 3);
    assert_eq!(dlp.incentivized_series[0].selected_dlps, 2);

    let key: ApiKey = serde_json::from_value(
        json!({"api_key_id": "k", "name": "n", "scopes": ["read"], "key_type": "ed25519"}),
    )
    .unwrap();
    assert_eq!(key.key_type, Some(ApiKeyType::Ed25519));

    let quote = CreateQuoteRequest {
        rfq_id: "r".into(),
        yes_bid: "0.5000".into(),
        no_bid: "0.4000".into(),
        rest_remainder: false,
        post_only: None,
        subaccount: None,
        allowed_leg_misses: Some(1),
    };
    assert_eq!(
        serde_json::to_value(quote).unwrap()["allowed_leg_misses"],
        1
    );
}

#[test]
fn on_request_market_types_round_trip() {
    let request = CreateWeatherPointMarketRequest {
        latitude: 40.785,
        longitude: -73.965,
        variable: WeatherPointVariable::PrecipHours,
        strike_type: WeatherPointStrikeType::Greater,
        floor_value: Some(0),
        cap_value: None,
        date: "2026-11-23".into(),
        end_date: Some("2026-11-24".into()),
        start_hour: 23,
        end_hour: 3,
        timezone: "America/New_York".into(),
    };
    let value = serde_json::to_value(&request).unwrap();
    assert_eq!(value["variable"], "precip_hours");
    assert_eq!(value["floor_value"], 0);
    assert!(value.get("cap_value").is_none());

    let availability: GetWeatherPointAvailabilityResponse = serde_json::from_value(json!({
        "enabled": true,
        "domains": [{"name": "conus", "north": 54.9, "south": 20.0, "west": -130.0, "east": -60.0}],
        "variables": [{"variable": "max_temp", "domains": ["conus"]},
                      {"variable": "future_variable", "domains": []}],
        "max_window_days": 2, "max_window_hours": 24
    }))
    .unwrap();
    assert_eq!(
        availability.variables[1].variable,
        WeatherPointVariable::Unknown
    );

    let concerts: GetConcertsResponse = serde_json::from_value(json!({
        "concerts": [{
            "jambase_event_id": "jambase:1", "name": "Show", "lineup": ["Act"],
            "venue_name": "Venue", "timezone": "America/Chicago",
            "scheduled_date": "2027-01-10",
            "markets": [{"cover": "either", "event_ticker": "KXRFQCONCERT-1",
                         "market_ticker": "KXRFQCONCERT-1-E"}]
        }],
        "page": 1, "total_pages": 1
    }))
    .unwrap();
    assert_eq!(concerts.concerts[0].markets[0].cover, ConcertCover::Either);
    assert!(concerts.concerts[0].start_time.is_none());
}

#[test]
fn margin_rest_additions_decode_and_serialize() {
    let balance: GetMarginBalanceResponse = serde_json::from_value(json!({
        "subaccount_balances": []
    }))
    .unwrap();
    // Omitted for API keys restricted to one subaccount (2026-11-12).
    assert!(balance.settled_funds.is_none());

    for (wire, expected) in [
        ("managed_isolated", MarginSubaccountType::ManagedIsolated),
        ("swaps", MarginSubaccountType::Swaps),
        ("later", MarginSubaccountType::Unknown),
    ] {
        let parsed: MarginSubaccountType = serde_json::from_value(json!(wire)).unwrap();
        assert_eq!(parsed, expected);
    }
    assert!(matches!(
        serde_json::from_value::<MarginMarketStatus>(json!("finalized")).unwrap(),
        MarginMarketStatus::Finalized
    ));

    let schedule: MarginMarketSchedule = serde_json::from_value(json!({
        "is_open": false, "next_close_ts": null, "next_open_ts": 10,
        "is_pre_open": true, "next_pre_open_ts": null,
        "pre_open": {"start_ts": 1, "end_ts": 2, "reference_width_bps": 500,
                     "top_of_book_width_bps": 100}
    }))
    .unwrap();
    assert_eq!(schedule.is_pre_open, Some(true));
    assert_eq!(schedule.pre_open.unwrap().reference_width_bps, 500);
    // A server that predates pre-open sessions still decodes.
    let legacy: MarginMarketSchedule =
        serde_json::from_value(json!({"is_open": true, "next_close_ts": 5, "next_open_ts": null}))
            .unwrap();
    assert!(legacy.is_pre_open.is_none() && legacy.pre_open.is_none());

    let scope = MarginOrderScope {
        subaccount: Some(0),
        instrument_type: Some(InstrumentType::Swap),
    };
    assert_eq!(
        serde_json::to_value(scope).unwrap(),
        json!({"subaccount": 0, "instrument_type": "swap"})
    );
    assert_eq!(
        serde_json::to_value(MarginOrderScope::from(None)).unwrap(),
        json!({})
    );

    let params = GetMarginMarketsParams {
        status: Some(MarginMarketStatus::Active),
        tickers: Some(vec!["KXBTCPERP".into(), "KXETHPERP".into()]),
    };
    assert_eq!(
        serde_json::to_value(params).unwrap(),
        json!({"status": "active", "tickers": "KXBTCPERP,KXETHPERP"})
    );

    let set = SetCrossExitTriggerRequest {
        stop_loss_price: Some("90.00".into()),
        stop_loss_slippage_bps: Some(25),
        ..Default::default()
    };
    assert_eq!(
        serde_json::to_value(set).unwrap(),
        json!({"stop_loss_price": "90.00", "stop_loss_slippage_bps": 25})
    );

    let history: GetMarginCorporateActionPaymentHistoryResponse = serde_json::from_value(json!({
        "payment_history": [{
            "corporate_action_id": "1", "type": "cash_dividend", "market_ticker": "KXNVDAPERP",
            "payment_time": "2026-11-26T00:00:00Z", "payment_amount": "-1.250000",
            "quantity": "-5.00", "subaccount_number": null,
            "subaccount_type": "managed_isolated", "withholding_amount": "0.000000"
        }]
    }))
    .unwrap();
    assert_eq!(history.payment_history[0].payment_amount, "-1.250000");
    assert_eq!(history.payment_history[0].subaccount_number, None);
}

fn owned(frame: &str) -> WsDataMessageV2 {
    // Owned and borrowed decoders must agree on every new message type.
    let borrowed = WsMessageRef::from_bytes(frame.as_bytes())
        .unwrap()
        .into_owned()
        .unwrap();
    assert!(matches!(borrowed, WsMessageV2::Data(_)), "{borrowed:?}");
    match WsMessageV2::from_bytes(frame.as_bytes()).unwrap() {
        WsMessageV2::Data(data) => data,
        other => panic!("expected data message, got {other:?}"),
    }
}

#[test]
fn new_predictions_ws_messages_decode() {
    // Published example.
    match owned(
        r#"{"type":"event_finalized","sending_ts_ms":1669149841234,"sid":5,"seq":11,"msg":{"event_ticker":"KXBTCD-26MAY2018","finalized_ts":1669149841}}"#,
    ) {
        WsDataMessageV2::EventFinalized { msg, seq, .. } => {
            assert_eq!(msg.event_ticker, "KXBTCD-26MAY2018");
            assert_eq!(msg.finalized_ts, 1669149841);
            assert_eq!(seq, Some(11));
        }
        other => panic!("{other:?}"),
    }

    // Published example.
    match owned(
        r#"{"type":"milestone_updated","sending_ts_ms":1796140552692,"sid":5,"seq":11,"msg":{"milestone_id":"39e357c5-c153-5faf-89a2-59d1bb1edd72","last_updated_ts_us":1796140552100001,"milestone":{"id":"39e357c5-c153-5faf-89a2-59d1bb1edd72","category":"Sports","type":"football_game","start_date":"2026-12-05T18:00:00Z","related_event_tickers":["KXNCAAFGAME-26DEC05TTUTAH"],"primary_event_tickers":["KXNCAAFGAME-26DEC05TTUTAH"],"title":"Texas Tech at Utah","notification_message":"Game starts soon","details":{"home_team_id":"721c6368-9a6a-47f1-8fdb-302f25594b6e","away_team_id":"8c2bb3a9-6c76-47f6-8ccb-eef514f2d166"},"source_ids":{},"last_updated_ts":"2026-12-01T15:55:52.100001Z"}}}"#,
    ) {
        WsDataMessageV2::MilestoneUpdated { msg, .. } => {
            assert_eq!(msg.last_updated_ts_us, 1796140552100001);
            assert_eq!(msg.milestone.id.as_deref(), Some(msg.milestone_id.as_str()));
            assert_eq!(msg.milestone.title.as_deref(), Some("Texas Tech at Utah"));
        }
        other => panic!("{other:?}"),
    }

    // Published example.
    match owned(
        r#"{"type":"cover_market_lifecycle","sending_ts_ms":1669149841234,"sid":16,"seq":4,"msg":{"market_ticker":"KXRFQRAINHOURS-35242N101831W-26DEC0106Z-12H-G0","determination_ts":1796155200,"result":"no","settlement_value":"0.0000","event_type":"determined"}}"#,
    ) {
        WsDataMessageV2::CoverMarketLifecycle { msg, .. } => {
            assert!(msg.market_ticker.starts_with("KXRFQ"));
            assert_eq!(msg.event_type, WsMarketLifecycleEventType::Determined);
            assert_eq!(msg.settlement_value.as_deref(), Some("0.0000"));
        }
        other => panic!("{other:?}"),
    }

    // Schema-shaped frames (the AsyncAPI publishes no eBattle examples).
    match owned(
        r#"{"type":"ebattle_scores","sid":9,"seq":1,"msg":{"event_id":"e","match_id":"m","received_at":1796140552,"data":"{\"game\":\"esoccer\",\"home_score\":1}"}}"#,
    ) {
        WsDataMessageV2::EbattleScores { msg, .. } => {
            assert_eq!(msg.match_id, "m");
            let data: serde_json::Value = serde_json::from_str(&msg.data).unwrap();
            assert_eq!(data["home_score"], 1);
        }
        other => panic!("{other:?}"),
    }
    match owned(
        r#"{"type":"ebattle_scores_matchlist","id":3,"sid":9,"seq":2,"msg":{"match_ids":["a","b"]}}"#,
    ) {
        WsDataMessageV2::EbattleScoresMatchlist { msg, .. } => {
            assert_eq!(msg.match_ids, ["a", "b"])
        }
        other => panic!("{other:?}"),
    }

    assert_eq!(
        WsChannelV2::CoverMarketLifecycle.as_str(),
        "cover_market_lifecycle"
    );
    assert_eq!(
        serde_json::to_value(WsChannelV2::EbattleScores).unwrap(),
        "ebattle_scores"
    );
    assert_eq!(
        serde_json::to_value(WsUpdateAction::SubscribeMatches).unwrap(),
        "subscribe_matches"
    );
}

fn margin(frame: &str) -> MarginDataMessage {
    MarginDataMessage::from_bytes(frame.as_bytes()).unwrap()
}

#[test]
fn new_margin_ws_messages_decode() {
    // Published examples.
    let MarginDataMessage::IndicativeOpeningPrice(e) = margin(
        r#"{"type":"indicative_opening_price","sending_ts_ms":1792000860150,"sid":14,"seq":2,"msg":{"market_ticker":"KXNVDAPERP","indicative_opening_price":"101.0000","count":"10.00","ts_ms":1792000860123}}"#,
    ) else {
        panic!("expected indicative_opening_price")
    };
    assert_eq!(e.msg.indicative_opening_price.as_deref(), Some("101.0000"));
    let MarginDataMessage::IndicativeOpeningPrice(e) = margin(
        r#"{"type":"indicative_opening_price","sending_ts_ms":1792000880150,"sid":15,"seq":2,"msg":{"market_ticker":"KXNVDAPERP","count":"0.00","ts_ms":1792000880123}}"#,
    ) else {
        panic!("expected indicative_opening_price")
    };
    assert!(e.msg.indicative_opening_price.is_none());
    assert_eq!(e.msg.count, "0.00");

    let MarginDataMessage::Auction(e) = margin(
        r#"{"type":"auction","sending_ts_ms":1792000900150,"sid":14,"seq":3,"msg":{"market_ticker":"KXNVDAPERP","price":"101.0000","count":"10.00","ts_ms":1792000900123}}"#,
    ) else {
        panic!("expected auction")
    };
    assert_eq!((e.msg.price.as_str(), e.seq), ("101.0000", Some(3)));

    let MarginDataMessage::ExchangeStatus(e) = margin(
        r#"{"type":"exchange_status","sending_ts_ms":1733047200123,"sid":3,"seq":1,"msg":{"trading_active":false,"ts_ms":1733047200000}}"#,
    ) else {
        panic!("expected exchange_status")
    };
    assert_eq!(e.msg.trading_active, Some(false));
    assert_eq!(e.msg.exchange_active, None);

    let MarginDataMessage::MarketLifecycleV2(e) = margin(
        r#"{"type":"market_lifecycle_v2","sending_ts_ms":1792000840150,"sid":13,"seq":5,"msg":{"market_ticker":"KXNVDAPERP","event_type":"deactivated","is_deactivated":true,"is_pre_open":true,"pre_open":{"start_ts_ms":1792000840000,"end_ts_ms":1792000900000}}}"#,
    ) else {
        panic!("expected market_lifecycle_v2")
    };
    assert_eq!(e.msg.is_pre_open, Some(true));
    assert_eq!(e.msg.pre_open.unwrap().end_ts_ms, 1792000900000);
    // Frames that predate the pre-open fields still decode.
    let MarginDataMessage::MarketLifecycleV2(e) = margin(
        r#"{"type":"market_lifecycle_v2","sid":13,"seq":6,"msg":{"market_ticker":"KXBTCPERP","event_type":"activated","is_deactivated":false}}"#,
    ) else {
        panic!("expected market_lifecycle_v2")
    };
    assert!(e.msg.is_pre_open.is_none());

    // Overnight equities band cancel (2026-11-19) on a managed isolated subaccount.
    let MarginDataMessage::OrderbookDelta(e) = margin(
        r#"{"type":"orderbook_delta","sid":2,"seq":7,"msg":{"market_ticker":"KXNVDAPERP","price":"100.00","delta":"-1.00","side":"bid","last_update_reason":"SettlementBoundsCancel","client_order_id":"c","subaccount":64,"subaccount_type":"managed_isolated","ts_ms":1}}"#,
    ) else {
        panic!("expected orderbook_delta")
    };
    assert_eq!(
        e.msg.last_update_reason,
        Some(MarginLastUpdateReason::SettlementBoundsCancel)
    );
    assert_eq!(
        e.msg.subaccount_type,
        Some(MarginWsSubaccountType::ManagedIsolated)
    );

    assert_eq!(
        serde_json::to_value(MarginChannel::Auction).unwrap(),
        "auction"
    );
    assert_eq!(
        serde_json::to_value(MarginChannel::ExchangeStatus).unwrap(),
        "exchange_status"
    );
}
