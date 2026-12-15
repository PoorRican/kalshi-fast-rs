use kalshi_fast::{WsEnvelope, WsEnvelopeRef, WsMessageRef, WsMessageV2};
use serde_json::Value;

const CAPTURED_MUTATION_FRAMES: &str = include_str!("fixtures/control_frame_mutation.jsonl");

fn captured_frames() -> impl Iterator<Item = &'static str> {
    CAPTURED_MUTATION_FRAMES
        .lines()
        .filter(|line| !line.is_empty())
}

#[test]
fn captured_mutation_control_acks_preserve_subscription_sequences() {
    let frames: Vec<_> = captured_frames().collect();
    assert_eq!(
        frames.len(),
        12,
        "fixture should remain a small captured window"
    );

    let expected_sequences = [
        386119, 386120, 386121, 386122, 386127, 386128, 386129, 386130, 386131, 386132, 386133,
        386134,
    ];

    for (frame, expected_sequence) in frames.iter().zip(expected_sequences) {
        let owned = WsMessageV2::from_bytes(frame.as_bytes()).expect("captured frame must parse");
        assert_eq!(owned.subscription_id(), Some(1));
        assert_eq!(owned.sequence(), Some(expected_sequence));

        let borrowed =
            WsMessageRef::from_bytes(frame.as_bytes()).expect("captured frame must parse");
        assert_eq!(borrowed.subscription_id(), Some(1));
        assert_eq!(borrowed.sequence(), Some(expected_sequence));
        assert_eq!(
            borrowed
                .into_owned()
                .expect("borrowed frame must own")
                .sequence(),
            Some(expected_sequence)
        );
    }

    assert!(matches!(
        WsMessageV2::from_bytes(frames[2].as_bytes()).expect("delete acknowledgement must parse"),
        WsMessageV2::Ok {
            id: Some(2),
            sid: Some(1),
            seq: Some(386121),
            ..
        }
    ));
    assert!(matches!(
        WsMessageV2::from_bytes(frames[3].as_bytes()).expect("add acknowledgement must parse"),
        WsMessageV2::Ok {
            id: Some(3),
            sid: Some(1),
            seq: Some(386122),
            ..
        }
    ));
}

#[test]
fn captured_control_envelope_fields_are_not_silently_dropped() {
    for raw in [
        captured_frames()
            .nth(2)
            .expect("delete acknowledgement fixture"),
        captured_frames()
            .nth(3)
            .expect("add acknowledgement fixture"),
    ] {
        let json: Value = serde_json::from_str(raw).expect("fixture must be JSON");
        let mut raw_fields = json.as_object().expect("fixture must be an object").clone();
        let expected_type = raw_fields
            .remove("type")
            .expect("type must be present")
            .as_str()
            .expect("type must be a string")
            .to_owned();
        let expected_id = raw_fields
            .remove("id")
            .expect("id must be present")
            .as_u64();
        let expected_sid = raw_fields
            .remove("sid")
            .expect("sid must be present")
            .as_u64();
        let expected_sequence = raw_fields
            .remove("seq")
            .expect("seq must be present")
            .as_u64();
        let expected_msg = raw_fields
            .remove("msg")
            .expect("msg must be present")
            .to_string();
        assert!(
            raw_fields.is_empty(),
            "every captured envelope field must be represented: {raw_fields:?}"
        );

        let owned_envelope: WsEnvelope =
            serde_json::from_str(raw).expect("owned envelope must parse");
        assert_eq!(owned_envelope.msg_type.as_str(), expected_type);
        assert_eq!(owned_envelope.id, expected_id);
        assert_eq!(owned_envelope.sid, expected_sid);
        assert_eq!(owned_envelope.seq, expected_sequence);
        assert_eq!(owned_envelope.msg_raw(), Some(expected_msg.as_str()));
        let owned = owned_envelope
            .into_message()
            .expect("owned envelope must convert");
        assert_eq!(owned.subscription_id(), expected_sid);
        assert_eq!(owned.sequence(), expected_sequence);

        let borrowed_envelope: WsEnvelopeRef<'_> =
            serde_json::from_str(raw).expect("borrowed envelope must parse");
        assert_eq!(borrowed_envelope.msg_type.as_str(), expected_type);
        assert_eq!(borrowed_envelope.id, expected_id);
        assert_eq!(borrowed_envelope.sid, expected_sid);
        assert_eq!(borrowed_envelope.seq, expected_sequence);
        assert_eq!(borrowed_envelope.msg_raw(), Some(expected_msg.as_str()));
        let borrowed = borrowed_envelope
            .into_message()
            .expect("borrowed envelope must convert");
        assert_eq!(borrowed.subscription_id(), expected_sid);
        assert_eq!(borrowed.sequence(), expected_sequence);
    }
}

