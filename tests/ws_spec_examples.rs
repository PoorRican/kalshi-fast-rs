//! Offline replay of examples published in the 2026-12-29 AsyncAPI snapshots
//! for message types and fields added since the 2026-11-02 refresh.
//!
//! Every event-contract frame is decoded through all three paths (tagged
//! owned, tagged borrowed, and the two-step envelope) so they cannot drift.
#![allow(deprecated)]

use kalshi_fast::margin::ws::message::{
    MarginDataMessage, MarginLastUpdateReason, MarginMarketLifecycleEventType,
    MarginWsSubaccountType,
};
use kalshi_fast::{
    WsDataMessageRef, WsDataMessageV2, WsEnvelope, WsEnvelopeRef, WsMarketLifecycleEventType,
    WsMessageRef, WsMessageV2,
};

fn owned(frame: &str) -> WsDataMessageV2 {
    let direct = match WsMessageV2::from_bytes(frame.as_bytes()).expect("owned parse") {
        WsMessageV2::Data(data) => data,
        other => panic!("expected data message, got {other:?}"),
    };
    let via_envelope = serde_json::from_str::<WsEnvelope>(frame)
        .expect("envelope")
        .into_message()
        .expect("envelope message");
    assert!(
        matches!(&via_envelope, WsMessageV2::Data(data)
            if std::mem::discriminant(data) == std::mem::discriminant(&direct)),
        "owned envelope path diverged: {via_envelope:?}"
    );
    let borrowed = WsMessageRef::from_bytes(frame.as_bytes()).expect("borrowed parse");
    let via_ref_envelope = serde_json::from_str::<WsEnvelopeRef<'_>>(frame)
        .expect("borrowed envelope")
        .into_message()
        .expect("borrowed envelope message");
    for message in [borrowed, via_ref_envelope] {
        match message {
            WsMessageRef::Data(data) => assert_eq!(
                std::mem::discriminant(&data.into_owned()),
                std::mem::discriminant(&direct)
            ),
            other => panic!("expected borrowed data message, got {other:?}"),
        }
    }
    direct
}

#[test]
fn event_finalized_published_example() {
    let frame = r#"{"type":"event_finalized","sending_ts_ms":1669149841234,"sid":5,"seq":11,"msg":{"event_ticker":"KXBTCD-26MAY2018","finalized_ts":1669149841}}"#;
    match owned(frame) {
        WsDataMessageV2::EventFinalized {
            sid,
            seq,
            sending_ts_ms,
            msg,
        } => {
            assert_eq!((sid, seq), (Some(5), Some(11)));
            assert_eq!(sending_ts_ms, Some(1669149841234));
            assert_eq!(msg.event_ticker, "KXBTCD-26MAY2018");
            assert_eq!(msg.finalized_ts, 1669149841);
        }
        other => panic!("expected event_finalized, got {other:?}"),
    }
    match WsMessageRef::from_bytes(frame.as_bytes()).unwrap() {
        WsMessageRef::Data(WsDataMessageRef::EventFinalized { msg, .. }) => {
            assert!(matches!(msg.event_ticker, std::borrow::Cow::Borrowed(_)));
        }
        other => panic!("expected borrowed event_finalized, got {other:?}"),
    }
    // Both fields are required by the schema.
    for missing in [
        r#"{"type":"event_finalized","sid":5,"seq":11,"msg":{"event_ticker":"E"}}"#,
        r#"{"type":"event_finalized","sid":5,"seq":11,"msg":{"finalized_ts":1}}"#,
    ] {
        assert!(WsMessageV2::from_bytes(missing.as_bytes()).is_err());
        assert!(WsMessageRef::from_bytes(missing.as_bytes()).is_err());
    }
}

