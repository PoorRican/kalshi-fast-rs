//! Offline replay of published AsyncAPI examples for message types added in
//! the 2026-12 refresh, through both the owned and the borrowed parser.

pub(crate) use cargo_husky as _;
use kalshi_fast::{
    WsChannelV2, WsCommunications, WsDataMessageRef, WsDataMessageV2, WsMarketLifecycleEventType,
    WsMessageRef, WsMessageV2, WsMsgType,
};

fn owned(frame: &str) -> WsDataMessageV2 {
    match WsMessageV2::from_bytes(frame.as_bytes()).expect("owned parse") {
        WsMessageV2::Data(data) => data,
        other => panic!("expected data frame, got {other:?}"),
    }
}

/// Parses with the borrowed parser and checks it agrees on cursor metadata.
fn borrowed_agrees(frame: &str, data: &WsDataMessageV2) {
    let owned = WsMessageV2::from_bytes(frame.as_bytes()).expect("owned parse");
    let converted = WsMessageRef::from_bytes(frame.as_bytes())
        .expect("borrowed parse")
        .into_owned()
        .expect("borrowed to owned");
    assert_eq!(converted.subscription_id(), owned.subscription_id());
    assert_eq!(converted.sequence(), owned.sequence());
    let WsMessageV2::Data(converted) = converted else {
        panic!("expected borrowed data frame");
    };
    assert_eq!(
        std::mem::discriminant(&converted),
        std::mem::discriminant(data)
    );
}

#[test]
fn event_finalized_example_parses() {
    let frame = r#"{"type":"event_finalized","sending_ts_ms":1669149841234,"sid":5,"seq":11,"msg":{"event_ticker":"KXBTCD-26MAY2018","finalized_ts":1669149841}}"#;
    let data = owned(frame);
    borrowed_agrees(frame, &data);
    let WsDataMessageV2::EventFinalized { sid, seq, msg, .. } = data else {
        panic!("expected event_finalized");
    };
    assert_eq!((sid, seq), (Some(5), Some(11)));
    assert_eq!(msg.event_ticker, "KXBTCD-26MAY2018");
    assert_eq!(msg.finalized_ts, 1669149841);
}

#[test]
fn milestone_updated_example_parses() {
    let frame = r#"{"type":"milestone_updated","sending_ts_ms":1796140552692,"sid":5,"seq":11,"msg":{"milestone_id":"39e357c5-c153-5faf-89a2-59d1bb1edd72","last_updated_ts_us":1796140552100001,"milestone":{"id":"39e357c5-c153-5faf-89a2-59d1bb1edd72","category":"Sports","type":"football_game","start_date":"2026-12-05T18:00:00Z","related_event_tickers":["KXNCAAFGAME-26DEC05TTUTAH"],"primary_event_tickers":["KXNCAAFGAME-26DEC05TTUTAH"],"title":"Texas Tech at Utah","notification_message":"Game starts soon","details":{},"source_ids":{},"last_updated_ts":"2026-12-01T15:55:52.100001Z"}}}"#;
    let data = owned(frame);
    borrowed_agrees(frame, &data);
    let WsDataMessageV2::MilestoneUpdated { msg, .. } = data else {
        panic!("expected milestone_updated");
    };
    assert_eq!(msg.last_updated_ts_us, 1796140552100001);
    assert_eq!(msg.milestone["title"], "Texas Tech at Utah");
    // The payload is the public milestone Get Milestone returns.
    let milestone: kalshi_fast::Milestone =
        serde_json::from_value(serde_json::Value::Object(msg.milestone)).unwrap();
    assert_eq!(milestone.id.as_deref(), Some(msg.milestone_id.as_str()));

    let missing = r#"{"type":"milestone_updated","sid":5,"seq":12,"msg":{"milestone_id":"m","milestone":{}}}"#;
    assert!(WsMessageV2::from_bytes(missing.as_bytes()).is_err());
}

#[test]
fn cover_market_lifecycle_example_parses() {
    let frame = r#"{"type":"cover_market_lifecycle","sending_ts_ms":1669149841234,"sid":16,"seq":4,"msg":{"market_ticker":"KXRFQRAINHOURS-35242N101831W-26DEC0106Z-12H-G0","determination_ts":1796155200,"result":"no","settlement_value":"0.0000","event_type":"determined"}}"#;
    let data = owned(frame);
    borrowed_agrees(frame, &data);
    let WsDataMessageV2::CoverMarketLifecycle { msg, .. } = data else {
        panic!("expected cover_market_lifecycle");
    };
    assert_eq!(msg.event_type, WsMarketLifecycleEventType::Determined);
    assert_eq!(msg.result.as_deref(), Some("no"));
    assert_eq!(msg.settlement_value.as_deref(), Some("0.0000"));
    assert_eq!(
        WsChannelV2::CoverMarketLifecycle.as_str(),
        "cover_market_lifecycle"
    );
    assert!(!WsChannelV2::CoverMarketLifecycle.is_private());
}