#[test]
fn every_control_arm_preserves_optional_position_metadata() {
    let frames = [
        (
            r#"{"type":"subscribed","id":1,"sid":99,"seq":1,"msg":{"sid":7}}"#,
            Some(99),
            Some(1),
        ),
        (
            r#"{"type":"unsubscribed","id":2,"sid":7,"seq":2}"#,
            Some(7),
            Some(2),
        ),
        (
            r#"{"type":"list_subscriptions","id":3,"sid":7,"seq":3,"subscriptions":[]}"#,
            Some(7),
            Some(3),
        ),
        (
            r#"{"type":"ok","id":4,"sid":7,"seq":4,"msg":{}}"#,
            Some(7),
            Some(4),
        ),
        (
            r#"{"type":"error","id":5,"sid":7,"seq":5,"msg":{"code":10,"msg":"bad request"}}"#,
            Some(7),
            Some(5),
        ),
    ];

    for (frame, sid, sequence) in frames {
        let wire_owned = WsMessageV2::from_bytes(frame.as_bytes()).expect("wire frame must parse");
        assert_eq!(wire_owned.subscription_id(), sid);
        assert_eq!(wire_owned.sequence(), sequence);

        let wire_borrowed =
            WsMessageRef::from_bytes(frame.as_bytes()).expect("borrowed wire frame must parse");
        assert_eq!(wire_borrowed.subscription_id(), sid);
        assert_eq!(wire_borrowed.sequence(), sequence);

        let envelope_owned: WsEnvelope =
            serde_json::from_str(frame).expect("owned envelope must parse");
        let envelope_owned = envelope_owned
            .into_message()
            .expect("owned envelope must convert");
        assert_eq!(envelope_owned.subscription_id(), sid);
        assert_eq!(envelope_owned.sequence(), sequence);

        let envelope_borrowed: WsEnvelopeRef<'_> =
            serde_json::from_str(frame).expect("borrowed envelope must parse");
        let envelope_borrowed = envelope_borrowed
            .into_message()
            .expect("borrowed envelope must convert");
        assert_eq!(envelope_borrowed.subscription_id(), sid);
        assert_eq!(envelope_borrowed.sequence(), sequence);
    }
}

fn assert_borrowed_from(bytes: &[u8], value: &str) {
    let start = bytes.as_ptr() as usize;
    let ptr = value.as_ptr() as usize;
    assert!(ptr >= start && ptr + value.len() <= start + bytes.len());
}

#[test]
fn control_payloads_preserve_metadata_and_borrow_filter_strings() {
    use kalshi_fast::WsChannelV2;

    let ack = br#"{"type":"subscribed","id":1,"sid":7,"seq":8,"sending_ts_ms":123,"msg":{"channel":"pyth_value","sid":7}}"#;
    let owned = WsMessageV2::from_bytes(ack).unwrap();
    assert!(matches!(
        owned,
        WsMessageV2::Subscribed {
            channel: Some(WsChannelV2::PythValue),
            ..
        }
    ));
    assert_eq!(owned.sending_ts_ms(), Some(123));
    let borrowed = WsMessageRef::from_bytes(ack).unwrap();
    assert!(matches!(
        borrowed,
        WsMessageRef::Subscribed {
            channel: Some(WsChannelV2::PythValue),
            ..
        }
    ));
    assert_eq!(borrowed.into_owned().unwrap().sending_ts_ms(), Some(123));

    let filters = br#"{"type":"ok","sid":7,"seq":9,"sending_ts_ms":124,"msg":{"market_tickers":["MARKET"],"market_ids":["ID"],"index_ids":["BRTI"],"underlying_tickers":["Metal.XAU/USD"]}}"#;
    let borrowed = WsMessageRef::from_bytes(filters).unwrap();
    assert_eq!(borrowed.sending_ts_ms(), Some(124));
    match &borrowed {
        WsMessageRef::Ok { msg: Some(msg), .. } => {
            for value in [
                &msg.market_tickers.as_ref().unwrap()[0],
                &msg.market_ids.as_ref().unwrap()[0],
                &msg.index_ids.as_ref().unwrap()[0],
                &msg.underlying_tickers.as_ref().unwrap()[0],
            ] {
                assert_borrowed_from(filters, value);
            }
        }
        other => panic!("expected filter acknowledgement, got {other:?}"),
    }
    match borrowed.into_owned().unwrap() {
        WsMessageV2::Ok { msg: Some(msg), .. } => {
            assert_eq!(msg.underlying_tickers.unwrap(), ["Metal.XAU/USD"]);
            assert_eq!(msg.index_ids.unwrap(), ["BRTI"]);
        }
        other => panic!("expected owned acknowledgement, got {other:?}"),
    }

    let list = br#"{"type":"ok","id":3,"sending_ts_ms":125,"msg":[{"channel":"ticker","sid":10}]}"#;
    let parsed = WsMessageRef::from_bytes(list).unwrap();
    match &parsed {
        WsMessageRef::ListSubscriptions { subscriptions, .. } => {
            assert_eq!(subscriptions[0].sid, 10);
            assert_borrowed_from(list, &subscriptions[0].channel);
        }
        other => panic!("expected list acknowledgement, got {other:?}"),
    }
    assert_eq!(parsed.sending_ts_ms(), Some(125));

    for code in [10, 25] {
        let frame = format!(
            r#"{{"type":"error","sid":7,"seq":10,"sending_ts_ms":126,"msg":{{"code":{code},"msg":"channel closed","market_ticker":"M","market_tickers":["M","N"]}}}}"#
        );
        let borrowed = WsMessageRef::from_bytes(frame.as_bytes()).unwrap();
        assert_eq!(borrowed.subscription_id(), Some(7));
        assert_eq!(borrowed.sequence(), Some(10));
        assert_eq!(borrowed.sending_ts_ms(), Some(126));
        match &borrowed {
            WsMessageRef::Error { error, .. } => {
                assert_eq!(error.code, Some(code));
                assert_borrowed_from(frame.as_bytes(), error.msg.as_ref().unwrap());
                assert_borrowed_from(frame.as_bytes(), &error.market_tickers.as_ref().unwrap()[0]);
            }
            other => panic!("expected terminal error, got {other:?}"),
        }
        match borrowed.into_owned().unwrap() {
            WsMessageV2::Error { error, .. } => {
                assert_eq!(error.msg.as_deref(), Some("channel closed"));
                assert_eq!(error.market_ticker.as_deref(), Some("M"));
                assert_eq!(error.market_tickers.unwrap(), ["M", "N"]);
            }
            other => panic!("expected owned terminal error, got {other:?}"),
        }
    }
}