#[test]
fn milestone_updated_published_example() {
    let frame = r#"{"type":"milestone_updated","sending_ts_ms":1796140552692,"sid":5,"seq":11,"msg":{"milestone_id":"39e357c5-c153-5faf-89a2-59d1bb1edd72","last_updated_ts_us":1796140552100001,"milestone":{"id":"39e357c5-c153-5faf-89a2-59d1bb1edd72","category":"Sports","type":"football_game","start_date":"2026-12-05T18:00:00Z","related_event_tickers":["KXNCAAFGAME-26DEC05TTUTAH"],"primary_event_tickers":["KXNCAAFGAME-26DEC05TTUTAH"],"title":"Texas Tech at Utah","notification_message":"Game starts soon","details":{"home_team_id":"721c6368-9a6a-47f1-8fdb-302f25594b6e","away_team_id":"8c2bb3a9-6c76-47f6-8ccb-eef514f2d166"},"source_ids":{},"last_updated_ts":"2026-12-01T15:55:52.100001Z"}}}"#;
    match owned(frame) {
        WsDataMessageV2::MilestoneUpdated { msg, .. } => {
            assert_eq!(msg.milestone_id, "39e357c5-c153-5faf-89a2-59d1bb1edd72");
            assert_eq!(msg.last_updated_ts_us, 1796140552100001);
            assert_eq!(msg.milestone.id.as_deref(), Some(msg.milestone_id.as_str()));
            assert_eq!(
                msg.milestone.milestone_type.as_deref(),
                Some("football_game")
            );
            assert_eq!(msg.milestone.title.as_deref(), Some("Texas Tech at Utah"));
            assert_eq!(
                msg.milestone.primary_event_tickers,
                ["KXNCAAFGAME-26DEC05TTUTAH"]
            );
            assert!(
                msg.milestone
                    .details
                    .as_ref()
                    .is_some_and(|details| details.contains_key("home_team_id"))
            );
        }
        other => panic!("expected milestone_updated, got {other:?}"),
    }
    let missing = r#"{"type":"milestone_updated","sid":5,"seq":11,"msg":{"milestone_id":"m","last_updated_ts_us":1}}"#;
    assert!(WsMessageV2::from_bytes(missing.as_bytes()).is_err());
    assert!(WsMessageRef::from_bytes(missing.as_bytes()).is_err());
}

#[test]
fn cover_market_lifecycle_published_example() {
    let frame = r#"{"type":"cover_market_lifecycle","sending_ts_ms":1669149841234,"sid":16,"seq":4,"msg":{"market_ticker":"KXRFQRAINHOURS-35242N101831W-26DEC0106Z-12H-G0","determination_ts":1796155200,"result":"no","settlement_value":"0.0000","event_type":"determined"}}"#;
    match owned(frame) {
        WsDataMessageV2::CoverMarketLifecycle { sid, msg, .. } => {
            assert_eq!(sid, Some(16));
            assert_eq!(msg.event_type, WsMarketLifecycleEventType::Determined);
            assert_eq!(msg.determination_ts, Some(1796155200));
            assert_eq!(msg.result.as_deref(), Some("no"));
            assert_eq!(msg.settlement_value.as_deref(), Some("0.0000"));
            // Cover `created` frames carry no additional_metadata either.
            assert!(msg.additional_metadata.is_none());
        }
        other => panic!("expected cover_market_lifecycle, got {other:?}"),
    }
}

