//! Offline replay of the `examples` published in Kalshi's AsyncAPI documents.
//!
//! `tests/fixtures/asyncapi_examples.jsonl`,
//! `tests/fixtures/asyncapi_command_examples.jsonl` and
//! `tests/fixtures/perps_asyncapi_examples.jsonl` are extracted verbatim from
//! the 2026-12-30 snapshots of `asyncapi.yaml` and `perps_asyncapi.yaml`.
//! Messages whose schema publishes no example (the eBattle feed, and the perps
//! trade/fill/order/orderbook payloads) are covered by frames built from the
//! schema's `required` set instead.

use kalshi_fast::margin::ws::message::{
    MarginDataMessage, MarginLastUpdateReason, MarginMarketLifecycleEventType, MarginMarketPreOpen,
    MarginSubaccountType,
};
use kalshi_fast::{
    MarginChannel, MarginSubscribeParams, WsChannelV2, WsCommunications, WsDataMessageRef,
    WsDataMessageV2, WsEnvelope, WsEnvelopeRef, WsMarketLifecycleEventType, WsMessageRef,
    WsMessageV2, WsMsgType, WsSubscriptionParamsV2, WsUnsubscribeParamsV2, WsUpdateAction,
    WsUpdateSubscriptionParamsV2,
};
use serde_json::Value;

struct Example {
    label: String,
    frame: Value,
    bytes: Vec<u8>,
}

fn examples(fixture: &'static str) -> Vec<Example> {
    fixture
        .lines()
        .filter(|line| !line.trim().is_empty())
        .map(|line| {
            let entry: Value = serde_json::from_str(line).expect("fixture line is JSON");
            let frame = entry["frame"].clone();
            Example {
                label: format!(
                    "{}/{}",
                    entry["message"].as_str().unwrap(),
                    entry["example"].as_str().unwrap()
                ),
                bytes: serde_json::to_vec(&frame).unwrap(),
                frame,
            }
        })
        .collect()
}

fn event_examples() -> Vec<Example> {
    examples(include_str!("fixtures/asyncapi_examples.jsonl"))
}

fn event_example(label: &str) -> Example {
    event_examples()
        .into_iter()
        .find(|example| example.label == label)
        .unwrap_or_else(|| panic!("missing published example {label}"))
}

fn perps_examples() -> Vec<Example> {
    examples(include_str!("fixtures/perps_asyncapi_examples.jsonl"))
}

/// The wire `type` a decoded message corresponds to.
fn decoded_kind(message: &WsMessageV2) -> &'static str {
    use WsDataMessageV2 as D;
    match message {
        WsMessageV2::Subscribed { .. } => "subscribed",
        WsMessageV2::Unsubscribed { .. } => "unsubscribed",
        WsMessageV2::Ok { .. } | WsMessageV2::ListSubscriptions { .. } => "ok",
        WsMessageV2::Error { .. } => "error",
        WsMessageV2::Unknown { .. } => "unknown",
        WsMessageV2::Data(data) => match data {
            D::Ticker { .. } => "ticker",
            D::Trade { .. } => "trade",
            D::OrderbookSnapshot { .. } => "orderbook_snapshot",
            D::OrderbookDelta { .. } => "orderbook_delta",
            D::Fill { .. } => "fill",
            D::MarketPosition { .. } => "market_position",
            D::MarketLifecycleV2 { .. } => "market_lifecycle_v2",
            D::MultivariateMarketLifecycle { .. } => "multivariate_market_lifecycle",
            D::CoverMarketLifecycle { .. } => "cover_market_lifecycle",
            D::EventLifecycle { .. } => "event_lifecycle",
            D::EventFeeUpdate { .. } => "event_fee_update",
            D::EventFinalized { .. } => "event_finalized",
            D::MilestoneUpdated { .. } => "milestone_updated",
            D::OrderGroupUpdates { .. } => "order_group_updates",
            D::UserOrder { .. } => "user_order",
            D::CfbenchmarksValue { .. } => "cfbenchmarks_value",
            D::CfbenchmarksValueIndexlist { .. } => "cfbenchmarks_value_indexlist",
            D::CfbenchmarksValue5hz { .. } => "cfbenchmarks_value_5hz",
            D::CfbenchmarksValue5hzIndexlist { .. } => "cfbenchmarks_value_5hz_indexlist",
            D::PythValue { .. } => "pyth_value",
            D::PythValueUnderlyingList { .. } => "pyth_value_underlying_list",
            D::EbattleScores { .. } => "ebattle_scores",
            D::EbattleScoresMatchlist { .. } => "ebattle_scores_matchlist",
            D::Communications { msg, .. } => match msg {
                WsCommunications::RfqCreated(_) => "rfq_created",
                WsCommunications::RfqDeleted(_) => "rfq_deleted",
                WsCommunications::QuoteCreated(_) => "quote_created",
                WsCommunications::QuoteAccepted(_) => "quote_accepted",
                WsCommunications::QuoteExecuted(_) => "quote_executed",
                WsCommunications::RfqBatchCreated(_) => "rfq_batch_created",
                WsCommunications::RfqBatchDeleted(_) => "rfq_batch_deleted",
                WsCommunications::BatchQuoteCreated(_) => "batch_quote_created",
                WsCommunications::RfqBatchBestQuotes(_) => "rfq_batch_best_quotes",
                WsCommunications::BatchQuoteAccepted(_) => "batch_quote_accepted",
                WsCommunications::RfqBatchExecuted(_) => "rfq_batch_executed",
                WsCommunications::BatchQuoteExecuted(_) => "batch_quote_executed",
            },
        },
    }
}

