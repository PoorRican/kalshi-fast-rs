//! Replays the server examples published in Kalshi's AsyncAPI documents.
//!
//! The fixtures are the `examples[].payload` objects of every message in the
//! Predictions and Perps AsyncAPI specs, one JSON document per line. A
//! published example that fails to decode, or decodes as an unknown frame, is
//! schema drift. This is not live-feed qualification.

pub(crate) use cargo_husky as _;
use kalshi_fast::margin::ws::message::MarginDataMessage;
use kalshi_fast::{WsCommunications, WsDataMessageV2, WsMessageRef, WsMessageV2};

const EVENT_EXAMPLES: &str = include_str!("fixtures/published_ws_examples.jsonl");
const MARGIN_EXAMPLES: &str = include_str!("fixtures/published_margin_ws_examples.jsonl");

#[test]
fn published_event_contract_examples_decode_owned_and_borrowed() {
    let mut count = 0;
    for line in EVENT_EXAMPLES.lines().filter(|line| !line.is_empty()) {
        let owned = WsMessageV2::from_bytes(line.as_bytes())
            .unwrap_or_else(|err| panic!("owned decode failed: {err}\n{line}"));
        assert!(
            !matches!(owned, WsMessageV2::Unknown { .. }),
            "published example decoded as unknown: {line}"
        );
        let borrowed = WsMessageRef::from_bytes(line.as_bytes())
            .unwrap_or_else(|err| panic!("borrowed decode failed: {err}\n{line}"));
        assert!(
            !matches!(borrowed, WsMessageRef::Unknown { .. }),
            "published example borrowed as unknown: {line}"
        );
        borrowed
            .into_owned()
            .unwrap_or_else(|err| panic!("into_owned failed: {err}\n{line}"));
        count += 1;
    }
    assert!(count >= 49, "fixture lost examples: {count}");
}

#[test]
fn published_margin_examples_decode() {
    let mut count = 0;
    for line in MARGIN_EXAMPLES.lines().filter(|line| !line.is_empty()) {
        let message = MarginDataMessage::from_bytes(line.as_bytes())
            .unwrap_or_else(|err| panic!("margin decode failed: {err}\n{line}"));
        assert!(
            !matches!(message, MarginDataMessage::Unknown { .. }),
            "published margin example decoded as unknown: {line}"
        );
        count += 1;
    }
    assert!(count >= 5, "fixture lost examples: {count}");
}

/// Frames the AsyncAPI describes by schema but gives no example for.
#[test]
fn schema_only_frames_decode() {
    let scores = br#"{"type":"ebattle_scores","sid":9,"seq":3,"sending_ts_ms":5,"msg":{"event_id":"e","match_id":"m","received_at":1796140552692,"data":"{\"game\":\"esoccer\",\"home_score\":1}"}}"#;
    let WsMessageV2::Data(WsDataMessageV2::EbattleScores { sid, seq, msg, .. }) =
        WsMessageV2::from_bytes(scores).unwrap()
    else {
        panic!("expected ebattle scores")
    };
    assert_eq!((sid, seq), (Some(9), Some(3)));
    assert_eq!(msg.match_id, "m");
    assert!(msg.data.contains("home_score"));
    let borrowed = WsMessageRef::from_bytes(scores).unwrap();
    assert_eq!(borrowed.subscription_id(), Some(9));
    assert_eq!(borrowed.sequence(), Some(3));

    let list = br#"{"type":"ebattle_scores_matchlist","id":2,"sid":9,"seq":4,"msg":{"match_ids":["a","b"]}}"#;
    let WsMessageV2::Data(WsDataMessageV2::EbattleScoresMatchlist { msg, .. }) =
        WsMessageV2::from_bytes(list).unwrap()
    else {
        panic!("expected ebattle matchlist")
    };
    assert_eq!(msg.match_ids, ["a", "b"]);

    let rfq = br#"{"type":"rfq_created","sid":1,"seq":1,"msg":{"id":"r","creator_id":"c","market_ticker":"KXMVE-1","created_ts":"2026-12-04T00:00:00Z","mve_collection_ticker":"KXMVE","allowed_leg_misses":2}}"#;
    let WsMessageV2::Data(WsDataMessageV2::Communications {
        msg: WsCommunications::RfqCreated(rfq),
        ..
    }) = WsMessageV2::from_bytes(rfq).unwrap()
    else {
        panic!("expected rfq_created")
    };
    assert_eq!(rfq.allowed_leg_misses, Some(2));
}