/// `metadata_updated` is published as its own message but shares the
/// `market_lifecycle_v2` wire type, so it stays on the lifecycle struct.
#[test]
fn market_metadata_updated_published_examples() {
    let strikes = r#"{"type":"market_lifecycle_v2","sending_ts_ms":1669149841234,"sid":13,"seq":5,"msg":{"event_type":"metadata_updated","market_ticker":"KXBTC-25APR30-T0915-B95000","strike_type":"between","floor_strike":95000,"cap_strike":95250}}"#;
    match owned(strikes) {
        WsDataMessageV2::MarketLifecycleV2 { msg, .. } => {
            assert_eq!(msg.event_type, WsMarketLifecycleEventType::MetadataUpdated);
            assert_eq!(msg.strike_type.as_deref(), Some("between"));
            assert_eq!(msg.floor_strike, Some(95000.0));
            assert_eq!(msg.cap_strike, Some(95250.0));
        }
        other => panic!("expected market_lifecycle_v2, got {other:?}"),
    }
    let subtitle = r#"{"type":"market_lifecycle_v2","sending_ts_ms":1669149841234,"sid":13,"seq":6,"msg":{"event_type":"metadata_updated","market_ticker":"KXBTC15M-26APR160100-00","yes_sub_title":"above $95,000"}}"#;
    match owned(subtitle) {
        WsDataMessageV2::MarketLifecycleV2 { msg, .. } => {
            assert_eq!(msg.yes_sub_title.as_deref(), Some("above $95,000"));
        }
        other => panic!("expected market_lifecycle_v2, got {other:?}"),
    }
}

#[test]
fn rfq_created_allowed_leg_misses_published_examples() {
    let combo = r#"{"type":"rfq_created","sending_ts_ms":1669149841234,"sid":15,"seq":11,"msg":{"id":"rfq_456","creator_id":"43fc","market_ticker":"KXMVE-24DEC-COMBO","event_ticker":"KXMVE-24DEC-EVENT","target_cost_dollars":"100.0000","created_ts":"2024-12-01T10:00:00Z","mve_collection_ticker":"KXMVE-24DEC","allowed_leg_misses":0,"mve_selected_legs":[{"event_ticker":"KXEVENTA-24DEC","market_ticker":"KXEVENTA-24DEC-YES","side":"yes","yes_settlement_value_dollars":"1.0000"},{"event_ticker":"KXEVENTB-24DEC","market_ticker":"KXEVENTB-24DEC-YES","side":"no"}]}}"#;
    match owned(combo) {
        WsDataMessageV2::Communications {
            msg: kalshi_fast::WsCommunications::RfqCreated(msg),
            ..
        } => {
            assert_eq!(msg.allowed_leg_misses, Some(0));
            assert_eq!(msg.mve_selected_legs.unwrap().len(), 2);
        }
        other => panic!("expected rfq_created, got {other:?}"),
    }
    // A single-market RFQ omits the field; absence is not a standard combo.
    let single = r#"{"type":"rfq_created","sending_ts_ms":1669149841234,"sid":15,"seq":11,"msg":{"id":"rfq_123","creator_id":"43fc","market_ticker":"FED-23DEC-T3.00","event_ticker":"FED-23DEC","contracts_fp":"100.00","created_ts":"2024-12-01T10:00:00Z"}}"#;
    match owned(single) {
        WsDataMessageV2::Communications {
            msg: kalshi_fast::WsCommunications::RfqCreated(msg),
            ..
        } => assert_eq!(msg.allowed_leg_misses, None),
        other => panic!("expected rfq_created, got {other:?}"),
    }
}

#[test]
fn rfq_batch_created_allowed_leg_misses_published_example() {
    let frame = r#"{"type":"rfq_batch_created","sending_ts_ms":1669149841234,"sid":15,"seq":16,"msg":{"id":"rfq_batch_123","creator_id":"43fc","created_ts":"2024-12-01T10:00:00Z","allowed_leg_misses":0,"legs":[{"event_ticker":"KXEVENTA-24DEC","market_ticker":"KXEVENTA-24DEC-YES","side":"yes"},{"event_ticker":"KXEVENTB-24DEC","market_ticker":"KXEVENTB-24DEC-YES","side":"yes"}],"rfqs":[{"id":"rfq_456","market_ticker":"KXMVE-24DEC-COMBO-AB","event_ticker":"KXMVE-24DEC-EVENT-AB","target_cost_dollars":"5.0000","mve_collection_ticker":"KXMVE-24DEC","leg_indices":[0,1]}]}}"#;
    match owned(frame) {
        WsDataMessageV2::Communications {
            msg: kalshi_fast::WsCommunications::RfqBatchCreated(msg),
            ..
        } => {
            assert_eq!(msg.allowed_leg_misses, Some(0));
            assert_eq!(msg.legs.len(), 2);
            assert_eq!(msg.rfqs.len(), 1);
        }
        other => panic!("expected rfq_batch_created, got {other:?}"),
    }
}