/// Decode one frame through all four paths and require they agree.
fn decode_all_paths(label: &str, bytes: &[u8]) -> WsMessageV2 {
    let owned =
        WsMessageV2::from_bytes(bytes).unwrap_or_else(|err| panic!("{label}: owned: {err}"));
    let borrowed =
        WsMessageRef::from_bytes(bytes).unwrap_or_else(|err| panic!("{label}: borrowed: {err}"));
    let envelope: WsEnvelope =
        serde_json::from_slice(bytes).unwrap_or_else(|err| panic!("{label}: envelope: {err}"));
    let envelope = envelope
        .into_message()
        .unwrap_or_else(|err| panic!("{label}: envelope message: {err}"));
    let envelope_ref: WsEnvelopeRef<'_> =
        serde_json::from_slice(bytes).unwrap_or_else(|err| panic!("{label}: envelope ref: {err}"));
    let envelope_ref = envelope_ref
        .into_message()
        .unwrap_or_else(|err| panic!("{label}: envelope ref message: {err}"));

    let kind = decoded_kind(&owned);
    for (path, other) in [
        ("borrowed", borrowed.into_owned().unwrap()),
        ("envelope", envelope),
        ("envelope ref", envelope_ref.into_owned().unwrap()),
    ] {
        assert_eq!(decoded_kind(&other), kind, "{label}: {path} path disagrees");
        assert_eq!(other.subscription_id(), owned.subscription_id(), "{label}");
        assert_eq!(other.sequence(), owned.sequence(), "{label}");
        assert_eq!(other.sending_ts_ms(), owned.sending_ts_ms(), "{label}");
    }
    owned
}

#[test]
fn every_published_event_contract_example_decodes_as_its_own_type() {
    let examples = event_examples();
    assert_eq!(examples.len(), 49, "fixture drifted from the snapshot");
    for example in &examples {
        let message = decode_all_paths(&example.label, &example.bytes);
        assert_eq!(
            decoded_kind(&message),
            example.frame["type"].as_str().unwrap(),
            "{}",
            example.label
        );
        // A `subscribed` acknowledgement carries its sid inside `msg`.
        let sid = example
            .frame
            .get("sid")
            .or_else(|| example.frame["msg"].get("sid"))
            .and_then(Value::as_u64);
        assert_eq!(message.subscription_id(), sid, "{}", example.label);
        assert_eq!(
            message.sequence(),
            example.frame.get("seq").and_then(Value::as_u64),
            "{}",
            example.label
        );
        assert_eq!(
            message.sending_ts_ms(),
            example.frame.get("sending_ts_ms").and_then(Value::as_i64),
            "{}",
            example.label
        );
    }
}

#[test]
fn published_event_finalized_and_milestone_updated_examples() {
    let example = event_example("eventFinalized/eventFinalized");
    match decode_all_paths(&example.label, &example.bytes) {
        WsMessageV2::Data(WsDataMessageV2::EventFinalized { sid, seq, msg, .. }) => {
            assert_eq!((sid, seq), (Some(5), Some(11)));
            assert_eq!(msg.event_ticker, "KXBTCD-26MAY2018");
            assert_eq!(msg.finalized_ts, 1669149841);
        }
        other => panic!("expected event_finalized, got {other:?}"),
    }
    match WsMessageRef::from_bytes(&example.bytes).unwrap() {
        WsMessageRef::Data(WsDataMessageRef::EventFinalized { msg, .. }) => {
            assert!(matches!(
                msg.event_ticker,
                std::borrow::Cow::Borrowed("KXBTCD-26MAY2018")
            ));
        }
        other => panic!("expected borrowed event_finalized, got {other:?}"),
    }

    let example = event_example("milestoneUpdated/correctedHomeAndAway");
    match decode_all_paths(&example.label, &example.bytes) {
        WsMessageV2::Data(WsDataMessageV2::MilestoneUpdated { msg, .. }) => {
            assert_eq!(msg.milestone_id, "39e357c5-c153-5faf-89a2-59d1bb1edd72");
            assert_eq!(msg.last_updated_ts_us, 1796140552100001);
            // The whole public milestone survives, including nested details.
            assert_eq!(
                Value::Object(msg.milestone),
                example.frame["msg"]["milestone"]
            );
        }
        other => panic!("expected milestone_updated, got {other:?}"),
    }

    // Both required fields are enforced rather than degraded to Unknown.
    for bad in [
        r#"{"type":"event_finalized","sid":5,"seq":11,"msg":{"event_ticker":"E"}}"#,
        r#"{"type":"milestone_updated","sid":5,"seq":11,"msg":{"milestone_id":"m","milestone":{}}}"#,
        r#"{"type":"milestone_updated","sid":5,"seq":11,"msg":{"milestone_id":"m","last_updated_ts_us":1}}"#,
    ] {
        assert!(WsMessageV2::from_bytes(bad.as_bytes()).is_err(), "{bad}");
        assert!(WsMessageRef::from_bytes(bad.as_bytes()).is_err(), "{bad}");
    }
}