#[test]
fn published_feed_and_batch_events_dispatch_in_all_decode_paths() {
    use kalshi_fast::{WsCommunications, WsDataMessageV2};

    let cases = [
        (
            "cfbenchmarks_value_5hz",
            r#"{"index_id":"BRTI","value_usd":"68000.12","source_ts_ms":100,"received_at":101,"data":"{}"}"#,
        ),
        (
            "cfbenchmarks_value_5hz_indexlist",
            r#"{"index_ids":["BRTI","ETHUSD_RTI"]}"#,
        ),
        (
            "pyth_value",
            r#"{"underlying_ticker":"Metal.XAU/USD","value_usd":"82.1","source_ts_ms":100,"received_at":101}"#,
        ),
        (
            "pyth_value_underlying_list",
            r#"{"underlying_tickers":["Metal.XAU/USD"]}"#,
        ),
        (
            "rfq_batch_created",
            r#"{"id":"batch","creator_id":"creator","created_ts":"2024-12-01T10:00:00Z","legs":[],"rfqs":[]}"#,
        ),
        (
            "rfq_batch_deleted",
            r#"{"id":"batch","creator_id":"creator","rfq_ids":["rfq"],"deleted_ts":"2024-12-01T10:05:00Z"}"#,
        ),
        (
            "batch_quote_created",
            r#"{"batch_quote_id":"quote","rfq_batch_id":"batch","quote_creator_id":"creator","created_ts":"2024-12-01T10:02:00Z","quotes":[]}"#,
        ),
        (
            "rfq_batch_best_quotes",
            r#"{"rfq_batch_id":"batch","version":7,"updated_ts":"2024-12-01T10:02:30Z","yes_complete":false,"no_complete":true,"rfqs":[]}"#,
        ),
        (
            "batch_quote_accepted",
            r#"{"batch_quote_id":"quote","rfq_batch_id":"batch","quote_creator_id":"maker","rfq_creator_id":"creator","accepted_side":"no","accepted_ts":"2024-12-01T10:03:00Z","quotes":[]}"#,
        ),
        (
            "rfq_batch_executed",
            r#"{"rfq_batch_id":"batch","rfq_creator_id":"creator","executed_rfq_ids":["rfq"],"failed_rfq_ids":[],"executed_ts":"2024-12-01T10:03:05Z","close_reason":"executed"}"#,
        ),
        (
            "batch_quote_executed",
            r#"{"batch_quote_id":"quote","rfq_batch_id":"batch","rfq_creator_id":"creator","executed_rfq_ids":["rfq"],"failed_rfq_ids":[],"executed_ts":"2024-12-01T10:03:05Z","close_reason":"executed"}"#,
        ),
    ];

    fn kind(message: &WsMessageV2) -> &'static str {
        match message {
            WsMessageV2::Data(WsDataMessageV2::CfbenchmarksValue5hz { .. }) => {
                "cfbenchmarks_value_5hz"
            }
            WsMessageV2::Data(WsDataMessageV2::CfbenchmarksValue5hzIndexlist { .. }) => {
                "cfbenchmarks_value_5hz_indexlist"
            }
            WsMessageV2::Data(WsDataMessageV2::PythValue { .. }) => "pyth_value",
            WsMessageV2::Data(WsDataMessageV2::PythValueUnderlyingList { .. }) => {
                "pyth_value_underlying_list"
            }
            WsMessageV2::Data(WsDataMessageV2::Communications { msg, .. }) => match msg {
                WsCommunications::RfqBatchCreated(_) => "rfq_batch_created",
                WsCommunications::RfqBatchDeleted(_) => "rfq_batch_deleted",
                WsCommunications::BatchQuoteCreated(_) => "batch_quote_created",
                WsCommunications::RfqBatchBestQuotes(_) => "rfq_batch_best_quotes",
                WsCommunications::BatchQuoteAccepted(_) => "batch_quote_accepted",
                WsCommunications::RfqBatchExecuted(_) => "rfq_batch_executed",
                WsCommunications::BatchQuoteExecuted(_) => "batch_quote_executed",
                _ => "other communications",
            },
            _ => "other",
        }
    }

    for (event, payload) in cases {
        let frame = format!(
            r#"{{"type":"{event}","sid":15,"seq":23,"sending_ts_ms":1234,"msg":{payload}}}"#
        );
        let owned = WsMessageV2::from_bytes(frame.as_bytes()).unwrap();
        let borrowed = WsMessageRef::from_bytes(frame.as_bytes()).unwrap();
        let owned_env: WsEnvelope = serde_json::from_str(&frame).unwrap();
        let borrowed_env: WsEnvelopeRef<'_> = serde_json::from_str(&frame).unwrap();
        let messages = [
            owned,
            borrowed.into_owned().unwrap(),
            owned_env.into_message().unwrap(),
            borrowed_env.into_message().unwrap().into_owned().unwrap(),
        ];
        for message in messages {
            assert_eq!(kind(&message), event);
            assert_eq!(message.subscription_id(), Some(15));
            assert_eq!(message.sequence(), Some(23));
            assert_eq!(message.sending_ts_ms(), Some(1234));
        }
    }
}