/// The AsyncAPI publishes schemas but no examples for eBattle; these frames
/// are built from the schema's required sets.
#[test]
fn ebattle_frames_follow_published_schema() {
    let scores = r#"{"type":"ebattle_scores","sid":9,"seq":3,"sending_ts_ms":7,"msg":{"event_id":"ev-1","match_id":"39e357c5","received_at":1796140552692,"data":"{\"game\":\"esoccer\",\"status\":\"live\",\"home_score\":1,\"live_data_delayed\":false}"}}"#;
    match owned(scores) {
        WsDataMessageV2::EbattleScores { sid, seq, msg, .. } => {
            assert_eq!((sid, seq), (Some(9), Some(3)));
            assert_eq!(msg.match_id, "39e357c5");
            assert_eq!(msg.received_at, 1796140552692);
            let state: serde_json::Value = serde_json::from_str(&msg.data).unwrap();
            assert_eq!(state["home_score"], 1);
            assert_eq!(state["live_data_delayed"], false);
        }
        other => panic!("expected ebattle_scores, got {other:?}"),
    }
    let list = r#"{"type":"ebattle_scores_matchlist","id":4,"sid":9,"seq":4,"msg":{"match_ids":["a","b"]}}"#;
    match owned(list) {
        WsDataMessageV2::EbattleScoresMatchlist { msg, .. } => {
            assert_eq!(msg.match_ids, ["a", "b"]);
        }
        other => panic!("expected ebattle_scores_matchlist, got {other:?}"),
    }
    // The update acknowledgement is an ordinary `ok` carrying the match filter.
    let ack = br#"{"type":"ok","id":2,"sid":9,"seq":5,"msg":{"match_ids":["all"]}}"#;
    match WsMessageV2::from_bytes(ack).unwrap() {
        WsMessageV2::Ok { id, msg, .. } => {
            assert_eq!(id, Some(2));
            assert_eq!(msg.unwrap().match_ids.unwrap(), ["all"]);
        }
        other => panic!("expected ok, got {other:?}"),
    }
    match WsMessageRef::from_bytes(ack).unwrap() {
        WsMessageRef::Ok { msg, .. } => {
            let ids = msg.unwrap().match_ids.unwrap();
            assert!(matches!(ids[0], std::borrow::Cow::Borrowed("all")));
        }
        other => panic!("expected borrowed ok, got {other:?}"),
    }
}

/// Nov 19: a market with no recorded change snapshots with an empty
/// `market_id` and `clock` 0. Dec 31: spread books keep zero and negative
/// price levels.
#[test]
fn orderbook_snapshot_tolerates_unrecorded_market_and_spread_levels() {
    let frame = r#"{"type":"orderbook_snapshot","sid":2,"seq":1,"msg":{"market_ticker":"KXNEW-1","market_id":"","clock":0}}"#;
    match owned(frame) {
        WsDataMessageV2::OrderbookSnapshot { msg, .. } => {
            assert_eq!(msg.market_ticker, "KXNEW-1");
            assert_eq!(msg.market_id, "");
            // A real zero clock is preserved and distinct from an absent one.
            assert_eq!(msg.clock, Some(0));
            assert!(msg.yes_dollars_fp.is_empty() && msg.no_dollars_fp.is_empty());
        }
        other => panic!("expected orderbook_snapshot, got {other:?}"),
    }
    let spread = r#"{"type":"orderbook_snapshot","sid":2,"seq":2,"msg":{"market_ticker":"KXSPREAD-1","market_id":"9b0f6b43-5b68-4f9f-9f02-9a2d1b8ac1a1","clock":12,"yes_dollars_fp":[["0.0000","5.00"],["-0.0500","2.00"]]}}"#;
    match owned(spread) {
        WsDataMessageV2::OrderbookSnapshot { msg, .. } => {
            assert_eq!(msg.yes_dollars_fp[0], ("0.0000".into(), "5.00".into()));
            assert_eq!(msg.yes_dollars_fp[1], ("-0.0500".into(), "2.00".into()));
        }
        other => panic!("expected orderbook_snapshot, got {other:?}"),
    }
}