#[test]
fn ebattle_frames_parse() {
    let score = r#"{"type":"ebattle_scores","sid":9,"seq":2,"msg":{"event_id":"e-1","match_id":"39e357c5-c153-5faf-89a2-59d1bb1edd72","received_at":1796140552692,"data":"{\"game\":\"efootball\",\"status\":\"live\"}"}}"#;
    let data = owned(score);
    borrowed_agrees(score, &data);
    let WsDataMessageV2::EbattleScores { msg, .. } = data else {
        panic!("expected ebattle_scores");
    };
    let inner: serde_json::Value = serde_json::from_str(&msg.data).unwrap();
    assert_eq!(inner["game"], "efootball");

    let list = r#"{"type":"ebattle_scores_matchlist","id":3,"sid":9,"seq":3,"msg":{"match_ids":["a","b"]}}"#;
    let data = owned(list);
    borrowed_agrees(list, &data);
    let WsDataMessageV2::EbattleScoresMatchlist { msg, .. } = data else {
        panic!("expected ebattle_scores_matchlist");
    };
    assert_eq!(msg.match_ids, ["a", "b"]);

    let ok = r#"{"type":"ok","id":2,"sid":9,"seq":1,"msg":{"match_ids":["all"]}}"#;
    match WsMessageV2::from_bytes(ok.as_bytes()).unwrap() {
        WsMessageV2::Ok { msg: Some(msg), .. } => {
            assert_eq!(msg.match_ids.as_deref(), Some(&["all".to_string()][..]));
        }
        other => panic!("expected ok with match_ids, got {other:?}"),
    }

    assert!(WsChannelV2::EbattleScores.is_private());
    assert_eq!(
        serde_json::to_value(WsChannelV2::EbattleScores).unwrap(),
        "ebattle_scores"
    );
    for (raw, expected) in [
        ("ebattle_scores", WsMsgType::EbattleScores),
        (
            "ebattle_scores_matchlist",
            WsMsgType::EbattleScoresMatchlist,
        ),
        ("event_finalized", WsMsgType::EventFinalized),
        ("milestone_updated", WsMsgType::MilestoneUpdated),
        ("cover_market_lifecycle", WsMsgType::CoverMarketLifecycle),
    ] {
        let parsed: WsMsgType = serde_json::from_value(serde_json::json!(raw)).unwrap();
        assert_eq!(parsed, expected);
        assert_eq!(expected.as_str(), raw);
    }
}

#[test]
fn rfq_frames_carry_allowed_leg_misses() {
    let combo = r#"{"type":"rfq_created","sending_ts_ms":1669149841234,"sid":15,"seq":11,"msg":{"id":"rfq_456","creator_id":"c","market_ticker":"KXMVE-24DEC-COMBO","event_ticker":"KXMVE-24DEC-EVENT","target_cost_dollars":"100.0000","created_ts":"2024-12-01T10:00:00Z","mve_collection_ticker":"KXMVE-24DEC","allowed_leg_misses":1,"mve_selected_legs":[{"event_ticker":"KXEVENTA-24DEC","market_ticker":"KXEVENTA-24DEC-YES","side":"yes","yes_settlement_value_dollars":"1.0000"}]}}"#;
    let single = r#"{"type":"rfq_created","sid":15,"seq":12,"msg":{"id":"rfq_123","creator_id":"c","market_ticker":"FED-23DEC-T3.00","contracts_fp":"100.00","created_ts":"2024-12-01T10:00:00Z"}}"#;
    for (frame, expected) in [(combo, Some(1)), (single, None)] {
        let WsDataMessageV2::Communications {
            msg: WsCommunications::RfqCreated(msg),
            ..
        } = owned(frame)
        else {
            panic!("expected rfq_created");
        };
        assert_eq!(msg.allowed_leg_misses, expected);
        let WsMessageRef::Data(WsDataMessageRef::Communications { msg, .. }) =
            WsMessageRef::from_bytes(frame.as_bytes()).unwrap()
        else {
            panic!("expected borrowed communications");
        };
        let WsCommunications::RfqCreated(msg) = msg.into_owned() else {
            panic!("expected rfq_created");
        };
        assert_eq!(msg.allowed_leg_misses, expected);
    }

    let batch = r#"{"type":"rfq_batch_created","sid":15,"seq":16,"msg":{"id":"rfq_batch_123","creator_id":"c","created_ts":"2024-12-01T10:00:00Z","allowed_leg_misses":0,"legs":[{"event_ticker":"KXEVENTA-24DEC","market_ticker":"KXEVENTA-24DEC-YES","side":"yes"}],"rfqs":[{"id":"rfq_456","market_ticker":"KXMVE-24DEC-COMBO-AB","event_ticker":"KXMVE-24DEC-EVENT-AB","target_cost_dollars":"5.0000","mve_collection_ticker":"KXMVE-24DEC","leg_indices":[0]}]}}"#;
    let WsDataMessageV2::Communications {
        msg: WsCommunications::RfqBatchCreated(msg),
        ..
    } = owned(batch)
    else {
        panic!("expected rfq_batch_created");
    };
    assert_eq!(msg.allowed_leg_misses, Some(0));
}
