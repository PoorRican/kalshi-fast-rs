//! Offline replay of the AsyncAPI examples for the channels and messages added
//! in the December 2026 refresh: `cover_market_lifecycle`, `ebattle_scores`,
//! `milestone_updated`, `event_finalized` and RFQ `allowed_leg_misses`.

use kalshi_fast::{
    WsChannelV2, WsCommunications, WsCommunicationsRef, WsDataMessageRef, WsDataMessageV2,
    WsEnvelope, WsEnvelopeRef, WsMarketLifecycleEventType, WsMessageRef, WsMessageV2,
    WsSubscriptionParamsV2, WsUpdateAction, WsUpdateSubscriptionParamsV2,
};

/// Decode one frame through the tagged, envelope, owned and borrowed paths.
fn all_paths(frame: &str) -> [WsMessageV2; 4] {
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

fn assert_borrowed_from(bytes: &[u8], value: &str) {
    let start = bytes.as_ptr() as usize;
    let ptr = value.as_ptr() as usize;
    assert!(ptr >= start && ptr + value.len() <= start + bytes.len());
}

#[test]
fn cover_market_lifecycle_example_decodes_in_all_paths() {
    let frame = r#"{"type":"cover_market_lifecycle","sending_ts_ms":1669149841234,"sid":16,"seq":4,"msg":{"market_ticker":"KXRFQRAINHOURS-35242N101831W-26DEC0106Z-12H-G0","determination_ts":1796155200,"result":"no","settlement_value":"0.0000","event_type":"determined"}}"#;
    for message in all_paths(frame) {
        assert_eq!(message.subscription_id(), Some(16));
        assert_eq!(message.sequence(), Some(4));
        assert_eq!(message.sending_ts_ms(), Some(1669149841234));
        let WsMessageV2::Data(WsDataMessageV2::CoverMarketLifecycle { msg, .. }) = message else {
            panic!("expected cover market lifecycle");
        };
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

    // A `created` cover market carries schedule, shard and price structure only.
    let created = r#"{"type":"cover_market_lifecycle","sid":16,"seq":1,"msg":{"market_ticker":"KXRFQRAINHOURS-X","event_type":"created","exchange_index":0,"open_ts":1,"close_ts":2,"price_level_structure":"linear_cent"}}"#;
    for message in all_paths(created) {
        let WsMessageV2::Data(WsDataMessageV2::CoverMarketLifecycle { msg, .. }) = message else {
            panic!("expected cover market lifecycle");
        };
        assert_eq!(msg.event_type, WsMarketLifecycleEventType::Created);
        assert_eq!(msg.exchange_index, Some(0));
        assert_eq!(msg.price_level_structure.as_deref(), Some("linear_cent"));
        assert!(msg.additional_metadata.is_none());
    }
}

#[test]
fn milestone_updated_example_carries_full_milestone() {
    let frame = r#"{"type":"milestone_updated","sending_ts_ms":1796140552692,"sid":5,"seq":11,"msg":{"milestone_id":"39e357c5-c153-5faf-89a2-59d1bb1edd72","last_updated_ts_us":1796140552100001,"milestone":{"id":"39e357c5-c153-5faf-89a2-59d1bb1edd72","category":"Sports","type":"football_game","start_date":"2026-12-05T18:00:00Z","related_event_tickers":["KXNCAAFGAME-26DEC05TTUTAH"],"primary_event_tickers":["KXNCAAFGAME-26DEC05TTUTAH"],"title":"Texas Tech at Utah","notification_message":"Game starts soon","details":{"home_team_id":"721c6368-9a6a-47f1-8fdb-302f25594b6e","away_team_id":"8c2bb3a9-6c76-47f6-8ccb-eef514f2d166"},"source_ids":{},"last_updated_ts":"2026-12-01T15:55:52.100001Z"}}}"#;
    for message in all_paths(frame) {
        assert_eq!(message.sequence(), Some(11));
        let WsMessageV2::Data(WsDataMessageV2::MilestoneUpdated { msg, .. }) = message else {
            panic!("expected milestone update");
        };
        assert_eq!(msg.milestone_id, "39e357c5-c153-5faf-89a2-59d1bb1edd72");
        assert_eq!(msg.last_updated_ts_us, 1796140552100001);
        let milestone = msg.milestone;
        assert_eq!(milestone.id.as_deref(), Some(msg.milestone_id.as_str()));
        assert_eq!(milestone.category.as_deref(), Some("Sports"));
        assert_eq!(milestone.milestone_type.as_deref(), Some("football_game"));
        assert_eq!(
            milestone.start_date.as_deref(),
            Some("2026-12-05T18:00:00Z")
        );
        assert_eq!(
            milestone.related_event_tickers,
            ["KXNCAAFGAME-26DEC05TTUTAH"]
        );
        assert_eq!(
            milestone.primary_event_tickers,
            ["KXNCAAFGAME-26DEC05TTUTAH"]
        );
        assert_eq!(milestone.title.as_deref(), Some("Texas Tech at Utah"));
        assert_eq!(
            milestone.notification_message.as_deref(),
            Some("Game starts soon")
        );
        assert_eq!(
            milestone.details.unwrap()["home_team_id"],
            "721c6368-9a6a-47f1-8fdb-302f25594b6e"
        );
        assert_eq!(
            milestone.last_updated_ts.as_deref(),
            Some("2026-12-01T15:55:52.100001Z")
        );
        assert!(milestone.extra.is_empty());
    }
}

#[test]
fn event_finalized_example_decodes_in_all_paths() {
    let frame = r#"{"type":"event_finalized","sending_ts_ms":1669149841234,"sid":5,"seq":11,"msg":{"event_ticker":"KXBTCD-26MAY2018","finalized_ts":1669149841}}"#;
    for message in all_paths(frame) {
        assert_eq!(message.subscription_id(), Some(5));
        let WsMessageV2::Data(WsDataMessageV2::EventFinalized { msg, .. }) = message else {
            panic!("expected event finalized");
        };
        assert_eq!(msg.event_ticker, "KXBTCD-26MAY2018");
        assert_eq!(msg.finalized_ts, 1669149841);
    }
}

#[test]
fn ebattle_scores_and_matchlist_decode_in_all_paths() {
    let scores = r#"{"type":"ebattle_scores","sid":9,"seq":3,"sending_ts_ms":7,"msg":{"event_id":"ev-1","match_id":"39e357c5-c153-5faf-89a2-59d1bb1edd72","received_at":1796140552692,"data":"{\"game\":\"esoccer\",\"status\":\"live\",\"home_score\":1,\"live_data_delayed\":false}"}}"#;
    for message in all_paths(scores) {
        assert_eq!(message.sending_ts_ms(), Some(7));
        let WsMessageV2::Data(WsDataMessageV2::EbattleScores { msg, .. }) = message else {
            panic!("expected ebattle scores");
        };
        assert_eq!(msg.event_id, "ev-1");
        assert_eq!(msg.match_id, "39e357c5-c153-5faf-89a2-59d1bb1edd72");
        assert_eq!(msg.received_at, 1796140552692);
        let state: serde_json::Value = serde_json::from_str(&msg.data).unwrap();
        assert_eq!(state["home_score"], 1);
        assert_eq!(state["live_data_delayed"], false);
    }

    let list = r#"{"type":"ebattle_scores_matchlist","id":4,"sid":9,"seq":4,"msg":{"match_ids":["m-1","m-2"]}}"#;
    for message in all_paths(list) {
        let WsMessageV2::Data(WsDataMessageV2::EbattleScoresMatchlist { msg, .. }) = message else {
            panic!("expected ebattle matchlist");
        };
        assert_eq!(msg.match_ids, ["m-1", "m-2"]);
    }

    let unescaped = br#"{"type":"ebattle_scores","sid":9,"seq":3,"msg":{"event_id":"ev-1","match_id":"m-1","received_at":1,"data":"{}"}}"#;
    match WsMessageRef::from_bytes(unescaped).unwrap() {
        WsMessageRef::Data(WsDataMessageRef::EbattleScores { msg, .. }) => {
            assert_borrowed_from(unescaped, &msg.event_id);
            assert_borrowed_from(unescaped, &msg.match_id);
            assert_borrowed_from(unescaped, &msg.data);
        }
        other => panic!("expected ebattle scores, got {other:?}"),
    }
    let list = list.as_bytes();
    match WsMessageRef::from_bytes(list).unwrap() {
        WsMessageRef::Data(WsDataMessageRef::EbattleScoresMatchlist { msg, .. }) => {
            assert_borrowed_from(list, &msg.match_ids[1]);
        }
        other => panic!("expected ebattle matchlist, got {other:?}"),
    }
}

#[test]
fn malformed_new_events_are_errors_not_unknown_messages() {
    for frame in [
        r#"{"type":"cover_market_lifecycle","sid":1,"msg":{"market_ticker":"KXRFQ-X"}}"#,
        r#"{"type":"milestone_updated","sid":1,"msg":{"milestone_id":"m","milestone":{}}}"#,
        r#"{"type":"milestone_updated","sid":1,"msg":{"milestone_id":"m","last_updated_ts_us":1}}"#,
        r#"{"type":"event_finalized","sid":1,"msg":{"event_ticker":"E"}}"#,
        r#"{"type":"ebattle_scores","sid":1,"msg":{"event_id":"e","match_id":"m","received_at":1}}"#,
        r#"{"type":"ebattle_scores_matchlist","sid":1,"msg":{}}"#,
    ] {
        assert!(
            WsMessageV2::from_bytes(frame.as_bytes()).is_err(),
            "{frame}"
        );
        assert!(
            WsMessageRef::from_bytes(frame.as_bytes()).is_err(),
            "{frame}"
        );
    }
}

#[test]
fn subscribed_and_ok_frames_cover_the_new_channels() {
    for (name, channel) in [
        ("cover_market_lifecycle", WsChannelV2::CoverMarketLifecycle),
        ("ebattle_scores", WsChannelV2::EbattleScores),
    ] {
        let ack = format!(
            r#"{{"type":"subscribed","id":1,"sid":7,"seq":1,"msg":{{"channel":"{name}","sid":7}}}}"#
        );
        assert!(matches!(
            WsMessageV2::from_bytes(ack.as_bytes()).unwrap(),
            WsMessageV2::Subscribed { channel: Some(value), sid: Some(7), .. } if value == channel
        ));
        assert!(matches!(
            WsMessageRef::from_bytes(ack.as_bytes()).unwrap(),
            WsMessageRef::Subscribed { channel: Some(value), .. } if value == channel
        ));
    }

    let ok = br#"{"type":"ok","id":2,"sid":7,"seq":2,"msg":{"match_ids":["all"]}}"#;
    match WsMessageV2::from_bytes(ok).unwrap() {
        WsMessageV2::Ok { msg: Some(msg), .. } => {
            assert_eq!(msg.match_ids.unwrap(), ["all"]);
            assert!(msg.market_tickers.is_none() && msg.index_ids.is_none());
        }
        other => panic!("expected ok, got {other:?}"),
    }
    match WsMessageRef::from_bytes(ok).unwrap() {
        WsMessageRef::Ok { msg: Some(msg), .. } => {
            let ids = msg.match_ids.as_ref().unwrap();
            assert_borrowed_from(ok, &ids[0]);
            assert_eq!(msg.into_owned().match_ids.unwrap(), ["all"]);
        }
        other => panic!("expected ok, got {other:?}"),
    }
}

#[test]
fn ebattle_commands_serialize_as_published() {
    let subscribe = WsSubscriptionParamsV2 {
        channels: vec![
            WsChannelV2::EbattleScores,
            WsChannelV2::CoverMarketLifecycle,
        ],
        ..Default::default()
    };
    assert_eq!(
        serde_json::to_value(&subscribe).unwrap(),
        serde_json::json!({"channels":["ebattle_scores","cover_market_lifecycle"]})
    );

    let update: WsUpdateSubscriptionParamsV2 = serde_json::from_value(
        serde_json::json!({"sid":1,"action":"subscribe_matches","match_ids":["all"]}),
    )
    .unwrap();
    assert_eq!(update.action, WsUpdateAction::SubscribeMatches);
    assert_eq!(
        serde_json::to_value(&update).unwrap(),
        serde_json::json!({"sid":1,"action":"subscribe_matches","match_ids":["all"]})
    );
    for (action, wire) in [
        (WsUpdateAction::UnsubscribeMatches, "unsubscribe_matches"),
        (WsUpdateAction::Matchlist, "matchlist"),
    ] {
        assert_eq!(serde_json::to_value(action).unwrap(), wire);
        assert!(action.is_match_action());
    }
    assert!(!WsUpdateAction::AddMarkets.is_match_action());
}

#[test]
fn rfq_allowed_leg_misses_is_optional_and_never_defaulted() {
    let mve = r#"{"type":"rfq_created","sending_ts_ms":1669149841234,"sid":15,"seq":11,"msg":{"id":"rfq_456","creator_id":"43fc3733603f4830a8c3b2986011a5f78d67b03b473dbfd3a3847abd85b63a51","market_ticker":"KXMVE-24DEC-COMBO","event_ticker":"KXMVE-24DEC-EVENT","target_cost_dollars":"100.0000","created_ts":"2024-12-01T10:00:00Z","mve_collection_ticker":"KXMVE-24DEC","allowed_leg_misses":0,"mve_selected_legs":[{"event_ticker":"KXEVENTA-24DEC","market_ticker":"KXEVENTA-24DEC-YES","side":"yes","yes_settlement_value_dollars":"1.0000"},{"event_ticker":"KXEVENTB-24DEC","market_ticker":"KXEVENTB-24DEC-YES","side":"no"}]}}"#;
    for message in all_paths(mve) {
        let WsMessageV2::Data(WsDataMessageV2::Communications {
            msg: WsCommunications::RfqCreated(msg),
            ..
        }) = message
        else {
            panic!("expected rfq_created");
        };
        assert_eq!(msg.allowed_leg_misses, Some(0));
        assert_eq!(msg.mve_selected_legs.unwrap().len(), 2);
    }

    let single = r#"{"type":"rfq_created","sid":15,"seq":11,"msg":{"id":"rfq_123","creator_id":"c","market_ticker":"FED-23DEC-T3.00","event_ticker":"FED-23DEC","contracts_fp":"100.00","created_ts":"2024-12-01T10:00:00Z"}}"#;
    for message in all_paths(single) {
        let WsMessageV2::Data(WsDataMessageV2::Communications {
            msg: WsCommunications::RfqCreated(msg),
            ..
        }) = message
        else {
            panic!("expected rfq_created");
        };
        assert_eq!(msg.allowed_leg_misses, None);
    }

    let batch = r#"{"type":"rfq_batch_created","sending_ts_ms":1669149841234,"sid":15,"seq":16,"msg":{"id":"rfq_batch_123","creator_id":"43fc3733603f4830a8c3b2986011a5f78d67b03b473dbfd3a3847abd85b63a51","created_ts":"2024-12-01T10:00:00Z","allowed_leg_misses":2,"legs":[{"event_ticker":"KXEVENTA-24DEC","market_ticker":"KXEVENTA-24DEC-YES","side":"yes"},{"event_ticker":"KXEVENTB-24DEC","market_ticker":"KXEVENTB-24DEC-YES","side":"yes"},{"event_ticker":"KXEVENTC-24DEC","market_ticker":"KXEVENTC-24DEC-YES","side":"no"}],"rfqs":[{"id":"rfq_456","market_ticker":"KXMVE-24DEC-COMBO-AB","event_ticker":"KXMVE-24DEC-EVENT-AB","target_cost_dollars":"5.0000","mve_collection_ticker":"KXMVE-24DEC","leg_indices":[0,1]},{"id":"rfq_457","market_ticker":"KXMVE-24DEC-COMBO-AC","event_ticker":"KXMVE-24DEC-EVENT-AC","target_cost_dollars":"5.0000","mve_collection_ticker":"KXMVE-24DEC","leg_indices":[0,2]}]}}"#;
    for message in all_paths(batch) {
        let WsMessageV2::Data(WsDataMessageV2::Communications {
            msg: WsCommunications::RfqBatchCreated(msg),
            ..
        }) = message
        else {
            panic!("expected rfq_batch_created");
        };
        assert_eq!(msg.allowed_leg_misses, Some(2));
        assert_eq!((msg.legs.len(), msg.rfqs.len()), (3, 2));
    }
    match WsMessageRef::from_bytes(batch.as_bytes()).unwrap() {
        WsMessageRef::Data(WsDataMessageRef::Communications {
            msg: WsCommunicationsRef::RfqBatchCreated(msg),
            ..
        }) => assert_eq!(msg.allowed_leg_misses, Some(2)),
        other => panic!("expected rfq_batch_created, got {other:?}"),
    }

    let unreadable = r#"{"type":"rfq_batch_created","sid":15,"seq":16,"msg":{"id":"b","creator_id":"c","created_ts":"2024-12-01T10:00:00Z","legs":[],"rfqs":[]}}"#;
    for message in all_paths(unreadable) {
        let WsMessageV2::Data(WsDataMessageV2::Communications {
            msg: WsCommunications::RfqBatchCreated(msg),
            ..
        }) = message
        else {
            panic!("expected rfq_batch_created");
        };
        assert_eq!(msg.allowed_leg_misses, None);
    }
}

/// Since 2026-11-19 a snapshot for a market with no recorded change can carry
/// an empty `market_id` and `clock` 0; the first delta supplies the UUID.
#[test]
fn orderbook_snapshot_without_recorded_change_decodes() {
    let frame = r#"{"type":"orderbook_snapshot","sid":2,"seq":1,"msg":{"market_ticker":"NEW-MARKET","market_id":"","clock":0}}"#;
    for message in all_paths(frame) {
        let WsMessageV2::Data(WsDataMessageV2::OrderbookSnapshot { msg, .. }) = message else {
            panic!("expected orderbook snapshot");
        };
        assert_eq!(msg.market_ticker, "NEW-MARKET");
        assert_eq!(msg.market_id, "");
        assert_eq!(msg.clock, Some(0));
        assert!(msg.yes_dollars_fp.is_empty() && msg.no_dollars_fp.is_empty());
    }
}