#[test]
fn user_order_decodes_every_published_last_update_reason() {
    for reason in [
        "Decrease",
        "Amend",
        "MarginCancel",
        "SelfTradeCancel",
        "ExpiryCancel",
        "CloseCancel",
        "HaltCancel",
        "Trade",
        "PostOnlyCrossCancel",
        "ReduceOnlyCancel",
        "SettlementBoundsCancel",
    ] {
        let frame = format!(
            r#"{{"type":"user_order","sid":1,"seq":1,"msg":{{"order_id":"o","user_id":"u","ticker":"T","exchange_index":0,"status":"canceled","outcome_side":"yes","book_side":"bid","yes_price_dollars":"0.5000","fill_count_fp":"0.00","remaining_count_fp":"0.00","initial_count_fp":"1.00","taker_fill_cost_dollars":"0.0000","maker_fill_cost_dollars":"0.0000","taker_fees_dollars":"0.0000","maker_fees_dollars":"0.0000","client_order_id":"c","created_ts_ms":1,"last_update_reason":"{reason}"}}}}"#
        );
        assert!(
            matches!(owned(&frame), WsDataMessageV2::UserOrder { .. }),
            "{reason}"
        );

        let margin = format!(
            r#"{{"type":"user_order","sid":1,"msg":{{"order_id":"o","user_id":"u","client_order_id":"c","ticker":"KXNVDAPERP","side":"bid","price":"1","fill_count":"0","remaining_count":"0","created_ts_ms":1,"order_source":"user","last_update_reason":"{reason}"}}}}"#
        );
        assert!(
            matches!(
                MarginDataMessage::from_bytes(margin.as_bytes()).unwrap(),
                MarginDataMessage::UserOrder(_)
            ),
            "margin {reason}"
        );
    }
}

