//! Replays every server-message example published in Kalshi's AsyncAPI specs
//! (snapshot 2026-12-14) through the owned and borrowed parsers.
//!
//! Published examples are not live-feed qualification; they pin the crate to
//! the documented shapes so a new message type cannot silently fall through
//! to `Unknown`.

pub(crate) use cargo_husky as _;
use kalshi_fast::{
    MarginChannel, MarginDataMessage, WsChannelV2, WsDataMessageV2, WsMessageRef, WsMessageV2,
    WsUpdateAction, WsUpdateSubscriptionParamsV2,
};

const EVENT_EXAMPLES: &str = include_str!("fixtures/asyncapi_server_examples.jsonl");
const MARGIN_EXAMPLES: &str = include_str!("fixtures/perps_asyncapi_server_examples.jsonl");

#[test]
fn published_event_contract_examples_parse_to_known_messages() {
    let mut count = 0;
    for line in EVENT_EXAMPLES.lines().filter(|line| !line.is_empty()) {
        let owned = WsMessageV2::from_bytes(line.as_bytes())
            .unwrap_or_else(|err| panic!("owned parse failed for {line}: {err}"));
        assert!(
            !matches!(owned, WsMessageV2::Unknown { .. }),
            "unmodeled message type: {line}"
        );
        let borrowed = WsMessageRef::from_bytes(line.as_bytes())
            .unwrap_or_else(|err| panic!("borrowed parse failed for {line}: {err}"));
        assert!(
            !matches!(borrowed, WsMessageRef::Unknown { .. }),
            "unmodeled borrowed message type: {line}"
        );
        count += 1;
    }
    assert_eq!(count, 49);
}

#[test]
fn published_margin_examples_parse_to_known_messages() {
    let mut count = 0;
    for line in MARGIN_EXAMPLES.lines().filter(|line| !line.is_empty()) {
        let parsed = MarginDataMessage::from_bytes(line.as_bytes())
            .unwrap_or_else(|err| panic!("margin parse failed for {line}: {err}"));
        assert!(
            !matches!(parsed, MarginDataMessage::Unknown { .. }),
            "unmodeled margin message type: {line}"
        );
        count += 1;
    }
    assert_eq!(count, 4);
}

#[test]
fn december_lifecycle_and_score_messages_carry_their_payloads() {
    let finalized = br#"{"type":"event_finalized","sid":5,"seq":11,"msg":{"event_ticker":"KXBTCD-26MAY2018","finalized_ts":1669149841}}"#;
    match WsMessageV2::from_bytes(finalized).unwrap() {
        WsMessageV2::Data(WsDataMessageV2::EventFinalized { sid, seq, msg, .. }) => {
            assert_eq!((sid, seq), (Some(5), Some(11)));
            assert_eq!(msg.event_ticker, "KXBTCD-26MAY2018");
            assert_eq!(msg.finalized_ts, 1669149841);
        }
        other => panic!("unexpected message: {other:?}"),
    }

    let cover = br#"{"type":"cover_market_lifecycle","sid":16,"seq":4,"msg":{"market_ticker":"KXRFQRAINHOURS-X","determination_ts":1796155200,"result":"no","settlement_value":"0.0000","event_type":"determined"}}"#;
    match WsMessageRef::from_bytes(cover).unwrap() {
        WsMessageRef::Data(data) => match data.into_owned() {
            WsDataMessageV2::CoverMarketLifecycle { msg, .. } => {
                assert_eq!(msg.market_ticker, "KXRFQRAINHOURS-X");
                assert_eq!(msg.settlement_value.as_deref(), Some("0.0000"));
            }
            other => panic!("unexpected message: {other:?}"),
        },
        other => panic!("unexpected message: {other:?}"),
    }

    let milestone = br#"{"type":"milestone_updated","sid":5,"seq":12,"msg":{"milestone_id":"m-1","last_updated_ts_us":1796140552100001,"milestone":{"id":"m-1","category":"Sports","type":"football_game","start_date":"2026-12-05T18:00:00Z","related_event_tickers":["E"],"primary_event_tickers":["E"],"title":"A at B","notification_message":"soon","details":{},"source_ids":{},"last_updated_ts":"2026-12-01T15:55:52.100001Z"}}}"#;
    match WsMessageV2::from_bytes(milestone).unwrap() {
        WsMessageV2::Data(WsDataMessageV2::MilestoneUpdated { msg, .. }) => {
            assert_eq!(msg.milestone_id, "m-1");
            assert_eq!(msg.last_updated_ts_us, 1796140552100001);
            assert_eq!(msg.milestone.title.as_deref(), Some("A at B"));
        }
        other => panic!("unexpected message: {other:?}"),
    }

    let scores = br#"{"type":"ebattle_scores","sid":9,"seq":2,"msg":{"event_id":"e","match_id":"m-1","received_at":1796140552,"data":"{\"game\":\"esoccer\",\"home_score\":1}"}}"#;
    for parsed in [
        WsMessageV2::from_bytes(scores).unwrap(),
        match WsMessageRef::from_bytes(scores).unwrap() {
            WsMessageRef::Data(data) => WsMessageV2::Data(data.into_owned()),
            other => panic!("unexpected message: {other:?}"),
        },
    ] {
        match parsed {
            WsMessageV2::Data(WsDataMessageV2::EbattleScores { msg, .. }) => {
                assert_eq!(msg.match_id, "m-1");
                let state: serde_json::Value = serde_json::from_str(&msg.data).unwrap();
                assert_eq!(state["home_score"], 1);
            }
            other => panic!("unexpected message: {other:?}"),
        }
    }

    let matchlist = br#"{"type":"ebattle_scores_matchlist","id":3,"sid":9,"seq":3,"msg":{"match_ids":["m-1","m-2"]}}"#;
    match WsMessageV2::from_bytes(matchlist).unwrap() {
        WsMessageV2::Data(WsDataMessageV2::EbattleScoresMatchlist { msg, .. }) => {
            assert_eq!(msg.match_ids, ["m-1", "m-2"]);
        }
        other => panic!("unexpected message: {other:?}"),
    }
}