#[test]
fn unpublished_message_types_remain_forward_compatible() {
    for kind in ["multivariate", "multivariate_lookup", "future_type"] {
        let frame =
            format!(r#"{{"type":"{kind}","sid":9,"seq":10,"sending_ts_ms":11,"msg":{{"x":1}}}}"#);
        let owned = WsMessageV2::from_bytes(frame.as_bytes()).unwrap();
        assert!(
            matches!(&owned, WsMessageV2::Unknown { msg_type, .. } if msg_type.as_str() == kind)
        );
        let borrowed = WsMessageRef::from_bytes(frame.as_bytes()).unwrap();
        assert!(
            matches!(&borrowed, WsMessageRef::Unknown { msg_type, .. } if msg_type.as_str() == kind)
        );
        assert_eq!(borrowed.sending_ts_ms(), Some(11));
        assert_eq!(borrowed.into_owned().unwrap().sequence(), Some(10));
    }
}

#[test]
fn feed_and_batch_strings_borrow_the_original_wire_buffer() {
    use kalshi_fast::{WsCommunicationsRef, WsDataMessageRef};

    let feed = br#"{"type":"pyth_value","sid":1,"seq":2,"sending_ts_ms":3,"msg":{"underlying_ticker":"Metal.XAU/USD","value_usd":"82.1","source_ts_ms":100,"received_at":101}}"#;
    let message = WsMessageRef::from_bytes(feed).unwrap();
    match &message {
        WsMessageRef::Data(WsDataMessageRef::PythValue { msg, .. }) => {
            assert_borrowed_from(feed, &msg.underlying_ticker);
            assert_borrowed_from(feed, &msg.value_usd);
        }
        other => panic!("expected Pyth value, got {other:?}"),
    }
    assert_eq!(message.sending_ts_ms(), Some(3));

    let batch = br#"{"type":"rfq_batch_deleted","sid":1,"seq":3,"sending_ts_ms":4,"msg":{"id":"batch","creator_id":"creator","rfq_ids":["rfq"],"deleted_ts":"2024-12-01T10:05:00Z"}}"#;
    match WsMessageRef::from_bytes(batch).unwrap() {
        WsMessageRef::Data(WsDataMessageRef::Communications {
            msg: WsCommunicationsRef::RfqBatchDeleted(msg),
            ..
        }) => {
            assert_borrowed_from(batch, &msg.id);
            assert_borrowed_from(batch, &msg.rfq_ids[0]);
        }
        other => panic!("expected RFQ batch deletion, got {other:?}"),
    }
}

#[test]
fn malformed_published_events_are_errors_not_unknown_messages() {
    for frame in [
        br#"{"type":"pyth_value","sid":1,"msg":{}}"#.as_slice(),
        br#"{"type":"rfq_batch_deleted","sid":1,"msg":{}}"#.as_slice(),
    ] {
        assert!(WsMessageV2::from_bytes(frame).is_err());
        assert!(WsMessageRef::from_bytes(frame).is_err());
    }
}

#[test]
fn escaped_control_filter_strings_remain_decodable() {
    let frame = br#"{"type":"ok","msg":{"underlying_tickers":["Metal.\u0058AU/USD"]}}"#;
    match WsMessageRef::from_bytes(frame).unwrap() {
        WsMessageRef::Ok { msg: Some(msg), .. } => {
            let value = &msg.underlying_tickers.unwrap()[0];
            assert!(matches!(value, std::borrow::Cow::Owned(_)));
            assert_eq!(value, "Metal.XAU/USD");
        }
        other => panic!("expected filters, got {other:?}"),
    }
}

/// Runs one frame through the four decode paths (tagged owned, tagged
/// borrowed, envelope owned, envelope borrowed) and returns the owned results.
fn decode_all_paths(frame: &str) -> [WsMessageV2; 4] {
    let owned_env: WsEnvelope = serde_json::from_str(frame).unwrap();
    let borrowed_env: WsEnvelopeRef<'_> = serde_json::from_str(frame).unwrap();
    [
        WsMessageV2::from_bytes(frame.as_bytes()).unwrap(),
        WsMessageRef::from_bytes(frame.as_bytes())
            .unwrap()
            .into_owned()
            .unwrap(),
        owned_env.into_message().unwrap(),
        borrowed_env.into_message().unwrap().into_owned().unwrap(),
    ]
}

// Frames are the published AsyncAPI examples where the spec has one; the
// eBattle frames are built from the payload schemas (the spec has no example).

#[test]
fn event_finalized_dispatches_in_all_decode_paths() {
    use kalshi_fast::WsDataMessageV2;

    let frame = r#"{"type":"event_finalized","sending_ts_ms":1669149841234,"sid":5,"seq":11,"msg":{"event_ticker":"KXBTCD-26MAY2018","finalized_ts":1669149841}}"#;
    for message in decode_all_paths(frame) {
        assert_eq!(message.subscription_id(), Some(5));
        assert_eq!(message.sequence(), Some(11));
        assert_eq!(message.sending_ts_ms(), Some(1669149841234));
        match message {
            WsMessageV2::Data(WsDataMessageV2::EventFinalized { msg, .. }) => {
                assert_eq!(msg.event_ticker, "KXBTCD-26MAY2018");
                assert_eq!(msg.finalized_ts, 1669149841);
            }
            other => panic!("expected event_finalized, got {other:?}"),
        }
    }
    for missing in [
        r#"{"type":"event_finalized","sid":5,"seq":11,"msg":{"event_ticker":"E"}}"#,
        r#"{"type":"event_finalized","sid":5,"seq":11,"msg":{"finalized_ts":1}}"#,
    ] {
        assert!(WsMessageV2::from_bytes(missing.as_bytes()).is_err());
        assert!(WsMessageRef::from_bytes(missing.as_bytes()).is_err());
    }
}

#[test]
fn milestone_updated_carries_the_full_rest_milestone() {
    use kalshi_fast::{WsDataMessageRef, WsDataMessageV2};

    let frame = r#"{"type":"milestone_updated","sending_ts_ms":1796140552692,"sid":5,"seq":11,"msg":{"milestone_id":"39e357c5-c153-5faf-89a2-59d1bb1edd72","last_updated_ts_us":1796140552100001,"milestone":{"id":"39e357c5-c153-5faf-89a2-59d1bb1edd72","category":"Sports","type":"football_game","start_date":"2026-12-05T18:00:00Z","related_event_tickers":["KXNCAAFGAME-26DEC05TTUTAH"],"primary_event_tickers":["KXNCAAFGAME-26DEC05TTUTAH"],"title":"Texas Tech at Utah","notification_message":"Game starts soon","details":{"home_team_id":"721c6368-9a6a-47f1-8fdb-302f25594b6e","away_team_id":"8c2bb3a9-6c76-47f6-8ccb-eef514f2d166"},"source_ids":{},"last_updated_ts":"2026-12-01T15:55:52.100001Z"}}}"#;
    for message in decode_all_paths(frame) {
        assert_eq!(message.subscription_id(), Some(5));
        assert_eq!(message.sequence(), Some(11));
        match message {
            WsMessageV2::Data(WsDataMessageV2::MilestoneUpdated { msg, .. }) => {
                assert_eq!(msg.milestone_id, "39e357c5-c153-5faf-89a2-59d1bb1edd72");
                assert_eq!(msg.last_updated_ts_us, 1796140552100001);
                let milestone = msg.milestone;
                assert_eq!(milestone.id.as_deref(), Some(msg.milestone_id.as_str()));
                assert_eq!(milestone.milestone_type.as_deref(), Some("football_game"));
                assert_eq!(milestone.title.as_deref(), Some("Texas Tech at Utah"));
                assert_eq!(
                    milestone.primary_event_tickers,
                    ["KXNCAAFGAME-26DEC05TTUTAH"]
                );
                assert_eq!(
                    milestone.details.unwrap()["home_team_id"],
                    "721c6368-9a6a-47f1-8fdb-302f25594b6e"
                );
                assert!(milestone.source_ids.unwrap().is_empty());
                assert_eq!(
                    milestone.last_updated_ts.as_deref(),
                    Some("2026-12-01T15:55:52.100001Z")
                );
            }
            other => panic!("expected milestone_updated, got {other:?}"),
        }
    }
    match WsMessageRef::from_bytes(frame.as_bytes()).unwrap() {
        WsMessageRef::Data(WsDataMessageRef::MilestoneUpdated { msg, .. }) => {
            assert_borrowed_from(frame.as_bytes(), &msg.milestone_id);
        }
        other => panic!("expected milestone_updated, got {other:?}"),
    }
    // `milestone` is required.
    let missing = br#"{"type":"milestone_updated","sid":5,"seq":11,"msg":{"milestone_id":"m","last_updated_ts_us":1}}"#;
    assert!(WsMessageV2::from_bytes(missing).is_err());
    assert!(WsMessageRef::from_bytes(missing).is_err());
}

#[test]
fn cover_market_lifecycle_dispatches_in_all_decode_paths() {
    use kalshi_fast::{WsChannelV2, WsDataMessageRef, WsDataMessageV2, WsMarketLifecycleEventType};

    let determined = r#"{"type":"cover_market_lifecycle","sending_ts_ms":1669149841234,"sid":16,"seq":4,"msg":{"market_ticker":"KXRFQRAINHOURS-35242N101831W-26DEC0106Z-12H-G0","determination_ts":1796155200,"result":"no","settlement_value":"0.0000","event_type":"determined"}}"#;
    for message in decode_all_paths(determined) {
        assert_eq!(message.subscription_id(), Some(16));
        assert_eq!(message.sequence(), Some(4));
        match message {
            WsMessageV2::Data(WsDataMessageV2::CoverMarketLifecycle { msg, .. }) => {
                assert_eq!(
                    msg.market_ticker,
                    "KXRFQRAINHOURS-35242N101831W-26DEC0106Z-12H-G0"
                );
                assert_eq!(msg.event_type, WsMarketLifecycleEventType::Determined);
                assert_eq!(msg.determination_ts, Some(1796155200));
                assert_eq!(msg.result.as_deref(), Some("no"));
                assert_eq!(msg.settlement_value.as_deref(), Some("0.0000"));
                assert!(msg.additional_metadata.is_none());
                assert!(msg.extra.is_empty());
            }
            other => panic!("expected cover_market_lifecycle, got {other:?}"),
        }
    }
    match WsMessageRef::from_bytes(determined.as_bytes()).unwrap() {
        WsMessageRef::Data(WsDataMessageRef::CoverMarketLifecycle { msg, .. }) => {
            assert_borrowed_from(determined.as_bytes(), &msg.market_ticker);
            assert_borrowed_from(determined.as_bytes(), msg.result.as_ref().unwrap());
        }
        other => panic!("expected cover_market_lifecycle, got {other:?}"),
    }

    // A `created` message has schedule, shard and price structure but no
    // `additional_metadata`.
    let created = r#"{"type":"cover_market_lifecycle","sid":16,"seq":1,"msg":{"market_ticker":"KXRFQ-A","event_type":"created","exchange_index":0,"open_ts":1,"close_ts":2,"price_level_structure":"linear_cent"}}"#;
    for message in decode_all_paths(created) {
        match message {
            WsMessageV2::Data(WsDataMessageV2::CoverMarketLifecycle { msg, .. }) => {
                assert_eq!(msg.event_type, WsMarketLifecycleEventType::Created);
                assert_eq!(msg.exchange_index, Some(0));
                assert_eq!((msg.open_ts, msg.close_ts), (Some(1), Some(2)));
                assert_eq!(msg.price_level_structure.as_deref(), Some("linear_cent"));
                assert!(msg.additional_metadata.is_none());
            }
            other => panic!("expected cover_market_lifecycle, got {other:?}"),
        }
    }

    let ack =
        br#"{"type":"subscribed","id":1,"msg":{"channel":"cover_market_lifecycle","sid":16}}"#;
    assert!(matches!(
        WsMessageV2::from_bytes(ack).unwrap(),
        WsMessageV2::Subscribed {
            sid: Some(16),
            channel: Some(WsChannelV2::CoverMarketLifecycle),
            ..
        }
    ));
}

#[test]
fn ebattle_scores_and_matchlist_dispatch_in_all_decode_paths() {
    use kalshi_fast::{WsChannelV2, WsDataMessageRef, WsDataMessageV2};

    let scores = r#"{"type":"ebattle_scores","sid":21,"seq":3,"sending_ts_ms":1234,"msg":{"event_id":"evt-1","match_id":"39e357c5-c153-5faf-89a2-59d1bb1edd72","received_at":1796140552692,"data":"{\"game\":\"esoccer\",\"status\":\"live\",\"home_score\":1,\"away_score\":0,\"live_data_delayed\":false}"}}"#;
    for message in decode_all_paths(scores) {
        assert_eq!(message.subscription_id(), Some(21));
        assert_eq!(message.sequence(), Some(3));
        assert_eq!(message.sending_ts_ms(), Some(1234));
        match message {
            WsMessageV2::Data(WsDataMessageV2::EbattleScores { msg, .. }) => {
                assert_eq!(msg.event_id, "evt-1");
                assert_eq!(msg.match_id, "39e357c5-c153-5faf-89a2-59d1bb1edd72");
                assert_eq!(msg.received_at, 1796140552692);
                let state: Value = serde_json::from_str(&msg.data).unwrap();
                assert_eq!(state["game"], "esoccer");
                assert_eq!(state["home_score"], 1);
                assert_eq!(state["live_data_delayed"], false);
            }
            other => panic!("expected ebattle_scores, got {other:?}"),
        }
    }
    match WsMessageRef::from_bytes(scores.as_bytes()).unwrap() {
        WsMessageRef::Data(WsDataMessageRef::EbattleScores { msg, .. }) => {
            assert_borrowed_from(scores.as_bytes(), &msg.event_id);
            assert_borrowed_from(scores.as_bytes(), &msg.match_id);
        }
        other => panic!("expected ebattle_scores, got {other:?}"),
    }

    let matchlist =
        r#"{"type":"ebattle_scores_matchlist","sid":21,"seq":4,"msg":{"match_ids":["m-1","m-2"]}}"#;
    for message in decode_all_paths(matchlist) {
        assert_eq!(message.sequence(), Some(4));
        match message {
            WsMessageV2::Data(WsDataMessageV2::EbattleScoresMatchlist { msg, .. }) => {
                assert_eq!(msg.match_ids, ["m-1", "m-2"]);
            }
            other => panic!("expected ebattle_scores_matchlist, got {other:?}"),
        }
    }
    match WsMessageRef::from_bytes(matchlist.as_bytes()).unwrap() {
        WsMessageRef::Data(WsDataMessageRef::EbattleScoresMatchlist { msg, .. }) => {
            assert_borrowed_from(matchlist.as_bytes(), &msg.match_ids[1]);
        }
        other => panic!("expected ebattle_scores_matchlist, got {other:?}"),
    }

    for malformed in [
        br#"{"type":"ebattle_scores","sid":1,"seq":1,"msg":{"event_id":"e","match_id":"m","received_at":1}}"#.as_slice(),
        br#"{"type":"ebattle_scores_matchlist","sid":1,"seq":1,"msg":{}}"#.as_slice(),
    ] {
        assert!(WsMessageV2::from_bytes(malformed).is_err());
        assert!(WsMessageRef::from_bytes(malformed).is_err());
    }

    // `ok` after subscribe_matches / unsubscribe_matches reports the filter.
    let ok = br#"{"type":"ok","id":2,"sid":21,"seq":5,"msg":{"match_ids":["all"]}}"#;
    let borrowed = WsMessageRef::from_bytes(ok).unwrap();
    match &borrowed {
        WsMessageRef::Ok { msg: Some(msg), .. } => {
            assert_borrowed_from(ok, &msg.match_ids.as_ref().unwrap()[0]);
            assert!(msg.index_ids.is_none() && msg.underlying_tickers.is_none());
        }
        other => panic!("expected match filter acknowledgement, got {other:?}"),
    }
    for message in [
        borrowed.into_owned().unwrap(),
        WsMessageV2::from_bytes(ok).unwrap(),
    ] {
        match message {
            WsMessageV2::Ok {
                id,
                sid,
                seq,
                msg: Some(msg),
                ..
            } => {
                assert_eq!((id, sid, seq), (Some(2), Some(21), Some(5)));
                assert_eq!(msg.match_ids.unwrap(), ["all"]);
                assert!(msg.market_tickers.is_none());
            }
            other => panic!("expected owned match filter acknowledgement, got {other:?}"),
        }
    }

    let ack = br#"{"type":"subscribed","id":1,"msg":{"channel":"ebattle_scores","sid":21}}"#;
    assert!(matches!(
        WsMessageRef::from_bytes(ack).unwrap(),
        WsMessageRef::Subscribed {
            sid: Some(21),
            channel: Some(WsChannelV2::EbattleScores),
            ..
        }
    ));
}

#[test]
fn rfq_created_frames_surface_allowed_leg_misses() {
    use kalshi_fast::{WsCommunications, WsDataMessageV2};

    let rfq = |extra: &str| {
        format!(
            r#"{{"type":"rfq_created","sending_ts_ms":1669149841234,"sid":15,"seq":11,"msg":{{"id":"rfq_456","creator_id":"43fc3733603f4830a8c3b2986011a5f78d67b03b473dbfd3a3847abd85b63a51","market_ticker":"KXMVE-24DEC-COMBO","event_ticker":"KXMVE-24DEC-EVENT","target_cost_dollars":"100.0000","created_ts":"2024-12-01T10:00:00Z","mve_collection_ticker":"KXMVE-24DEC"{extra},"mve_selected_legs":[{{"event_ticker":"KXEVENTA-24DEC","market_ticker":"KXEVENTA-24DEC-YES","side":"yes","yes_settlement_value_dollars":"1.0000"}},{{"event_ticker":"KXEVENTB-24DEC","market_ticker":"KXEVENTB-24DEC-YES","side":"no"}}]}}}}"#
        )
    };
    let batch = |extra: &str| {
        format!(
            r#"{{"type":"rfq_batch_created","sending_ts_ms":1669149841234,"sid":15,"seq":16,"msg":{{"id":"rfq_batch_123","creator_id":"43fc3733603f4830a8c3b2986011a5f78d67b03b473dbfd3a3847abd85b63a51","created_ts":"2024-12-01T10:00:00Z"{extra},"legs":[{{"event_ticker":"KXEVENTA-24DEC","market_ticker":"KXEVENTA-24DEC-YES","side":"yes"}},{{"event_ticker":"KXEVENTB-24DEC","market_ticker":"KXEVENTB-24DEC-YES","side":"yes"}}],"rfqs":[{{"id":"rfq_456","market_ticker":"KXMVE-24DEC-COMBO-AB","event_ticker":"KXMVE-24DEC-EVENT-AB","target_cost_dollars":"5.0000","mve_collection_ticker":"KXMVE-24DEC","leg_indices":[0,1]}}]}}}}"#
        )
    };
    // Published value, a relaxed combo, and the "rule could not be read" case
    // (omitted), which must stay distinguishable from a standard combo.
    for (extra, expected) in [
        (r#","allowed_leg_misses":0"#, Some(0)),
        (r#","allowed_leg_misses":2"#, Some(2)),
        ("", None),
    ] {
        for message in decode_all_paths(&rfq(extra)) {
            match message {
                WsMessageV2::Data(WsDataMessageV2::Communications {
                    msg: WsCommunications::RfqCreated(msg),
                    ..
                }) => {
                    assert_eq!(msg.allowed_leg_misses, expected);
                    assert_eq!(msg.mve_collection_ticker.as_deref(), Some("KXMVE-24DEC"));
                    assert_eq!(msg.mve_selected_legs.unwrap().len(), 2);
                }
                other => panic!("expected rfq_created, got {other:?}"),
            }
        }
        for message in decode_all_paths(&batch(extra)) {
            match message {
                WsMessageV2::Data(WsDataMessageV2::Communications {
                    msg: WsCommunications::RfqBatchCreated(msg),
                    ..
                }) => {
                    assert_eq!(msg.allowed_leg_misses, expected);
                    assert_eq!(msg.legs.len(), 2);
                    assert_eq!(msg.rfqs[0].leg_indices, [0, 1]);
                }
                other => panic!("expected rfq_batch_created, got {other:?}"),
            }
        }
    }
    // The schema sets `minimum: 0`.
    assert!(WsMessageV2::from_bytes(rfq(r#","allowed_leg_misses":-1"#).as_bytes()).is_err());
    assert!(WsMessageRef::from_bytes(batch(r#","allowed_leg_misses":-1"#).as_bytes()).is_err());
}