#[test]
fn margin_settlement_bounds_cancel_and_subaccount_type() {
    let order = br#"{"type":"user_order","sid":1,"msg":{"order_id":"o","user_id":"u","client_order_id":"c","ticker":"KXNVDAPERP","side":"ask","price":"101.0000","fill_count":"0.00","remaining_count":"0.00","created_ts_ms":1,"order_source":"user","last_update_reason":"SettlementBoundsCancel","subaccount_number":64,"subaccount_type":"managed_isolated"}}"#;
    match MarginDataMessage::from_bytes(order).unwrap() {
        MarginDataMessage::UserOrder(e) => {
            assert_eq!(
                e.msg.last_update_reason,
                Some(MarginLastUpdateReason::SettlementBoundsCancel)
            );
            assert_eq!(e.msg.subaccount_number, Some(64));
            assert_eq!(
                e.msg.subaccount_type,
                Some(MarginWsSubaccountType::ManagedIsolated)
            );
        }
        other => panic!("expected user_order, got {other:?}"),
    }

    let fill = br#"{"type":"fill","sid":1,"msg":{"trade_id":"t","order_id":"o","market_ticker":"KXNVDAPERP","is_taker":true,"side":"bid","ts_ms":1,"price":"1","count":"1","fee_cost":"0","post_position":"1","order_source":"user","subaccount":0,"subaccount_type":"cross"}}"#;
    match MarginDataMessage::from_bytes(fill).unwrap() {
        MarginDataMessage::Fill(e) => {
            assert_eq!(e.msg.subaccount_type, Some(MarginWsSubaccountType::Cross));
        }
        other => panic!("expected fill, got {other:?}"),
    }

    // REST already lists values the AsyncAPI does not; they must not drop the delta.
    let delta = br#"{"type":"orderbook_delta","sid":1,"seq":2,"msg":{"market_ticker":"KXNVDAPERP","price":"1","delta":"-1","side":"ask","last_update_reason":"SettlementBoundsCancel","subaccount":3,"subaccount_type":"swaps"}}"#;
    match MarginDataMessage::from_bytes(delta).unwrap() {
        MarginDataMessage::OrderbookDelta(e) => {
            assert_eq!(e.msg.subaccount_type, Some(MarginWsSubaccountType::Unknown));
            assert_eq!(
                e.msg.last_update_reason,
                Some(MarginLastUpdateReason::SettlementBoundsCancel)
            );
        }
        other => panic!("expected orderbook_delta, got {other:?}"),
    }

    // Absent on public deltas.
    let public = br#"{"type":"orderbook_delta","sid":1,"seq":3,"msg":{"market_ticker":"KXNVDAPERP","price":"1","delta":"1","side":"bid"}}"#;
    match MarginDataMessage::from_bytes(public).unwrap() {
        MarginDataMessage::OrderbookDelta(e) => assert_eq!(e.msg.subaccount_type, None),
        other => panic!("expected orderbook_delta, got {other:?}"),
    }
}

#[test]
fn margin_auction_channel_published_examples() {
    let crossed = br#"{"type":"indicative_opening_price","sending_ts_ms":1792000860150,"sid":14,"seq":2,"msg":{"market_ticker":"KXNVDAPERP","indicative_opening_price":"101.0000","count":"10.00","ts_ms":1792000860123}}"#;
    match MarginDataMessage::from_bytes(crossed).unwrap() {
        MarginDataMessage::IndicativeOpeningPrice(e) => {
            assert_eq!((e.sid, e.seq), (14, Some(2)));
            assert_eq!(e.sending_ts_ms, Some(1792000860150));
            assert_eq!(e.msg.indicative_opening_price.as_deref(), Some("101.0000"));
            assert_eq!(e.msg.count, "10.00");
        }
        other => panic!("expected indicative_opening_price, got {other:?}"),
    }
    let withdrawn = br#"{"type":"indicative_opening_price","sending_ts_ms":1792000880150,"sid":15,"seq":2,"msg":{"market_ticker":"KXNVDAPERP","count":"0.00","ts_ms":1792000880123}}"#;
    match MarginDataMessage::from_bytes(withdrawn).unwrap() {
        MarginDataMessage::IndicativeOpeningPrice(e) => {
            assert_eq!(e.msg.indicative_opening_price, None);
            assert_eq!(e.msg.count, "0.00");
        }
        other => panic!("expected indicative_opening_price, got {other:?}"),
    }
    let auction = br#"{"type":"auction","sending_ts_ms":1792000900150,"sid":14,"seq":3,"msg":{"market_ticker":"KXNVDAPERP","price":"101.0000","count":"10.00","ts_ms":1792000900123}}"#;
    match MarginDataMessage::from_bytes(auction).unwrap() {
        MarginDataMessage::Auction(e) => {
            assert_eq!(e.msg.price, "101.0000");
            assert_eq!(e.msg.count, "10.00");
            assert_eq!(e.msg.ts_ms, 1792000900123);
        }
        other => panic!("expected auction, got {other:?}"),
    }
    // `price` is required on the auction result.
    let missing = br#"{"type":"auction","sid":14,"seq":3,"msg":{"market_ticker":"KXNVDAPERP","count":"10.00","ts_ms":1}}"#;
    assert!(MarginDataMessage::from_bytes(missing).is_err());
}