#[test]
fn new_channels_and_match_actions_use_published_wire_names() {
    assert_eq!(
        WsChannelV2::CoverMarketLifecycle.as_str(),
        "cover_market_lifecycle"
    );
    assert!(!WsChannelV2::CoverMarketLifecycle.is_private());
    assert_eq!(
        serde_json::to_value(WsChannelV2::EbattleScores).unwrap(),
        "ebattle_scores"
    );
    assert!(WsChannelV2::EbattleScores.is_private());
    assert_eq!(
        serde_json::to_value(MarginChannel::ExchangeStatus).unwrap(),
        "exchange_status"
    );

    let update = WsUpdateSubscriptionParamsV2 {
        action: WsUpdateAction::SubscribeMatches,
        sid: Some(1),
        sids: None,
        market_ticker: None,
        market_tickers: None,
        market_id: None,
        market_ids: None,
        send_initial_snapshot: None,
        index_ids: None,
        underlying_tickers: None,
        match_ids: Some(vec!["all".into()]),
    };
    assert_eq!(
        serde_json::to_value(&update).unwrap(),
        serde_json::json!({"action": "subscribe_matches", "sid": 1, "match_ids": ["all"]})
    );
    assert_eq!(
        serde_json::to_value(WsUpdateAction::Matchlist).unwrap(),
        "matchlist"
    );
}

#[test]
fn margin_december_payloads_decode() {
    let status = br#"{"type":"exchange_status","sid":3,"seq":1,"sending_ts_ms":1733047200123,"msg":{"trading_active":false,"ts_ms":1733047200000}}"#;
    match MarginDataMessage::from_bytes(status).unwrap() {
        MarginDataMessage::ExchangeStatus(envelope) => {
            assert_eq!(envelope.msg.trading_active, Some(false));
            assert_eq!(envelope.msg.exchange_active, None);
            assert_eq!(envelope.msg.ts_ms, 1733047200000);
        }
        other => panic!("unexpected message: {other:?}"),
    }

    let delta = br#"{"type":"orderbook_delta","sid":1,"seq":2,"msg":{"market_ticker":"KXAAPLPERP","price":"1.0000","delta":"-1.00","side":"bid","last_update_reason":"SettlementBoundsCancel","subaccount":64,"subaccount_type":"managed_isolated","ts_ms":1}}"#;
    match MarginDataMessage::from_bytes(delta).unwrap() {
        MarginDataMessage::OrderbookDelta(envelope) => {
            assert_eq!(
                envelope.msg.last_update_reason,
                Some(kalshi_fast::margin::ws::message::MarginLastUpdateReason::SettlementBoundsCancel)
            );
            assert_eq!(
                envelope.msg.subaccount_type,
                Some(kalshi_fast::MarginSubaccountType::ManagedIsolated)
            );
        }
        other => panic!("unexpected message: {other:?}"),
    }

    let trade = br#"{"type":"trade","sid":1,"seq":3,"msg":{"trade_id":"t","market_ticker":"KXAAPLPERP","price":"1.0000","count":"1.00","taker_side":"ask","is_block_trade":true,"ts_ms":2}}"#;
    match MarginDataMessage::from_bytes(trade).unwrap() {
        MarginDataMessage::Trade(envelope) => {
            assert_eq!(envelope.msg.is_block_trade, Some(true));
        }
        other => panic!("unexpected message: {other:?}"),
    }
}