#[test]
fn published_lifecycle_examples_keep_their_channel_and_fields() {
    let example = event_example("coverMarketLifecycle/coverMarketDetermined");
    match decode_all_paths(&example.label, &example.bytes) {
        WsMessageV2::Data(WsDataMessageV2::CoverMarketLifecycle { sid, msg, .. }) => {
            assert_eq!(sid, Some(16));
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

    let example = event_example("marketLifecycleV2/priceLevelStructureUpdated");
    match decode_all_paths(&example.label, &example.bytes) {
        WsMessageV2::Data(WsDataMessageV2::MarketLifecycleV2 { msg, .. }) => {
            assert_eq!(
                msg.event_type,
                WsMarketLifecycleEventType::PriceLevelStructureUpdated
            );
            assert_eq!(msg.price_level_structure.as_deref(), Some("deci_cent"));
            let ranges = msg.price_ranges.unwrap();
            assert_eq!(ranges[0].step, "0.0010");
            assert!(msg.extra.is_empty());
        }
        other => panic!("expected market_lifecycle_v2, got {other:?}"),
    }

    for label in [
        "marketMetadataUpdated/metadataUpdated",
        "marketMetadataUpdated/metadataUpdatedSubtitle",
    ] {
        let example = event_example(label);
        match decode_all_paths(&example.label, &example.bytes) {
            WsMessageV2::Data(WsDataMessageV2::MarketLifecycleV2 { msg, .. }) => {
                assert_eq!(msg.event_type, WsMarketLifecycleEventType::MetadataUpdated);
                assert!(msg.extra.is_empty(), "{label}: unmodelled {:?}", msg.extra);
            }
            other => panic!("expected metadata_updated, got {other:?}"),
        }
    }
}

#[test]
fn published_rfq_examples_carry_allowed_leg_misses() {
    let example = event_example("rfqCreated/mveRfqCreatedNotification");
    match decode_all_paths(&example.label, &example.bytes) {
        WsMessageV2::Data(WsDataMessageV2::Communications {
            msg: WsCommunications::RfqCreated(msg),
            ..
        }) => {
            assert_eq!(msg.allowed_leg_misses, Some(0));
            assert_eq!(msg.mve_selected_legs.unwrap().len(), 2);
        }
        other => panic!("expected rfq_created, got {other:?}"),
    }

    // A non-MVE RFQ omits the field; absence is not "standard combo".
    let example = event_example("rfqCreated/rfqCreatedNotification");
    match decode_all_paths(&example.label, &example.bytes) {
        WsMessageV2::Data(WsDataMessageV2::Communications {
            msg: WsCommunications::RfqCreated(msg),
            ..
        }) => assert_eq!(msg.allowed_leg_misses, None),
        other => panic!("expected rfq_created, got {other:?}"),
    }

    let example = event_example("rfqBatchCreated/rfqBatchCreatedNotification");
    match decode_all_paths(&example.label, &example.bytes) {
        WsMessageV2::Data(WsDataMessageV2::Communications {
            msg: WsCommunications::RfqBatchCreated(msg),
            ..
        }) => {
            assert_eq!(msg.allowed_leg_misses, Some(0));
            assert_eq!(msg.legs.len(), 3);
        }
        other => panic!("expected rfq_batch_created, got {other:?}"),
    }
    match WsMessageRef::from_bytes(&example.bytes).unwrap() {
        WsMessageRef::Data(WsDataMessageRef::Communications { msg, .. }) => match msg {
            kalshi_fast::WsCommunicationsRef::RfqBatchCreated(msg) => {
                assert_eq!(msg.allowed_leg_misses, Some(0))
            }
            other => panic!("expected borrowed rfq_batch_created, got {other:?}"),
        },
        other => panic!("expected borrowed communications, got {other:?}"),
    }

    let mut frame = example.frame.clone();
    frame["msg"]["allowed_leg_misses"] = Value::from(2);
    let bytes = serde_json::to_vec(&frame).unwrap();
    match decode_all_paths("rfq_batch_created with misses", &bytes) {
        WsMessageV2::Data(WsDataMessageV2::Communications {
            msg: WsCommunications::RfqBatchCreated(msg),
            ..
        }) => assert_eq!(msg.allowed_leg_misses, Some(2)),
        other => panic!("expected rfq_batch_created, got {other:?}"),
    }
}

#[test]
fn published_orderbook_snapshot_without_recorded_change_is_not_fabricated() {
    let example = event_example("orderbookSnapshot/marketWithNoRecordedChange");
    match decode_all_paths(&example.label, &example.bytes) {
        WsMessageV2::Data(WsDataMessageV2::OrderbookSnapshot { msg, .. }) => {
            assert_eq!(msg.market_ticker, "FED-23DEC-T3.25");
            assert_eq!(msg.market_id, "");
            assert_eq!(msg.clock, Some(0));
            assert!(msg.yes_dollars_fp.is_empty());
            assert!(msg.no_dollars_fp.is_empty());
        }
        other => panic!("expected orderbook_snapshot, got {other:?}"),
    }
    match WsMessageRef::from_bytes(&example.bytes).unwrap() {
        WsMessageRef::Data(WsDataMessageRef::OrderbookSnapshot { msg, .. }) => {
            assert_eq!(msg.market_id, "");
            assert_eq!(msg.clock, Some(0));
        }
        other => panic!("expected borrowed orderbook_snapshot, got {other:?}"),
    }
}

/// Spread-market snapshots include levels at zero and negative prices
/// (changelog 2026-12-31). Levels are opaque fixed-point strings, so the sign
/// must survive both decode paths untouched.
#[test]
fn spread_market_snapshot_keeps_zero_and_negative_price_levels() {
    let frame = br#"{"type":"orderbook_snapshot","sid":2,"seq":4,"msg":{"market_ticker":"KXSPREAD-A-B","market_id":"9b0f6b43-5b68-4f9f-9f02-9a2d1b8ac1a1","clock":7,"yes_dollars_fp":[["-0.2500","10.00"],["0.0000","5.00"],["0.1000","1.00"]],"no_dollars_fp":[["-0.0100","3.00"]]}}"#;
    match decode_all_paths("spread snapshot", frame) {
        WsMessageV2::Data(WsDataMessageV2::OrderbookSnapshot { msg, .. }) => {
            assert_eq!(
                msg.yes_dollars_fp,
                [
                    ("-0.2500".to_owned(), "10.00".to_owned()),
                    ("0.0000".to_owned(), "5.00".to_owned()),
                    ("0.1000".to_owned(), "1.00".to_owned()),
                ]
            );
            assert_eq!(
                msg.no_dollars_fp,
                [("-0.0100".to_owned(), "3.00".to_owned())]
            );
        }
        other => panic!("expected orderbook_snapshot, got {other:?}"),
    }
    match WsMessageRef::from_bytes(frame).unwrap() {
        WsMessageRef::Data(WsDataMessageRef::OrderbookSnapshot { msg, .. }) => {
            assert!(matches!(
                msg.yes_dollars_fp[0].0,
                std::borrow::Cow::Borrowed("-0.2500")
            ));
        }
        other => panic!("expected borrowed orderbook_snapshot, got {other:?}"),
    }

    let delta = br#"{"type":"orderbook_delta","sid":2,"seq":5,"msg":{"market_ticker":"KXSPREAD-A-B","market_id":"9b0f6b43-5b68-4f9f-9f02-9a2d1b8ac1a1","clock":8,"price_dollars":"-0.2500","delta_fp":"-10.00","side":"yes"}}"#;
    match decode_all_paths("spread delta", delta) {
        WsMessageV2::Data(WsDataMessageV2::OrderbookDelta { msg, .. }) => {
            assert_eq!(msg.price_dollars, "-0.2500");
        }
        other => panic!("expected orderbook_delta, got {other:?}"),
    }
}

/// The eBattle schemas publish no examples; these frames carry exactly each
/// schema's `required` set.
#[test]
fn ebattle_frames_decode_from_their_required_fields() {
    let scores = br#"{"type":"ebattle_scores","sid":9,"seq":3,"sending_ts_ms":1796140552692,"msg":{"event_id":"evt-1","match_id":"39e357c5-c153-5faf-89a2-59d1bb1edd72","received_at":1796140552600,"data":"{\"game\":\"esoccer\",\"status\":\"live\",\"home_score\":1,\"away_score\":0,\"live_data_delayed\":false}"}}"#;
    match decode_all_paths("ebattle_scores", scores) {
        WsMessageV2::Data(WsDataMessageV2::EbattleScores { sid, seq, msg, .. }) => {
            assert_eq!((sid, seq), (Some(9), Some(3)));
            assert_eq!(msg.event_id, "evt-1");
            assert_eq!(msg.match_id, "39e357c5-c153-5faf-89a2-59d1bb1edd72");
            assert_eq!(msg.received_at, 1796140552600);
            let data: Value = serde_json::from_str(&msg.data).unwrap();
            assert_eq!(data["home_score"], 1);
            assert_eq!(data["live_data_delayed"], false);
        }
        other => panic!("expected ebattle_scores, got {other:?}"),
    }
    match WsMessageRef::from_bytes(scores).unwrap() {
        WsMessageRef::Data(WsDataMessageRef::EbattleScores { msg, .. }) => {
            assert!(matches!(msg.event_id, std::borrow::Cow::Borrowed("evt-1")));
        }
        other => panic!("expected borrowed ebattle_scores, got {other:?}"),
    }
    for missing in ["event_id", "match_id", "received_at", "data"] {
        let mut frame: Value = serde_json::from_slice(scores).unwrap();
        frame["msg"].as_object_mut().unwrap().remove(missing);
        let bytes = serde_json::to_vec(&frame).unwrap();
        assert!(WsMessageV2::from_bytes(&bytes).is_err(), "{missing}");
        assert!(WsMessageRef::from_bytes(&bytes).is_err(), "{missing}");
    }

    let matchlist = br#"{"type":"ebattle_scores_matchlist","id":4,"sid":9,"seq":4,"msg":{"match_ids":["39e357c5-c153-5faf-89a2-59d1bb1edd72","m2"]}}"#;
    match decode_all_paths("ebattle_scores_matchlist", matchlist) {
        WsMessageV2::Data(WsDataMessageV2::EbattleScoresMatchlist { msg, .. }) => {
            assert_eq!(
                msg.match_ids,
                ["39e357c5-c153-5faf-89a2-59d1bb1edd72", "m2"]
            );
        }
        other => panic!("expected ebattle_scores_matchlist, got {other:?}"),
    }
    match WsMessageRef::from_bytes(matchlist).unwrap() {
        WsMessageRef::Data(WsDataMessageRef::EbattleScoresMatchlist { msg, .. }) => {
            assert!(matches!(msg.match_ids[1], std::borrow::Cow::Borrowed("m2")));
        }
        other => panic!("expected borrowed matchlist, got {other:?}"),
    }
    assert!(
        WsMessageV2::from_bytes(br#"{"type":"ebattle_scores_matchlist","sid":9,"seq":4,"msg":{}}"#)
            .is_err()
    );

    // subscribedMatchesResponse: an `ok` whose payload is the match filter.
    let ack = br#"{"type":"ok","id":2,"sid":9,"seq":2,"msg":{"match_ids":["all"]}}"#;
    match decode_all_paths("subscribed matches", ack) {
        WsMessageV2::Ok { id, sid, msg, .. } => {
            assert_eq!((id, sid), (Some(2), Some(9)));
            let msg = msg.unwrap();
            assert_eq!(msg.match_ids.unwrap(), ["all"]);
            assert!(msg.market_tickers.is_none());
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

    let subscribed = br#"{"id":1,"type":"subscribed","msg":{"channel":"ebattle_scores","sid":9}}"#;
    match decode_all_paths("subscribed ebattle", subscribed) {
        WsMessageV2::Subscribed { channel, sid, .. } => {
            assert_eq!(channel, Some(WsChannelV2::EbattleScores));
            assert_eq!(sid, Some(9));
        }
        other => panic!("expected subscribed, got {other:?}"),
    }
}

#[test]
fn new_message_type_strings_round_trip_and_unknown_types_still_fall_through() {
    for kind in [
        "cover_market_lifecycle",
        "event_finalized",
        "milestone_updated",
        "ebattle_scores",
        "ebattle_scores_matchlist",
    ] {
        let parsed: WsMsgType = serde_json::from_value(Value::from(kind)).unwrap();
        assert!(!matches!(parsed, WsMsgType::Unknown(_)), "{kind}");
        assert_eq!(parsed.as_str(), kind);
        assert_eq!(serde_json::to_value(&parsed).unwrap(), kind);
    }

    let frame = br#"{"type":"event_unfinalized","sid":5,"seq":12,"sending_ts_ms":7,"msg":{"event_ticker":"E"}}"#;
    match decode_all_paths("future type", frame) {
        WsMessageV2::Unknown {
            msg_type,
            sid,
            seq,
            raw,
            ..
        } => {
            assert_eq!(msg_type.as_str(), "event_unfinalized");
            assert_eq!((sid, seq), (Some(5), Some(12)));
            assert_eq!(raw.unwrap().get(), r#"{"event_ticker":"E"}"#);
        }
        other => panic!("expected unknown, got {other:?}"),
    }
}

/// Every published client command must be expressible with the crate's
/// parameter types and serialize back to exactly the published `params`.
#[test]
fn every_published_command_example_round_trips_through_param_types() {
    let commands = examples(include_str!("fixtures/asyncapi_command_examples.jsonl"));
    assert_eq!(commands.len(), 28, "fixture drifted from the snapshot");
    let mut seen = std::collections::BTreeSet::new();
    for command in &commands {
        let cmd = command.frame["cmd"].as_str().unwrap();
        seen.insert(cmd);
        let Some(params) = command.frame.get("params") else {
            assert_eq!(cmd, "list_subscriptions", "{}", command.label);
            continue;
        };
        let reserialized = match cmd {
            "subscribe" => serde_json::to_value(
                serde_json::from_value::<WsSubscriptionParamsV2>(params.clone())
                    .unwrap_or_else(|err| panic!("{}: {err}", command.label)),
            ),
            "unsubscribe" => serde_json::to_value(
                serde_json::from_value::<WsUnsubscribeParamsV2>(params.clone())
                    .unwrap_or_else(|err| panic!("{}: {err}", command.label)),
            ),
            "update_subscription" => serde_json::to_value(
                serde_json::from_value::<WsUpdateSubscriptionParamsV2>(params.clone())
                    .unwrap_or_else(|err| panic!("{}: {err}", command.label)),
            ),
            other => panic!("{}: unexpected command {other}", command.label),
        }
        .unwrap();
        assert_eq!(&reserialized, params, "{}", command.label);
    }
    assert_eq!(
        seen.into_iter().collect::<Vec<_>>(),
        [
            "list_subscriptions",
            "subscribe",
            "unsubscribe",
            "update_subscription"
        ]
    );
}

#[test]
fn ebattle_and_cover_commands_serialize_as_documented() {
    // The channel description's subscribe and subscribe_matches commands.
    let subscribe = WsSubscriptionParamsV2 {
        channels: vec![WsChannelV2::EbattleScores],
        ..Default::default()
    };
    assert_eq!(
        serde_json::to_value(&subscribe).unwrap(),
        serde_json::json!({"channels":["ebattle_scores"]})
    );
    let cover = WsSubscriptionParamsV2 {
        channels: vec![WsChannelV2::CoverMarketLifecycle],
        ..Default::default()
    };
    assert_eq!(
        serde_json::to_value(&cover).unwrap(),
        serde_json::json!({"channels":["cover_market_lifecycle"]})
    );

    let update: WsUpdateSubscriptionParamsV2 = serde_json::from_value(
        serde_json::json!({"sid":1,"action":"subscribe_matches","match_ids":["all"]}),
    )
    .unwrap();
    assert_eq!(update.action, WsUpdateAction::SubscribeMatches);
    assert!(update.action.is_match_action());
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
        assert!(!action.is_index_action() && !action.is_underlying_action());
    }
    assert!(!WsUpdateAction::AddMarkets.is_match_action());
}

// ---------------------------------------------------------------------------
// Margin / perps
// ---------------------------------------------------------------------------

fn margin(bytes: &[u8]) -> MarginDataMessage {
    MarginDataMessage::from_bytes(bytes).unwrap_or_else(|err| {
        panic!(
            "margin frame {}: {err}",
            std::str::from_utf8(bytes).unwrap()
        )
    })
}

#[test]
fn every_published_perps_example_decodes_as_its_own_type() {
    let examples = perps_examples();
    assert_eq!(examples.len(), 8, "fixture drifted from the snapshot");
    for example in &examples {
        let message = margin(&example.bytes);
        let (kind, sid, seq) = match &message {
            MarginDataMessage::MarketLifecycleV2(e) => ("market_lifecycle_v2", e.sid, e.seq),
            MarginDataMessage::IndicativeOpeningPrice(e) => {
                ("indicative_opening_price", e.sid, e.seq)
            }
            MarginDataMessage::Auction(e) => ("auction", e.sid, e.seq),
            MarginDataMessage::OrderGroupUpdates(e) => ("order_group_updates", e.sid, e.seq),
            MarginDataMessage::ExchangeStatus(e) => ("exchange_status", e.sid, e.seq),
            other => panic!("{}: unexpected {other:?}", example.label),
        };
        assert_eq!(kind, example.frame["type"], "{}", example.label);
        assert_eq!(
            Some(sid),
            example.frame["sid"].as_u64(),
            "{}",
            example.label
        );
        assert_eq!(seq, example.frame["seq"].as_u64(), "{}", example.label);
        assert_eq!(
            message.sending_ts_ms(),
            example.frame["sending_ts_ms"].as_i64(),
            "{}",
            example.label
        );
    }
}

#[test]
fn published_perps_lifecycle_examples_expose_pre_open_state() {
    let by_name = |name: &str| {
        let example = perps_examples()
            .into_iter()
            .find(|example| example.label == format!("marketLifecycleV2/{name}"))
            .unwrap();
        match margin(&example.bytes) {
            MarginDataMessage::MarketLifecycleV2(e) => e.msg,
            other => panic!("expected lifecycle, got {other:?}"),
        }
    };

    let deactivated = by_name("marketDeactivated");
    assert_eq!(
        deactivated.event_type,
        MarginMarketLifecycleEventType::Deactivated
    );
    assert!(deactivated.is_deactivated && !deactivated.is_pre_open);
    assert_eq!(deactivated.pre_open, None);

    let pre_open = by_name("marketPreOpen");
    assert_eq!(pre_open.market_ticker, "KXNVDAPERP");
    assert!(pre_open.is_deactivated && pre_open.is_pre_open);
    assert_eq!(
        pre_open.pre_open,
        Some(MarginMarketPreOpen {
            start_ts_ms: 1792000840000,
            end_ts_ms: 1792000900000,
        })
    );

    let activated = by_name("marketActivated");
    assert_eq!(
        activated.event_type,
        MarginMarketLifecycleEventType::Activated
    );
    assert!(!activated.is_deactivated && !activated.is_pre_open);

    // Pre-open rollout is TBD: a frame from before it reads as not pre-open.
    let legacy = br#"{"type":"market_lifecycle_v2","sid":1,"seq":2,"msg":{"market_ticker":"T","event_type":"deactivated","is_deactivated":true}}"#;
    let MarginDataMessage::MarketLifecycleV2(e) = margin(legacy) else {
        panic!("expected lifecycle")
    };
    assert!(!e.msg.is_pre_open);
    assert_eq!(e.msg.pre_open, None);

    // A present session must be complete.
    let partial = br#"{"type":"market_lifecycle_v2","sid":1,"seq":2,"msg":{"market_ticker":"T","event_type":"deactivated","is_deactivated":true,"is_pre_open":true,"pre_open":{"start_ts_ms":1}}}"#;
    assert!(MarginDataMessage::from_bytes(partial).is_err());
}

#[test]
fn published_perps_auction_and_exchange_status_examples() {
    let find = |label: &str| {
        perps_examples()
            .into_iter()
            .find(|example| example.label == label)
            .unwrap_or_else(|| panic!("missing {label}"))
    };

    let MarginDataMessage::IndicativeOpeningPrice(crossed) =
        margin(&find("indicativeOpeningPrice/crossed").bytes)
    else {
        panic!("expected indicative_opening_price")
    };
    assert_eq!(crossed.msg.market_ticker, "KXNVDAPERP");
    assert_eq!(
        crossed.msg.indicative_opening_price.as_deref(),
        Some("101.0000")
    );
    assert_eq!(crossed.msg.count, "10.00");
    assert_eq!(crossed.msg.ts_ms, 1792000860123);

    let MarginDataMessage::IndicativeOpeningPrice(withdrawn) =
        margin(&find("indicativeOpeningPrice/withdrawn").bytes)
    else {
        panic!("expected indicative_opening_price")
    };
    assert_eq!(withdrawn.msg.indicative_opening_price, None);
    assert_eq!(withdrawn.msg.count, "0.00");

    let MarginDataMessage::Auction(auction) = margin(&find("auction/auction").bytes) else {
        panic!("expected auction")
    };
    assert_eq!(auction.seq, Some(3));
    assert_eq!(auction.msg.price, "101.0000");
    assert_eq!(auction.msg.count, "10.00");
    assert_eq!(auction.msg.ts_ms, 1792000900123);

    let MarginDataMessage::ExchangeStatus(status) =
        margin(&find("exchangeStatus/tradingPaused").bytes)
    else {
        panic!("expected exchange_status")
    };
    // Only the flag that changed is carried; the other is unknown, not false.
    assert_eq!(status.msg.trading_active, Some(false));
    assert_eq!(status.msg.exchange_active, None);
    assert_eq!(status.msg.ts_ms, 1733047200000);

    // Required fields are enforced, including the sequence number.
    for bad in [
        r#"{"type":"auction","sid":1,"seq":1,"msg":{"market_ticker":"T","count":"1","ts_ms":1}}"#,
        r#"{"type":"auction","sid":1,"msg":{"market_ticker":"T","price":"1","count":"1","ts_ms":1}}"#,
        r#"{"type":"indicative_opening_price","sid":1,"seq":1,"msg":{"market_ticker":"T","ts_ms":1}}"#,
        r#"{"type":"exchange_status","sid":1,"seq":1,"msg":{"trading_active":true}}"#,
    ] {
        assert!(
            MarginDataMessage::from_bytes(bad.as_bytes()).is_err(),
            "{bad}"
        );
    }
}

/// The perps trade/fill/order/orderbook schemas publish no examples; these
/// frames carry each schema's `required` set plus the fields added since the
/// previous snapshot.
#[test]
fn perps_private_and_trade_payloads_carry_new_fields() {
    let trade = br#"{"type":"trade","sid":3,"seq":42,"msg":{"trade_id":"d91bc706-ee49-470d-82d8-11418bda6fed","market_ticker":"KXBTCPERP","price":"50000.0000","count":"1.00","taker_side":"bid","is_block_trade":true,"ts_ms":1792000000000}}"#;
    let MarginDataMessage::Trade(trade) = margin(trade) else {
        panic!("expected trade")
    };
    assert!(trade.msg.is_block_trade);
    // `is_block_trade` is in the schema's required set.
    assert!(MarginDataMessage::from_bytes(br#"{"type":"trade","sid":3,"seq":42,"msg":{"trade_id":"t","market_ticker":"KXBTCPERP","price":"1","count":"1","taker_side":"bid","ts_ms":1}}"#).is_err());

    let fill = |subaccount_type: &str| {
        format!(
            r#"{{"type":"fill","sid":4,"msg":{{"trade_id":"t","order_id":"o","market_ticker":"KXBTCPERP","is_taker":true,"side":"ask","ts_ms":1,"price":"1","count":"1","fee_cost":"0","post_position":"1","subaccount":64{subaccount_type},"order_source":"user"}}}}"#
        )
    };
    for (wire, expected) in [
        ("", None),
        (
            r#","subaccount_type":"cross""#,
            Some(MarginSubaccountType::Cross),
        ),
        (
            r#","subaccount_type":"isolated""#,
            Some(MarginSubaccountType::Isolated),
        ),
        (
            r#","subaccount_type":"managed_isolated""#,
            Some(MarginSubaccountType::ManagedIsolated),
        ),
        // Published for REST rows only so far; must not fail the stream.
        (
            r#","subaccount_type":"swaps""#,
            Some(MarginSubaccountType::Unknown),
        ),
    ] {
        let MarginDataMessage::Fill(fill) = margin(fill(wire).as_bytes()) else {
            panic!("expected fill")
        };
        assert_eq!(fill.msg.subaccount_type, expected, "{wire}");
        assert_eq!(fill.msg.subaccount, Some(64));
    }

    let order = br#"{"type":"user_order","sid":5,"msg":{"order_id":"o","user_id":"u","client_order_id":"c","ticker":"KXNVDAPERP","side":"bid","price":"100.0000","fill_count":"0.00","remaining_count":"0.00","created_ts_ms":1792000000000,"last_updated_ts_ms":1792000000500,"last_update_reason":"SettlementBoundsCancel","subaccount_number":64,"subaccount_type":"managed_isolated","order_source":"user"}}"#;
    let MarginDataMessage::UserOrder(order) = margin(order) else {
        panic!("expected user_order")
    };
    assert_eq!(
        order.msg.last_update_reason,
        Some(MarginLastUpdateReason::SettlementBoundsCancel)
    );
    assert_eq!(
        order.msg.subaccount_type,
        Some(MarginSubaccountType::ManagedIsolated)
    );

    let delta = |reason: &str| {
        format!(
            r#"{{"type":"orderbook_delta","sid":1,"seq":9,"msg":{{"market_ticker":"KXNVDAPERP","price":"100.0000","delta":"-1.00","side":"ask","last_update_reason":"{reason}","client_order_id":"c","subaccount":64,"subaccount_type":"managed_isolated","ts_ms":1}}}}"#
        )
    };
    for (wire, expected) in [
        ("Decrease", MarginLastUpdateReason::Decrease),
        ("Amend", MarginLastUpdateReason::Amend),
        ("MarginCancel", MarginLastUpdateReason::MarginCancel),
        ("SelfTradeCancel", MarginLastUpdateReason::SelfTradeCancel),
        ("ExpiryCancel", MarginLastUpdateReason::ExpiryCancel),
        ("CloseCancel", MarginLastUpdateReason::CloseCancel),
        ("HaltCancel", MarginLastUpdateReason::HaltCancel),
        ("Trade", MarginLastUpdateReason::Trade),
        (
            "PostOnlyCrossCancel",
            MarginLastUpdateReason::PostOnlyCrossCancel,
        ),
        ("ReduceOnlyCancel", MarginLastUpdateReason::ReduceOnlyCancel),
        (
            "SettlementBoundsCancel",
            MarginLastUpdateReason::SettlementBoundsCancel,
        ),
        ("SomeFutureCancel", MarginLastUpdateReason::Unknown),
    ] {
        let MarginDataMessage::OrderbookDelta(delta) = margin(delta(wire).as_bytes()) else {
            panic!("expected orderbook_delta")
        };
        assert_eq!(delta.msg.last_update_reason, Some(expected), "{wire}");
        assert_eq!(
            delta.msg.subaccount_type,
            Some(MarginSubaccountType::ManagedIsolated)
        );
    }
}

#[test]
fn perps_new_channels_serialize_and_unknown_types_still_fall_through() {
    let params = MarginSubscribeParams {
        channels: vec![MarginChannel::Auction, MarginChannel::ExchangeStatus],
        market_tickers: Some(vec!["KXNVDAPERP".into()]),
        ..Default::default()
    };
    assert_eq!(
        serde_json::to_value(&params).unwrap(),
        serde_json::json!({"channels":["auction","exchange_status"],"market_tickers":["KXNVDAPERP"]})
    );
    for (channel, wire) in [
        (MarginChannel::Auction, "auction"),
        (MarginChannel::ExchangeStatus, "exchange_status"),
    ] {
        use kalshi_fast::Channel;
        assert_eq!(channel.as_str(), wire);
        assert!(!channel.is_private());
        assert_eq!(
            serde_json::from_value::<MarginChannel>(Value::from(wire)).unwrap(),
            channel
        );
    }

    let unknown = margin(br#"{"type":"auction_extension","sid":14,"seq":4,"sending_ts_ms":5}"#);
    assert_eq!(
        unknown,
        MarginDataMessage::Unknown {
            msg_type: Some("auction_extension".into()),
            id: None,
            sid: Some(14),
            seq: Some(4),
            sending_ts_ms: Some(5),
        }
    );
}
