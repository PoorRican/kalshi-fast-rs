//! Replays every server-to-client example published in the AsyncAPI through
//! the owned and borrowed parsers. Offline; the fixture is regenerated from
//! `components.messages.*.examples[].payload` on each upstream refresh.

use kalshi_fast::{WsDataMessageV2, WsMessageRef, WsMessageV2};

const EXAMPLES: &str = include_str!("fixtures/ws_asyncapi_examples.jsonl");

fn data_kind(message: &WsDataMessageV2) -> &'static str {
    use WsDataMessageV2 as D;
    match message {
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
        D::MilestoneUpdated { .. } => "milestone_updated",
        D::EventFeeUpdate { .. } => "event_fee_update",
        D::Communications { .. } => "communications",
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
    }
}

const COMMUNICATIONS: [&str; 12] = [
    "rfq_created",
    "rfq_deleted",
    "quote_created",
    "quote_accepted",
    "quote_executed",
    "rfq_batch_created",
    "rfq_batch_deleted",
    "batch_quote_created",
    "rfq_batch_best_quotes",
    "batch_quote_accepted",
    "rfq_batch_executed",
    "batch_quote_executed",
];

#[test]
fn every_published_server_example_decodes_owned_and_borrowed() {
    let mut seen = std::collections::BTreeSet::new();
    let mut count = 0;
    for line in EXAMPLES.lines().filter(|line| !line.trim().is_empty()) {
        count += 1;
        let frame: serde_json::Value = serde_json::from_str(line).unwrap();
        let published_type = frame["type"].as_str().expect("example type");

        let owned = WsMessageV2::from_bytes(line.as_bytes())
            .unwrap_or_else(|err| panic!("owned {published_type}: {err}\n{line}"));
        let borrowed = WsMessageRef::from_bytes(line.as_bytes())
            .unwrap_or_else(|err| panic!("borrowed {published_type}: {err}\n{line}"));

        assert_eq!(borrowed.subscription_id(), owned.subscription_id());
        assert_eq!(borrowed.sequence(), owned.sequence());
        assert_eq!(borrowed.sending_ts_ms(), owned.sending_ts_ms());
        // `subscribed` publishes its sid inside `msg`.
        let published_sid = frame["sid"].as_u64().or_else(|| {
            (published_type == "subscribed")
                .then(|| frame["msg"]["sid"].as_u64())
                .flatten()
        });
        assert_eq!(owned.subscription_id(), published_sid, "{line}");
        assert_eq!(owned.sequence(), frame["seq"].as_u64(), "{line}");
        assert_eq!(
            owned.sending_ts_ms(),
            frame["sending_ts_ms"].as_i64(),
            "{line}"
        );

        let round_trip = borrowed.into_owned().unwrap();
        assert_eq!(format!("{round_trip:?}"), format!("{owned:?}"), "{line}");

        let kind = match &owned {
            WsMessageV2::Subscribed { .. } => "subscribed",
            WsMessageV2::Unsubscribed { .. } => "unsubscribed",
            WsMessageV2::Ok { .. } => "ok",
            // The published list response is an `ok` whose `msg` is an array.
            WsMessageV2::ListSubscriptions { .. } => "ok",
            WsMessageV2::Error { .. } => "error",
            WsMessageV2::Data(data) => data_kind(data),
            WsMessageV2::Unknown { msg_type, .. } => {
                panic!("published type {msg_type} is not modeled: {line}")
            }
        };
        if kind == "communications" {
            assert!(COMMUNICATIONS.contains(&published_type), "{line}");
        } else {
            assert_eq!(kind, published_type, "{line}");
        }
        seen.insert(published_type.to_owned());
    }

    assert_eq!(
        count, 48,
        "fixture drifted from the published example count"
    );
    for required in [
        "cover_market_lifecycle",
        "milestone_updated",
        "market_lifecycle_v2",
        "multivariate_market_lifecycle",
        "event_lifecycle",
        "event_fee_update",
        "rfq_created",
        "rfq_batch_created",
        "orderbook_snapshot",
        "orderbook_delta",
        "ticker",
        "trade",
        "fill",
        "market_position",
        "order_group_updates",
        "user_order",
        "cfbenchmarks_value",
        "pyth_value",
        "ok",
        "error",
    ] {
        assert!(
            seen.contains(required),
            "no published example for {required}"
        );
    }
}