#[test]
fn margin_exchange_status_published_example() {
    let frame = br#"{"type":"exchange_status","sending_ts_ms":1733047200123,"sid":3,"seq":1,"msg":{"trading_active":false,"ts_ms":1733047200000}}"#;
    match MarginDataMessage::from_bytes(frame).unwrap() {
        MarginDataMessage::ExchangeStatus(e) => {
            assert_eq!(e.msg.trading_active, Some(false));
            // A message carries only the flag that changed.
            assert_eq!(e.msg.exchange_active, None);
            assert_eq!(e.msg.ts_ms, 1733047200000);
        }
        other => panic!("expected exchange_status, got {other:?}"),
    }
}

#[test]
fn margin_lifecycle_pre_open_published_examples() {
    let pre_open = br#"{"type":"market_lifecycle_v2","sending_ts_ms":1792000840150,"sid":13,"seq":5,"msg":{"market_ticker":"KXNVDAPERP","event_type":"deactivated","is_deactivated":true,"is_pre_open":true,"pre_open":{"start_ts_ms":1792000840000,"end_ts_ms":1792000900000}}}"#;
    match MarginDataMessage::from_bytes(pre_open).unwrap() {
        MarginDataMessage::MarketLifecycleV2(e) => {
            assert_eq!(
                e.msg.event_type,
                MarginMarketLifecycleEventType::Deactivated
            );
            assert!(e.msg.is_deactivated);
            assert_eq!(e.msg.is_pre_open, Some(true));
            let session = e.msg.pre_open.unwrap();
            assert_eq!(session.start_ts_ms, 1792000840000);
            assert_eq!(session.end_ts_ms, 1792000900000);
        }
        other => panic!("expected market_lifecycle_v2, got {other:?}"),
    }
    let activated = br#"{"type":"market_lifecycle_v2","sending_ts_ms":1792000900150,"sid":13,"seq":6,"msg":{"market_ticker":"KXBTCPERP","event_type":"activated","is_deactivated":false,"is_pre_open":false}}"#;
    match MarginDataMessage::from_bytes(activated).unwrap() {
        MarginDataMessage::MarketLifecycleV2(e) => {
            assert_eq!(e.msg.is_pre_open, Some(false));
            assert_eq!(e.msg.pre_open, None);
        }
        other => panic!("expected market_lifecycle_v2, got {other:?}"),
    }
    // Pre-open sessions are not live: a frame without the flag still decodes
    // and the flag is reported as absent, not as `false`.
    let legacy = br#"{"type":"market_lifecycle_v2","sid":13,"seq":4,"msg":{"market_ticker":"KXBTCPERP","event_type":"deactivated","is_deactivated":true}}"#;
    match MarginDataMessage::from_bytes(legacy).unwrap() {
        MarginDataMessage::MarketLifecycleV2(e) => assert_eq!(e.msg.is_pre_open, None),
        other => panic!("expected market_lifecycle_v2, got {other:?}"),
    }
}

#[test]
fn margin_trade_block_trade_flag() {
    let frame = br#"{"type":"trade","sid":1,"seq":1,"msg":{"trade_id":"t","market_ticker":"KXBTCPERP","price":"1","count":"1","taker_side":"bid","is_block_trade":true,"ts_ms":1}}"#;
    match MarginDataMessage::from_bytes(frame).unwrap() {
        MarginDataMessage::Trade(e) => assert_eq!(e.msg.is_block_trade, Some(true)),
        other => panic!("expected trade, got {other:?}"),
    }
    let legacy = br#"{"type":"trade","sid":1,"seq":1,"msg":{"trade_id":"t","market_ticker":"KXBTCPERP","price":"1","count":"1","taker_side":"bid","ts_ms":1}}"#;
    match MarginDataMessage::from_bytes(legacy).unwrap() {
        MarginDataMessage::Trade(e) => assert_eq!(e.msg.is_block_trade, None),
        other => panic!("expected trade, got {other:?}"),
    }
}
