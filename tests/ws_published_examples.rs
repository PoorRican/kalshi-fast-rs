//! Offline replay of every server-message example published in Kalshi's
//! Predictions and Perps AsyncAPI documents (snapshot 2026-12-26), plus
//! focused assertions for the messages, fields and commands added by that
//! snapshot. No network access.

use kalshi_fast::margin::ws::message::{
    MarginDataMessage, MarginMarketLifecycleEventType, MarginMarketPreOpen,
};
use kalshi_fast::{
    WsChannelV2, WsCommunications, WsDataMessageRef, WsDataMessageV2, WsEnvelope, WsEnvelopeRef,
    WsMarketLifecycleEventType, WsMessageRef, WsMessageV2, WsMsgType,
};
use serde_json::Value;

/// `(AsyncAPI message key, expected decoded kind, published example payload)`.
const PREDICTIONS_EXAMPLES: &[(&str, &str, &str)] = &[
    (
        "subscribedResponse",
        "subscribed",
        r#"{"id":1,"type":"subscribed","sending_ts_ms":1669149841234,"msg":{"channel":"orderbook_delta","sid":1}}"#,
    ),
    (
        "unsubscribedResponse",
        "unsubscribed",
        r#"{"id":102,"sid":2,"seq":7,"type":"unsubscribed","sending_ts_ms":1669149841234}"#,
    ),
    (
        "okResponse",
        "ok",
        r#"{"id":123,"sid":456,"seq":222,"type":"ok","sending_ts_ms":1669149841234,"msg":{"market_tickers":["MARKET-1","MARKET-2","MARKET-3"]}}"#,
    ),
    (
        "listSubscriptionsResponse",
        "list_subscriptions",
        r#"{"id":3,"type":"ok","sending_ts_ms":1669149841234,"msg":[{"channel":"orderbook_delta","sid":1},{"channel":"ticker","sid":2},{"channel":"fill","sid":3}]}"#,
    ),
    (
        "errorResponse",
        "error",
        r#"{"id":123,"type":"error","sending_ts_ms":1669149841234,"msg":{"code":7,"msg":"Unknown subscription ID"}}"#,
    ),
    (
        "errorResponse",
        "error",
        r#"{"id":124,"type":"error","sending_ts_ms":1669149841234,"msg":{"code":8,"msg":"Unknown channel name"}}"#,
    ),
    (
        "errorResponse",
        "error",
        r#"{"id":125,"type":"error","sending_ts_ms":1669149841234,"msg":{"code":2,"msg":"Params required"}}"#,
    ),
    (
        "errorResponse",
        "error",
        r#"{"id":126,"type":"error","sending_ts_ms":1669149841234,"msg":{"code":9,"msg":"Authentication required"}}"#,
    ),
    (
        "errorResponse",
        "error",
        r#"{"id":127,"type":"error","sending_ts_ms":1669149841234,"msg":{"code":14,"msg":"Market Ticker required"}}"#,
    ),
    (
        "orderbookSnapshot",
        "orderbook_snapshot",
        r#"{"type":"orderbook_snapshot","sending_ts_ms":1669149841234,"sid":2,"seq":2,"msg":{"market_ticker":"FED-23DEC-T3.00","market_id":"9b0f6b43-5b68-4f9f-9f02-9a2d1b8ac1a1","clock":4182057,"yes_dollars_fp":[["0.0800","300.00"],["0.2200","333.00"]],"no_dollars_fp":[["0.5400","20.00"],["0.5600","146.00"]]}}"#,
    ),
    (
        "orderbookSnapshot",
        "orderbook_snapshot",
        r#"{"type":"orderbook_snapshot","sid":2,"seq":3,"msg":{"market_ticker":"FED-23DEC-T3.25","market_id":"","clock":0}}"#,
    ),
    (
        "orderbookDelta",
        "orderbook_delta",
        r#"{"type":"orderbook_delta","sending_ts_ms":1669149841123,"sid":2,"seq":3,"msg":{"market_ticker":"FED-23DEC-T3.00","market_id":"9b0f6b43-5b68-4f9f-9f02-9a2d1b8ac1a1","clock":4182061,"price_dollars":"0.9600","delta_fp":"-54.00","side":"yes","ts":"2022-11-22T20:44:01Z","ts_ms":1669149841000}}"#,
    ),
    (
        "cfbenchmarksValue",
        "cfbenchmarks_value",
        r#"{"type":"cfbenchmarks_value","sending_ts_ms":1669149841234,"sid":1,"seq":42,"msg":{"index_id":"BRTI","received_at":1710000000123,"data":"{\"type\":\"value\",\"id\":\"BRTI\",\"time\":1710000000123,\"value\":\"68000.12\"}","avg_60s_data":{"value":"68000.12000000","window_size":3,"window_start_ts_ms":1709999940123,"window_end_ts_exclusive":1710000000123},"last_60s_windowed_average_15min":{"value":"68000.23000000","window_size":14,"window_start_ts_ms":1709999980000,"window_end_ts_exclusive":1710000000123}}}"#,
    ),
    (
        "cfbenchmarksIndexList",
        "cfbenchmarks_value_indexlist",
        r#"{"type":"cfbenchmarks_value_indexlist","sending_ts_ms":1669149841234,"id":2,"sid":1,"seq":1,"msg":{"index_ids":["BRTI","ETHUSD_RTI"]}}"#,
    ),
    (
        "cfbenchmarksValue5Hz",
        "cfbenchmarks_value_5hz",
        r#"{"type":"cfbenchmarks_value_5hz","sending_ts_ms":1669149841234,"sid":1,"seq":42,"msg":{"index_id":"BRTI","value_usd":"68000.12000000","source_ts_ms":1710000000323,"received_at":1710000000341,"data":"{\"type\":\"value\",\"id\":\"BRTI\",\"time\":1710000000323,\"value\":\"68000.12\"}"}}"#,
    ),
    (
        "cfbenchmarks5HzIndexList",
        "cfbenchmarks_value_5hz_indexlist",
        r#"{"type":"cfbenchmarks_value_5hz_indexlist","sending_ts_ms":1669149841234,"id":2,"sid":1,"seq":1,"msg":{"index_ids":["BRTI","ETHUSD_RTI"]}}"#,
    ),
    (
        "pythValue",
        "pyth_value",
        r#"{"type":"pyth_value","sending_ts_ms":1669149841234,"sid":1,"seq":42,"msg":{"underlying_ticker":"Commodities.Index.PYTHOIL/USD","value_usd":"82.12345000","source_ts_ms":1710000000100,"received_at":1710000000123}}"#,
    ),
    (
        "pythValue",
        "pyth_value",
        r#"{"type":"pyth_value","sending_ts_ms":1710000000124,"sid":1,"seq":43,"msg":{"underlying_ticker":"InterestRate.US2Y","value_usd":"4.25000000","source_ts_ms":1710000000100,"received_at":1710000000123}}"#,
    ),
    (
        "pythUnderlyingList",
        "pyth_value_underlying_list",
        r#"{"type":"pyth_value_underlying_list","sending_ts_ms":1669149841234,"id":2,"sid":1,"seq":1,"msg":{"underlying_tickers":["Commodities.Index.NATGAS/USD","Commodities.Index.PYTHOIL/USD","Metal.XAG/USD","Metal.XAU/USD"]}}"#,
    ),
    (
        "ticker",
        "ticker",
        r#"{"type":"ticker","sending_ts_ms":1669149841123,"sid":11,"msg":{"market_id":"9b0f6b43-5b68-4f9f-9f02-9a2d1b8ac1a1","market_ticker":"FED-23DEC-T3.00","price_dollars":"0.4800","yes_bid_dollars":"0.4500","yes_ask_dollars":"0.5300","volume_fp":"33896.00","open_interest_fp":"20422.00","dollar_volume":16948,"dollar_open_interest":10211,"yes_bid_size_fp":"300.00","yes_ask_size_fp":"150.00","last_trade_size_fp":"25.00","ts":1669149841,"ts_ms":1669149841000,"time":"2022-11-22T20:44:01Z"}}"#,
    ),
    (
        "trade",
        "trade",
        r#"{"type":"trade","sending_ts_ms":1669149841123,"sid":11,"seq":2,"msg":{"trade_id":"d91bc706-ee49-470d-82d8-11418bda6fed","market_ticker":"HIGHNY-22DEC23-B53.5","yes_price_dollars":"0.3600","no_price_dollars":"0.6400","count_fp":"136.00","taker_side":"no","taker_outcome_side":"no","taker_book_side":"ask","is_block_trade":false,"ts":1669149841,"ts_ms":1669149841000}}"#,
    ),
    (
        "fill",
        "fill",
        r#"{"type":"fill","sending_ts_ms":1671899397123,"sid":13,"msg":{"trade_id":"d91bc706-ee49-470d-82d8-11418bda6fed","order_id":"ee587a1c-8b87-4dcf-b721-9f6f790619fa","client_order_id":"my-order-1","market_ticker":"HIGHNY-22DEC23-B53.5","exchange_index":2,"is_taker":true,"side":"yes","yes_price_dollars":"0.7500","count_fp":"278.00","fee_cost":"0.010000","action":"buy","ts":1671899397,"ts_ms":1671899397000,"post_position_fp":"500.00","purchased_side":"yes","outcome_side":"yes","book_side":"bid","subaccount":3}}"#,
    ),
    (
        "marketLifecycleV2",
        "market_lifecycle_v2",
        r#"{"type":"market_lifecycle_v2","sending_ts_ms":1669149841234,"sid":13,"seq":3,"msg":{"market_ticker":"INXD-23SEP14-B4487","exchange_index":0,"open_ts":1694635200,"close_ts":1694721600,"additional_metadata":{"name":"S&P 500 daily return on Sep 14","title":"S&P 500 closes up by 0.02% or more","yes_sub_title":"S&P 500 closes up 0.02%+","no_sub_title":"S&P 500 closes up <0.02%","rules_primary":"The S&P 500 index level at 4:00 PM ET...","rules_secondary":"","can_close_early":true,"event_ticker":"INXD-23SEP14","expected_expiration_ts":1694721600,"strike_type":"greater","floor_strike":4487},"event_type":"created","price_level_structure":"linear_cent"}}"#,
    ),
    (
        "marketLifecycleV2",
        "market_lifecycle_v2",
        r#"{"type":"market_lifecycle_v2","sending_ts_ms":1669149841234,"sid":13,"seq":4,"msg":{"market_ticker":"INXD-23SEP14-B4487","event_type":"price_level_structure_updated","price_level_structure":"deci_cent","price_ranges":[{"start":"0.0000","end":"1.0000","step":"0.0010"}]}}"#,
    ),
    (
        "marketMetadataUpdated",
        "market_lifecycle_v2",
        r#"{"type":"market_lifecycle_v2","sending_ts_ms":1669149841234,"sid":13,"seq":5,"msg":{"event_type":"metadata_updated","market_ticker":"KXBTC-25APR30-T0915-B95000","strike_type":"between","floor_strike":95000,"cap_strike":95250}}"#,
    ),
    (
        "marketMetadataUpdated",
        "market_lifecycle_v2",
        r#"{"type":"market_lifecycle_v2","sending_ts_ms":1669149841234,"sid":13,"seq":6,"msg":{"event_type":"metadata_updated","market_ticker":"KXBTC15M-26APR160100-00","yes_sub_title":"above $95,000"}}"#,
    ),
    (
        "multivariateMarketLifecycle",
        "multivariate_market_lifecycle",
        r#"{"type":"multivariate_market_lifecycle","sending_ts_ms":1669149841234,"sid":14,"seq":7,"msg":{"market_ticker":"KXMVE-TEST-EVENT-M1","exchange_index":0,"open_ts":1773936000,"close_ts":1774022400,"additional_metadata":{"name":"MVE One","title":"Market 1","yes_sub_title":"YES 1","no_sub_title":"YES 1","rules_primary":"Rule 1","rules_secondary":"Rule 2","can_close_early":true,"event_ticker":"KXMVE-TEST-EVENT","expected_expiration_ts":1774029600},"event_type":"created"}}"#,
    ),
    (
        "coverMarketLifecycle",
        "cover_market_lifecycle",
        r#"{"type":"cover_market_lifecycle","sending_ts_ms":1669149841234,"sid":16,"seq":4,"msg":{"market_ticker":"KXRFQRAINHOURS-35242N101831W-26DEC0106Z-12H-G0","determination_ts":1796155200,"result":"no","settlement_value":"0.0000","event_type":"determined"}}"#,
    ),
    (
        "eventLifecycle",
        "event_lifecycle",
        r#"{"type":"event_lifecycle","sending_ts_ms":1669149841234,"sid":5,"seq":8,"msg":{"event_ticker":"KXQUICKSETTLE-26JAN25H2150","exchange_index":0,"title":"What will 1+1 equal on Jan 25 at 21:50?","subtitle":"Jan 25 at 21:50","collateral_return_type":"MECNET","series_ticker":"KXQUICKSETTLE"}}"#,
    ),
    (
        "milestoneUpdated",
        "milestone_updated",
        r#"{"type":"milestone_updated","sending_ts_ms":1796140552692,"sid":5,"seq":11,"msg":{"milestone_id":"39e357c5-c153-5faf-89a2-59d1bb1edd72","last_updated_ts_us":1796140552100001,"milestone":{"id":"39e357c5-c153-5faf-89a2-59d1bb1edd72","category":"Sports","type":"football_game","start_date":"2026-12-05T18:00:00Z","related_event_tickers":["KXNCAAFGAME-26DEC05TTUTAH"],"primary_event_tickers":["KXNCAAFGAME-26DEC05TTUTAH"],"title":"Texas Tech at Utah","notification_message":"Game starts soon","details":{"home_team_id":"721c6368-9a6a-47f1-8fdb-302f25594b6e","away_team_id":"8c2bb3a9-6c76-47f6-8ccb-eef514f2d166"},"source_ids":{},"last_updated_ts":"2026-12-01T15:55:52.100001Z"}}}"#,
    ),
    (
        "eventFeeUpdate",
        "event_fee_update",
        r#"{"type":"event_fee_update","sending_ts_ms":1669149841234,"sid":5,"seq":9,"msg":{"event_ticker":"KXBTCD-26MAY2018","fee_type_override":"quadratic","fee_multiplier_override":1}}"#,
    ),
    (
        "eventFeeUpdate",
        "event_fee_update",
        r#"{"type":"event_fee_update","sending_ts_ms":1669149841234,"sid":5,"seq":10,"msg":{"event_ticker":"KXBTCD-26MAY2018","fee_type_override":null,"fee_multiplier_override":null}}"#,
    ),
    (
        "eventFinalized",
        "event_finalized",
        r#"{"type":"event_finalized","sending_ts_ms":1669149841234,"sid":5,"seq":11,"msg":{"event_ticker":"KXBTCD-26MAY2018","finalized_ts":1669149841}}"#,
    ),
    (
        "marketPosition",
        "market_position",
        r#"{"type":"market_position","sending_ts_ms":1669149841234,"sid":14,"msg":{"user_id":"a1b2c3d4-e5f6-7890-abcd-ef1234567890","market_ticker":"FED-23DEC-T3.00","position_fp":"100.00","position_cost_dollars":"50.000000","realized_pnl_dollars":"10.000000","fees_paid_dollars":"1.000000","position_fee_cost_dollars":"0.500000","volume_fp":"15.00"}}"#,
    ),
    (
        "orderGroupUpdates",
        "order_group_updates",
        r#"{"type":"order_group_updates","sending_ts_ms":1733047200123,"sid":21,"seq":7,"msg":{"event_type":"limit_updated","order_group_id":"og_123","contracts_limit_fp":"150.00","ts_ms":1733047200000}}"#,
    ),
    (
        "userOrder",
        "user_order",
        r#"{"type":"user_order","sending_ts_ms":1669149841234,"sid":22,"msg":{"order_id":"ee587a1c-8b87-4dcf-b721-9f6f790619fa","user_id":"a1b2c3d4-e5f6-7890-abcd-ef1234567890","ticker":"FED-23DEC-T3.00","exchange_index":2,"status":"resting","side":"yes","is_yes":true,"outcome_side":"yes","book_side":"bid","yes_price_dollars":"0.3500","fill_count_fp":"0.00","remaining_count_fp":"10.00","initial_count_fp":"10.00","taker_fill_cost_dollars":"0.000000","maker_fill_cost_dollars":"0.000000","taker_fees_dollars":"0.000000","maker_fees_dollars":"0.000000","client_order_id":"my-order-1","order_group_id":"og_123","self_trade_prevention_type":"taker_at_cross","created_time":"2024-12-01T10:00:00Z","created_ts_ms":1733047200000,"expiration_time":"2024-12-01T11:00:00Z","expiration_ts_ms":1733050800000,"subaccount_number":0}}"#,
    ),
    (
        "rfqCreated",
        "rfq_created",
        r#"{"type":"rfq_created","sending_ts_ms":1669149841234,"sid":15,"seq":11,"msg":{"id":"rfq_123","creator_id":"43fc3733603f4830a8c3b2986011a5f78d67b03b473dbfd3a3847abd85b63a51","market_ticker":"FED-23DEC-T3.00","event_ticker":"FED-23DEC","contracts_fp":"100.00","created_ts":"2024-12-01T10:00:00Z"}}"#,
    ),
    (
        "rfqCreated",
        "rfq_created",
        r#"{"type":"rfq_created","sending_ts_ms":1669149841234,"sid":15,"seq":11,"msg":{"id":"rfq_456","creator_id":"43fc3733603f4830a8c3b2986011a5f78d67b03b473dbfd3a3847abd85b63a51","market_ticker":"KXMVE-24DEC-COMBO","event_ticker":"KXMVE-24DEC-EVENT","target_cost_dollars":"100.0000","created_ts":"2024-12-01T10:00:00Z","mve_collection_ticker":"KXMVE-24DEC","allowed_leg_misses":0,"mve_selected_legs":[{"event_ticker":"KXEVENTA-24DEC","market_ticker":"KXEVENTA-24DEC-YES","side":"yes","yes_settlement_value_dollars":"1.0000"},{"event_ticker":"KXEVENTB-24DEC","market_ticker":"KXEVENTB-24DEC-YES","side":"no"}]}}"#,
    ),
    (
        "rfqDeleted",
        "rfq_deleted",
        r#"{"type":"rfq_deleted","sending_ts_ms":1669149841234,"sid":15,"seq":12,"msg":{"id":"rfq_123","creator_id":"comm_abc123","market_ticker":"FED-23DEC-T3.00","event_ticker":"FED-23DEC","contracts_fp":"100.00","target_cost_dollars":"0.3500","deleted_ts":"2024-12-01T10:05:00Z"}}"#,
    ),
    (
        "quoteCreated",
        "quote_created",
        r#"{"type":"quote_created","sending_ts_ms":1669149841234,"sid":15,"seq":13,"msg":{"quote_id":"quote_456","rfq_id":"rfq_123","quote_creator_id":"comm_def456","rfq_creator_id":"comm_abc123","market_ticker":"FED-23DEC-T3.00","event_ticker":"FED-23DEC","yes_bid_dollars":"0.3500","no_bid_dollars":"0.6500","yes_contracts_offered_fp":"100.00","no_contracts_offered_fp":"200.00","rfq_target_cost_dollars":"0.3500","created_ts":"2024-12-01T10:02:00Z","subaccount":3}}"#,
    ),
    (
        "quoteAccepted",
        "quote_accepted",
        r#"{"type":"quote_accepted","sending_ts_ms":1669149841234,"sid":15,"seq":14,"msg":{"quote_id":"quote_456","rfq_id":"rfq_123","quote_creator_id":"comm_def456","rfq_creator_id":"comm_abc123","market_ticker":"FED-23DEC-T3.00","event_ticker":"FED-23DEC","yes_bid_dollars":"0.3500","no_bid_dollars":"0.6500","accepted_side":"yes","contracts_accepted_fp":"50.00","yes_contracts_offered_fp":"100.00","no_contracts_offered_fp":"200.00","rfq_target_cost_dollars":"0.3500","subaccount":3}}"#,
    ),
    (
        "quoteExecuted",
        "quote_executed",
        r#"{"type":"quote_executed","sending_ts_ms":1669149841234,"sid":15,"seq":15,"msg":{"quote_id":"quote_456","rfq_id":"rfq_123","quote_creator_id":"a1b2c3d4e5f6...","rfq_creator_id":"f6e5d4c3b2a1...","order_id":"order_789","client_order_id":"my_client_order_123","market_ticker":"FED-23DEC-T3.00","executed_ts":"2024-12-01T10:05:00Z","subaccount":3}}"#,
    ),
    (
        "rfqBatchCreated",
        "rfq_batch_created",
        r#"{"type":"rfq_batch_created","sending_ts_ms":1669149841234,"sid":15,"seq":16,"msg":{"id":"rfq_batch_123","creator_id":"43fc3733603f4830a8c3b2986011a5f78d67b03b473dbfd3a3847abd85b63a51","created_ts":"2024-12-01T10:00:00Z","allowed_leg_misses":0,"legs":[{"event_ticker":"KXEVENTA-24DEC","market_ticker":"KXEVENTA-24DEC-YES","side":"yes"},{"event_ticker":"KXEVENTB-24DEC","market_ticker":"KXEVENTB-24DEC-YES","side":"yes"},{"event_ticker":"KXEVENTC-24DEC","market_ticker":"KXEVENTC-24DEC-YES","side":"no"}],"rfqs":[{"id":"rfq_456","market_ticker":"KXMVE-24DEC-COMBO-AB","event_ticker":"KXMVE-24DEC-EVENT-AB","target_cost_dollars":"5.0000","mve_collection_ticker":"KXMVE-24DEC","leg_indices":[0,1]},{"id":"rfq_457","market_ticker":"KXMVE-24DEC-COMBO-AC","event_ticker":"KXMVE-24DEC-EVENT-AC","target_cost_dollars":"5.0000","mve_collection_ticker":"KXMVE-24DEC","leg_indices":[0,2]}]}}"#,
    ),
    (
        "rfqBatchDeleted",
        "rfq_batch_deleted",
        r#"{"type":"rfq_batch_deleted","sending_ts_ms":1669149841234,"sid":15,"seq":17,"msg":{"id":"rfq_batch_123","creator_id":"43fc3733603f4830a8c3b2986011a5f78d67b03b473dbfd3a3847abd85b63a51","rfq_ids":["rfq_456","rfq_457"],"deleted_ts":"2024-12-01T10:05:00Z"}}"#,
    ),
    (
        "batchQuoteCreated",
        "batch_quote_created",
        r#"{"type":"batch_quote_created","sending_ts_ms":1669149841234,"sid":15,"seq":18,"msg":{"batch_quote_id":"batch_quote_789","rfq_batch_id":"rfq_batch_123","quote_creator_id":"comm_def456","created_ts":"2024-12-01T10:02:00Z","quotes":[{"quote_id":"quote_1","rfq_id":"rfq_456","market_ticker":"KXMVE-24DEC-COMBO-AB","event_ticker":"KXMVE-24DEC-EVENT-AB","yes_bid_dollars":"0.0000","no_bid_dollars":"0.7500","no_contracts_offered_fp":"20.00","rfq_target_cost_dollars":"5.0000"},{"quote_id":"quote_2","rfq_id":"rfq_457","market_ticker":"KXMVE-24DEC-COMBO-AC","event_ticker":"KXMVE-24DEC-EVENT-AC","yes_bid_dollars":"0.0000","no_bid_dollars":"0.8000","no_contracts_offered_fp":"25.00","rfq_target_cost_dollars":"5.0000"}],"subaccount":2}}"#,
    ),
    (
        "rfqBatchBestQuotes",
        "rfq_batch_best_quotes",
        r#"{"type":"rfq_batch_best_quotes","sending_ts_ms":1669149841234,"sid":15,"seq":20,"msg":{"rfq_batch_id":"rfq_batch_123","client_batch_id":"my_round_robin_1","version":7,"updated_ts":"2024-12-01T10:02:30Z","yes_complete":false,"no_complete":true,"rfqs":[{"rfq_id":"rfq_456","market_ticker":"KXMVE-24DEC-COMBO-AB","event_ticker":"KXMVE-24DEC-EVENT-AB","yes_bid_dollars":"0.2000","no_bid_dollars":"0.7500","yes_contracts_offered_fp":"6.25","no_contracts_offered_fp":"20.00","rfq_target_cost_dollars":"5.0000"},{"rfq_id":"rfq_457","market_ticker":"KXMVE-24DEC-COMBO-AC","event_ticker":"KXMVE-24DEC-EVENT-AC","no_bid_dollars":"0.8000","no_contracts_offered_fp":"25.00","rfq_target_cost_dollars":"5.0000"}]}}"#,
    ),
    (
        "batchQuoteAccepted",
        "batch_quote_accepted",
        r#"{"type":"batch_quote_accepted","sending_ts_ms":1669149841234,"sid":15,"seq":19,"msg":{"batch_quote_id":"batch_quote_789","rfq_batch_id":"rfq_batch_123","quote_creator_id":"comm_def456","rfq_creator_id":"e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855","accepted_side":"no","accepted_ts":"2024-12-01T10:03:00Z","quotes":[{"quote_id":"quote_2","rfq_id":"rfq_457","market_ticker":"KXMVE-24DEC-COMBO-AC","yes_bid_dollars":"0.0000","no_bid_dollars":"0.8000","no_contracts_offered_fp":"25.00","rfq_target_cost_dollars":"5.0000"}],"subaccount":2}}"#,
    ),
    (
        "rfqBatchExecuted",
        "rfq_batch_executed",
        r#"{"type":"rfq_batch_executed","sending_ts_ms":1669149841234,"sid":15,"seq":22,"msg":{"rfq_batch_id":"rfq_batch_123","client_batch_id":"my_round_robin_1","rfq_creator_id":"43fc3733603f4830a8c3b2986011a5f78d67b03b473dbfd3a3847abd85b63a51","executed_rfq_ids":["rfq_456","rfq_457"],"failed_rfq_ids":[],"executed_ts":"2024-12-01T10:03:05Z","close_reason":"executed"}}"#,
    ),
    (
        "batchQuoteExecuted",
        "batch_quote_executed",
        r#"{"type":"batch_quote_executed","sending_ts_ms":1669149841234,"sid":15,"seq":23,"msg":{"batch_quote_id":"batch_quote_789","rfq_batch_id":"rfq_batch_123","rfq_creator_id":"43fc3733603f4830a8c3b2986011a5f78d67b03b473dbfd3a3847abd85b63a51","executed_rfq_ids":["rfq_457"],"failed_rfq_ids":[],"executed_ts":"2024-12-01T10:03:05Z","close_reason":"executed","subaccount":2}}"#,
    ),
];

/// `(AsyncAPI message key, published example payload)` from the Perps document.
const PERPS_EXAMPLES: &[(&str, &str)] = &[
    (
        "marketLifecycleV2",
        r#"{"type":"market_lifecycle_v2","sending_ts_ms":1792000000150,"sid":13,"seq":4,"msg":{"market_ticker":"KXBTCPERP","event_type":"deactivated","is_deactivated":true,"is_pre_open":false}}"#,
    ),
    (
        "marketLifecycleV2",
        r#"{"type":"market_lifecycle_v2","sending_ts_ms":1792000840150,"sid":13,"seq":5,"msg":{"market_ticker":"KXNVDAPERP","event_type":"deactivated","is_deactivated":true,"is_pre_open":true,"pre_open":{"start_ts_ms":1792000840000,"end_ts_ms":1792000900000}}}"#,
    ),
    (
        "marketLifecycleV2",
        r#"{"type":"market_lifecycle_v2","sending_ts_ms":1792000900150,"sid":13,"seq":6,"msg":{"market_ticker":"KXBTCPERP","event_type":"activated","is_deactivated":false,"is_pre_open":false}}"#,
    ),
    (
        "indicativeOpeningPrice",
        r#"{"type":"indicative_opening_price","sending_ts_ms":1792000860150,"sid":14,"seq":2,"msg":{"market_ticker":"KXNVDAPERP","indicative_opening_price":"101.0000","count":"10.00","ts_ms":1792000860123}}"#,
    ),
    (
        "indicativeOpeningPrice",
        r#"{"type":"indicative_opening_price","sending_ts_ms":1792000880150,"sid":15,"seq":2,"msg":{"market_ticker":"KXNVDAPERP","count":"0.00","ts_ms":1792000880123}}"#,
    ),
    (
        "auction",
        r#"{"type":"auction","sending_ts_ms":1792000900150,"sid":14,"seq":3,"msg":{"market_ticker":"KXNVDAPERP","price":"101.0000","count":"10.00","ts_ms":1792000900123}}"#,
    ),
    (
        "orderGroupUpdates",
        r#"{"type":"order_group_updates","sending_ts_ms":1733047200123,"sid":21,"seq":7,"msg":{"event_type":"limit_updated","order_group_id":"og_123","contracts_limit_fp":"150.00","ts_ms":1733047200000}}"#,
    ),
    (
        "exchangeStatus",
        r#"{"type":"exchange_status","sending_ts_ms":1733047200123,"sid":3,"seq":1,"msg":{"trading_active":false,"ts_ms":1733047200000}}"#,
    ),
];

fn data_kind(data: &WsDataMessageV2) -> &'static str {
    match data {
        WsDataMessageV2::Ticker { .. } => "ticker",
        WsDataMessageV2::Trade { .. } => "trade",
        WsDataMessageV2::OrderbookSnapshot { .. } => "orderbook_snapshot",
        WsDataMessageV2::OrderbookDelta { .. } => "orderbook_delta",
        WsDataMessageV2::Fill { .. } => "fill",
        WsDataMessageV2::MarketPosition { .. } => "market_position",
        WsDataMessageV2::MarketLifecycleV2 { .. } => "market_lifecycle_v2",
        WsDataMessageV2::MultivariateMarketLifecycle { .. } => "multivariate_market_lifecycle",
        WsDataMessageV2::CoverMarketLifecycle { .. } => "cover_market_lifecycle",
        WsDataMessageV2::EventLifecycle { .. } => "event_lifecycle",
        WsDataMessageV2::EventFeeUpdate { .. } => "event_fee_update",
        WsDataMessageV2::EventFinalized { .. } => "event_finalized",
        WsDataMessageV2::MilestoneUpdated { .. } => "milestone_updated",
        WsDataMessageV2::Communications { msg, .. } => match msg {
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
        WsDataMessageV2::OrderGroupUpdates { .. } => "order_group_updates",
        WsDataMessageV2::UserOrder { .. } => "user_order",
        WsDataMessageV2::CfbenchmarksValue { .. } => "cfbenchmarks_value",
        WsDataMessageV2::CfbenchmarksValueIndexlist { .. } => "cfbenchmarks_value_indexlist",
        WsDataMessageV2::CfbenchmarksValue5hz { .. } => "cfbenchmarks_value_5hz",
        WsDataMessageV2::CfbenchmarksValue5hzIndexlist { .. } => "cfbenchmarks_value_5hz_indexlist",
        WsDataMessageV2::PythValue { .. } => "pyth_value",
        WsDataMessageV2::PythValueUnderlyingList { .. } => "pyth_value_underlying_list",
        WsDataMessageV2::EbattleScores { .. } => "ebattle_scores",
        WsDataMessageV2::EbattleScoresMatchlist { .. } => "ebattle_scores_matchlist",
    }
}

fn kind(message: &WsMessageV2) -> &'static str {
    match message {
        WsMessageV2::Subscribed { .. } => "subscribed",
        WsMessageV2::Unsubscribed { .. } => "unsubscribed",
        WsMessageV2::ListSubscriptions { .. } => "list_subscriptions",
        WsMessageV2::Ok { .. } => "ok",
        WsMessageV2::Error { .. } => "error",
        WsMessageV2::Data(data) => data_kind(data),
        WsMessageV2::Unknown { .. } => "unknown",
    }
}

/// Decode one frame through all four public paths and require them to agree.
fn decode_all_paths(frame: &str) -> WsMessageV2 {
    let owned = WsMessageV2::from_bytes(frame.as_bytes()).expect("owned decode");
    let borrowed = WsMessageRef::from_bytes(frame.as_bytes()).expect("borrowed decode");
    let envelope = serde_json::from_str::<WsEnvelope>(frame)
        .expect("envelope")
        .into_message()
        .expect("envelope decode");
    let envelope_ref = serde_json::from_str::<WsEnvelopeRef>(frame)
        .expect("borrowed envelope")
        .into_message()
        .expect("borrowed envelope decode");

    let expected = (
        kind(&owned),
        owned.subscription_id(),
        owned.sequence(),
        owned.sending_ts_ms(),
    );
    assert_eq!(
        (
            borrowed.subscription_id(),
            borrowed.sequence(),
            borrowed.sending_ts_ms()
        ),
        (expected.1, expected.2, expected.3),
        "{frame}"
    );
    for other in [
        borrowed.into_owned().expect("borrowed into_owned"),
        envelope,
        envelope_ref.into_owned().expect("envelope into_owned"),
    ] {
        assert_eq!(
            (
                kind(&other),
                other.subscription_id(),
                other.sequence(),
                other.sending_ts_ms()
            ),
            expected,
            "{frame}"
        );
    }
    owned
}

#[test]
fn every_published_predictions_example_decodes_to_its_typed_variant() {
    assert_eq!(PREDICTIONS_EXAMPLES.len(), 49);
    for (name, expected_kind, frame) in PREDICTIONS_EXAMPLES {
        let message = decode_all_paths(frame);
        assert_eq!(kind(&message), *expected_kind, "{name}: {frame}");

        let raw: Value = serde_json::from_str(frame).unwrap();
        assert_eq!(
            message.sending_ts_ms(),
            raw["sending_ts_ms"].as_i64(),
            "{name}"
        );
        assert_eq!(message.sequence(), raw["seq"].as_u64(), "{name}");
        if *expected_kind != "subscribed" {
            assert_eq!(message.subscription_id(), raw["sid"].as_u64(), "{name}");
        }
    }
}

#[test]
fn every_published_perps_example_decodes_to_its_typed_variant() {
    assert_eq!(PERPS_EXAMPLES.len(), 8);
    for (name, frame) in PERPS_EXAMPLES {
        let message = MarginDataMessage::from_bytes(frame.as_bytes()).expect(name);
        let raw: Value = serde_json::from_str(frame).unwrap();
        assert_eq!(message.sending_ts_ms(), raw["sending_ts_ms"].as_i64());
        let (sid, seq) = match (*name, &message) {
            ("marketLifecycleV2", MarginDataMessage::MarketLifecycleV2(e)) => (e.sid, e.seq),
            ("indicativeOpeningPrice", MarginDataMessage::IndicativeOpeningPrice(e)) => {
                (e.sid, e.seq)
            }
            ("auction", MarginDataMessage::Auction(e)) => (e.sid, e.seq),
            ("orderGroupUpdates", MarginDataMessage::OrderGroupUpdates(e)) => (e.sid, e.seq),
            ("exchangeStatus", MarginDataMessage::ExchangeStatus(e)) => (e.sid, e.seq),
            other => panic!("unexpected decode for {name}: {other:?}"),
        };
        assert_eq!(Some(sid), raw["sid"].as_u64());
        assert_eq!(seq, raw["seq"].as_u64());
    }
}

fn example(name: &str, index: usize) -> &'static str {
    PREDICTIONS_EXAMPLES
        .iter()
        .filter(|(key, _, _)| *key == name)
        .nth(index)
        .map(|(_, _, frame)| *frame)
        .unwrap_or_else(|| panic!("no example {index} for {name}"))
}

fn perps_example(name: &str, index: usize) -> MarginDataMessage {
    let frame = PERPS_EXAMPLES
        .iter()
        .filter(|(key, _)| *key == name)
        .nth(index)
        .map(|(_, frame)| *frame)
        .unwrap_or_else(|| panic!("no perps example {index} for {name}"));
    MarginDataMessage::from_bytes(frame.as_bytes()).unwrap()
}

#[test]
fn event_finalized_owned_and_borrowed() {
    let frame = example("eventFinalized", 0);
    let WsMessageV2::Data(WsDataMessageV2::EventFinalized { sid, seq, msg, .. }) =
        decode_all_paths(frame)
    else {
        panic!("expected event_finalized")
    };
    assert_eq!((sid, seq), (Some(5), Some(11)));
    assert_eq!(msg.event_ticker, "KXBTCD-26MAY2018");
    assert_eq!(msg.finalized_ts, 1669149841);

    let WsMessageRef::Data(WsDataMessageRef::EventFinalized { msg, .. }) =
        WsMessageRef::from_bytes(frame.as_bytes()).unwrap()
    else {
        panic!("expected borrowed event_finalized")
    };
    assert!(matches!(msg.event_ticker, std::borrow::Cow::Borrowed(_)));
    assert_eq!(msg.into_owned().finalized_ts, 1669149841);

    // Both fields are required.
    for missing in [
        r#"{"type":"event_finalized","sid":5,"seq":11,"msg":{"event_ticker":"E"}}"#,
        r#"{"type":"event_finalized","sid":5,"seq":11,"msg":{"finalized_ts":1}}"#,
    ] {
        assert!(WsMessageV2::from_bytes(missing.as_bytes()).is_err());
        assert!(WsMessageRef::from_bytes(missing.as_bytes()).is_err());
    }
}

#[test]
fn milestone_updated_keeps_the_complete_public_milestone() {
    let frame = example("milestoneUpdated", 0);
    let WsMessageV2::Data(WsDataMessageV2::MilestoneUpdated { msg, .. }) = decode_all_paths(frame)
    else {
        panic!("expected milestone_updated")
    };
    assert_eq!(msg.milestone_id, "39e357c5-c153-5faf-89a2-59d1bb1edd72");
    assert_eq!(msg.last_updated_ts_us, 1796140552100001);
    assert_eq!(msg.milestone["title"], "Texas Tech at Utah");
    assert_eq!(
        msg.milestone["details"]["home_team_id"],
        "721c6368-9a6a-47f1-8fdb-302f25594b6e"
    );
    // The open object decodes into the REST milestone model.
    assert!(
        serde_json::from_value::<kalshi_fast::Milestone>(Value::Object(msg.milestone.clone()))
            .is_ok()
    );

    let WsMessageRef::Data(WsDataMessageRef::MilestoneUpdated { msg: borrowed, .. }) =
        WsMessageRef::from_bytes(frame.as_bytes()).unwrap()
    else {
        panic!("expected borrowed milestone_updated")
    };
    assert!(matches!(
        borrowed.milestone_id,
        std::borrow::Cow::Borrowed(_)
    ));
    assert_eq!(borrowed.into_owned().milestone, msg.milestone);

    let missing = r#"{"type":"milestone_updated","sid":5,"seq":11,"msg":{"milestone_id":"m","last_updated_ts_us":1}}"#;
    assert!(WsMessageV2::from_bytes(missing.as_bytes()).is_err());
    assert!(WsMessageRef::from_bytes(missing.as_bytes()).is_err());
}

#[test]
fn cover_market_lifecycle_reuses_the_lifecycle_payload() {
    let frame = example("coverMarketLifecycle", 0);
    let WsMessageV2::Data(WsDataMessageV2::CoverMarketLifecycle { sid, seq, msg, .. }) =
        decode_all_paths(frame)
    else {
        panic!("expected cover_market_lifecycle")
    };
    assert_eq!((sid, seq), (Some(16), Some(4)));
    assert_eq!(
        msg.market_ticker,
        "KXRFQRAINHOURS-35242N101831W-26DEC0106Z-12H-G0"
    );
    assert_eq!(msg.event_type, WsMarketLifecycleEventType::Determined);
    assert_eq!(msg.determination_ts, Some(1796155200));
    assert_eq!(msg.result.as_deref(), Some("no"));
    assert_eq!(msg.settlement_value.as_deref(), Some("0.0000"));
    assert!(msg.additional_metadata.is_none());

    // A `created` cover frame carries schedule, shard and price structure but
    // no additional_metadata.
    let created = r#"{"type":"cover_market_lifecycle","sid":16,"seq":1,"msg":{"market_ticker":"KXRFQRAINHOURS-X","exchange_index":0,"open_ts":1,"close_ts":2,"event_type":"created","price_level_structure":"linear_cent"}}"#;
    let WsMessageRef::Data(WsDataMessageRef::CoverMarketLifecycle { msg, .. }) =
        WsMessageRef::from_bytes(created.as_bytes()).unwrap()
    else {
        panic!("expected borrowed cover_market_lifecycle")
    };
    let msg = msg.into_owned();
    assert_eq!(msg.event_type, WsMarketLifecycleEventType::Created);
    assert_eq!(msg.exchange_index, Some(0));
    assert_eq!(msg.price_level_structure.as_deref(), Some("linear_cent"));
    assert!(msg.additional_metadata.is_none());
}

#[test]
fn market_metadata_updated_examples_surface_top_level_fields() {
    let strikes = decode_all_paths(example("marketMetadataUpdated", 0));
    let WsMessageV2::Data(WsDataMessageV2::MarketLifecycleV2 { msg, .. }) = strikes else {
        panic!("expected market_lifecycle_v2")
    };
    assert_eq!(msg.event_type, WsMarketLifecycleEventType::MetadataUpdated);
    assert_eq!(msg.strike_type.as_deref(), Some("between"));
    assert_eq!(msg.floor_strike, Some(95000.0));
    assert_eq!(msg.cap_strike, Some(95250.0));

    let subtitle = decode_all_paths(example("marketMetadataUpdated", 1));
    let WsMessageV2::Data(WsDataMessageV2::MarketLifecycleV2 { msg, .. }) = subtitle else {
        panic!("expected market_lifecycle_v2")
    };
    assert_eq!(msg.event_type, WsMarketLifecycleEventType::MetadataUpdated);
    assert_eq!(msg.yes_sub_title.as_deref(), Some("above $95,000"));
}

#[test]
fn ebattle_scores_and_matchlist_owned_and_borrowed() {
    // The AsyncAPI publishes no example for these two; the fixture follows the
    // ebattleScoresPayload schema and the channel's description of `data`.
    let scores = r#"{"type":"ebattle_scores","sending_ts_ms":1796140552692,"sid":7,"seq":3,"msg":{"event_id":"evt-1","match_id":"39e357c5-c153-5faf-89a2-59d1bb1edd72","received_at":1796140552600,"data":"{\"game\":\"esoccer\",\"status\":\"live\",\"home_score\":1,\"away_score\":0,\"live_data_delayed\":false}"}}"#;
    let WsMessageV2::Data(WsDataMessageV2::EbattleScores { sid, seq, msg, .. }) =
        decode_all_paths(scores)
    else {
        panic!("expected ebattle_scores")
    };
    assert_eq!((sid, seq), (Some(7), Some(3)));
    assert_eq!(msg.event_id, "evt-1");
    assert_eq!(msg.match_id, "39e357c5-c153-5faf-89a2-59d1bb1edd72");
    assert_eq!(msg.received_at, 1796140552600);
    let state: Value = serde_json::from_str(&msg.data).unwrap();
    assert_eq!(state["home_score"], 1);
    assert_eq!(state["live_data_delayed"], false);

    let WsMessageRef::Data(WsDataMessageRef::EbattleScores { msg: borrowed, .. }) =
        WsMessageRef::from_bytes(scores.as_bytes()).unwrap()
    else {
        panic!("expected borrowed ebattle_scores")
    };
    assert!(matches!(borrowed.match_id, std::borrow::Cow::Borrowed(_)));
    assert_eq!(borrowed.into_owned().data, msg.data);

    for field in ["event_id", "match_id", "received_at", "data"] {
        let mut frame: Value = serde_json::from_str(scores).unwrap();
        frame["msg"].as_object_mut().unwrap().remove(field);
        let bytes = serde_json::to_vec(&frame).unwrap();
        assert!(WsMessageV2::from_bytes(&bytes).is_err(), "{field}");
        assert!(WsMessageRef::from_bytes(&bytes).is_err(), "{field}");
    }

    let list = r#"{"type":"ebattle_scores_matchlist","id":4,"sid":7,"seq":4,"msg":{"match_ids":["m-1","m-2"]}}"#;
    let WsMessageV2::Data(WsDataMessageV2::EbattleScoresMatchlist { msg, .. }) =
        decode_all_paths(list)
    else {
        panic!("expected ebattle_scores_matchlist")
    };
    assert_eq!(msg.match_ids, ["m-1", "m-2"]);
    let WsMessageRef::Data(WsDataMessageRef::EbattleScoresMatchlist { msg, .. }) =
        WsMessageRef::from_bytes(list.as_bytes()).unwrap()
    else {
        panic!("expected borrowed ebattle_scores_matchlist")
    };
    assert!(
        msg.match_ids
            .iter()
            .all(|id| matches!(id, std::borrow::Cow::Borrowed(_)))
    );
    assert_eq!(msg.into_owned().match_ids, ["m-1", "m-2"]);
    let missing = r#"{"type":"ebattle_scores_matchlist","sid":7,"seq":4,"msg":{}}"#;
    assert!(WsMessageV2::from_bytes(missing.as_bytes()).is_err());
}

#[test]
fn filter_acknowledgements_report_match_index_and_underlying_lists() {
    for (field, values) in [
        ("match_ids", ["all"].as_slice()),
        ("index_ids", ["BRTI", "ETHUSD_RTI"].as_slice()),
        (
            "underlying_tickers",
            ["Metal.XAU/USD", "InterestRate.US2Y"].as_slice(),
        ),
    ] {
        let frame = serde_json::json!({"type":"ok","id":2,"sid":1,"seq":5,"sending_ts_ms":9,"msg":{field: values}})
            .to_string();
        let WsMessageV2::Ok {
            id,
            sid,
            seq,
            msg: Some(payload),
            ..
        } = decode_all_paths(&frame)
        else {
            panic!("expected ok")
        };
        assert_eq!((id, sid, seq), (Some(2), Some(1), Some(5)));
        let WsMessageRef::Ok {
            msg: Some(borrowed),
            ..
        } = WsMessageRef::from_bytes(frame.as_bytes()).unwrap()
        else {
            panic!("expected borrowed ok")
        };
        let borrowed = borrowed.into_owned();
        for payload in [payload, borrowed] {
            let expected: Vec<String> = values.iter().map(|v| v.to_string()).collect();
            assert_eq!(payload.match_ids.is_some(), field == "match_ids", "{field}");
            assert_eq!(payload.index_ids.is_some(), field == "index_ids");
            assert_eq!(
                payload.underlying_tickers.is_some(),
                field == "underlying_tickers"
            );
            assert!(payload.market_tickers.is_none() && payload.market_ids.is_none());
            let got = payload
                .match_ids
                .or(payload.index_ids)
                .or(payload.underlying_tickers)
                .unwrap();
            assert_eq!(got, expected);
        }
    }
}

#[test]
fn rfq_allowed_leg_misses_is_optional_and_never_defaulted() {
    let WsMessageV2::Data(WsDataMessageV2::Communications {
        msg: WsCommunications::RfqCreated(plain),
        ..
    }) = decode_all_paths(example("rfqCreated", 0))
    else {
        panic!("expected rfq_created")
    };
    assert_eq!(plain.allowed_leg_misses, None);

    let combo = example("rfqCreated", 1);
    let WsMessageV2::Data(WsDataMessageV2::Communications {
        msg: WsCommunications::RfqCreated(owned),
        ..
    }) = decode_all_paths(combo)
    else {
        panic!("expected rfq_created")
    };
    assert_eq!(owned.mve_collection_ticker.as_deref(), Some("KXMVE-24DEC"));
    assert_eq!(owned.allowed_leg_misses, Some(0));
    let nonzero = combo.replace(r#""allowed_leg_misses":0"#, r#""allowed_leg_misses":2"#);
    let borrowed = WsMessageRef::from_bytes(nonzero.as_bytes())
        .unwrap()
        .into_owned()
        .unwrap();
    let WsMessageV2::Data(WsDataMessageV2::Communications {
        msg: WsCommunications::RfqCreated(borrowed),
        ..
    }) = borrowed
    else {
        panic!("expected rfq_created")
    };
    assert_eq!(borrowed.allowed_leg_misses, Some(2));

    let batch = example("rfqBatchCreated", 0);
    let WsMessageV2::Data(WsDataMessageV2::Communications {
        msg: WsCommunications::RfqBatchCreated(owned),
        ..
    }) = decode_all_paths(batch)
    else {
        panic!("expected rfq_batch_created")
    };
    assert_eq!(owned.allowed_leg_misses, Some(0));
    assert_eq!((owned.legs.len(), owned.rfqs.len()), (3, 2));
    // Omitted when the rule could not be read: stays None in both paths.
    let unreadable = batch.replace(r#""allowed_leg_misses":0,"#, "");
    assert_ne!(unreadable, batch);
    for message in [
        WsMessageV2::from_bytes(unreadable.as_bytes()).unwrap(),
        WsMessageRef::from_bytes(unreadable.as_bytes())
            .unwrap()
            .into_owned()
            .unwrap(),
    ] {
        let WsMessageV2::Data(WsDataMessageV2::Communications {
            msg: WsCommunications::RfqBatchCreated(msg),
            ..
        }) = message
        else {
            panic!("expected rfq_batch_created")
        };
        assert_eq!(msg.allowed_leg_misses, None);
    }
}

#[test]
fn orderbook_snapshot_without_recorded_change_has_empty_id_and_zero_clock() {
    let WsMessageV2::Data(WsDataMessageV2::OrderbookSnapshot {
        sid,
        seq,
        sending_ts_ms,
        msg,
    }) = decode_all_paths(example("orderbookSnapshot", 1))
    else {
        panic!("expected orderbook_snapshot")
    };
    assert_eq!((sid, seq, sending_ts_ms), (Some(2), Some(3), None));
    assert_eq!(msg.market_ticker, "FED-23DEC-T3.25");
    assert_eq!(msg.market_id, "");
    assert_eq!(msg.clock, Some(0));
    assert!(msg.yes_dollars_fp.is_empty() && msg.no_dollars_fp.is_empty());

    let WsMessageRef::Data(WsDataMessageRef::OrderbookSnapshot { msg, .. }) =
        WsMessageRef::from_bytes(example("orderbookSnapshot", 1).as_bytes()).unwrap()
    else {
        panic!("expected borrowed orderbook_snapshot")
    };
    assert_eq!(msg.market_id, "");
    assert_eq!(msg.clock, Some(0));
    assert!(msg.yes_dollars_fp.is_empty() && msg.no_dollars_fp.is_empty());
}

#[test]
fn new_message_types_and_channels_have_stable_names() {
    for (msg_type, name) in [
        (WsMsgType::EventFinalized, "event_finalized"),
        (WsMsgType::MilestoneUpdated, "milestone_updated"),
        (WsMsgType::CoverMarketLifecycle, "cover_market_lifecycle"),
        (WsMsgType::EbattleScores, "ebattle_scores"),
        (
            WsMsgType::EbattleScoresMatchlist,
            "ebattle_scores_matchlist",
        ),
    ] {
        assert_eq!(msg_type.as_str(), name);
        assert_eq!(
            serde_json::from_value::<WsMsgType>(name.into()).unwrap(),
            msg_type
        );
    }

    // `subscribed` acknowledgements name the new channels.
    for (channel, name) in [
        (WsChannelV2::CoverMarketLifecycle, "cover_market_lifecycle"),
        (WsChannelV2::EbattleScores, "ebattle_scores"),
    ] {
        let frame =
            format!(r#"{{"id":1,"type":"subscribed","msg":{{"channel":"{name}","sid":9}}}}"#);
        let WsMessageV2::Subscribed {
            sid, channel: got, ..
        } = decode_all_paths(&frame)
        else {
            panic!("expected subscribed")
        };
        assert_eq!((sid, got), (Some(9), Some(channel)));
    }

    // Future message types still degrade to a raw Unknown frame with its cursor.
    let future = r#"{"type":"some_future_type","sid":3,"seq":8,"sending_ts_ms":5,"msg":{"k":1}}"#;
    let WsMessageV2::Unknown {
        msg_type,
        sid,
        seq,
        raw,
        ..
    } = decode_all_paths(future)
    else {
        panic!("expected unknown")
    };
    assert_eq!(msg_type.as_str(), "some_future_type");
    assert_eq!((sid, seq), (Some(3), Some(8)));
    assert_eq!(raw.unwrap().get(), r#"{"k":1}"#);
}

#[test]
fn perps_lifecycle_examples_carry_pre_open_sessions() {
    let MarginDataMessage::MarketLifecycleV2(halted) = perps_example("marketLifecycleV2", 0) else {
        panic!("expected lifecycle")
    };
    assert_eq!(halted.msg.market_ticker, "KXBTCPERP");
    assert_eq!(
        halted.msg.event_type,
        MarginMarketLifecycleEventType::Deactivated
    );
    assert!(halted.msg.is_deactivated && !halted.msg.is_pre_open);
    assert_eq!(halted.msg.pre_open, None);

    let MarginDataMessage::MarketLifecycleV2(pre_open) = perps_example("marketLifecycleV2", 1)
    else {
        panic!("expected lifecycle")
    };
    assert!(pre_open.msg.is_deactivated && pre_open.msg.is_pre_open);
    assert_eq!(
        pre_open.msg.pre_open,
        Some(MarginMarketPreOpen {
            start_ts_ms: 1792000840000,
            end_ts_ms: 1792000900000,
        })
    );

    let MarginDataMessage::MarketLifecycleV2(opened) = perps_example("marketLifecycleV2", 2) else {
        panic!("expected lifecycle")
    };
    assert_eq!(
        opened.msg.event_type,
        MarginMarketLifecycleEventType::Activated
    );
    assert!(!opened.msg.is_deactivated && !opened.msg.is_pre_open);
}

#[test]
fn perps_auction_and_exchange_status_examples() {
    let MarginDataMessage::IndicativeOpeningPrice(crossing) =
        perps_example("indicativeOpeningPrice", 0)
    else {
        panic!("expected indicative_opening_price")
    };
    assert_eq!((crossing.sid, crossing.seq), (14, Some(2)));
    assert_eq!(crossing.msg.market_ticker, "KXNVDAPERP");
    assert_eq!(
        crossing.msg.indicative_opening_price.as_deref(),
        Some("101.0000")
    );
    assert_eq!(crossing.msg.count, "10.00");
    assert_eq!(crossing.msg.ts_ms, 1792000860123);

    let MarginDataMessage::IndicativeOpeningPrice(not_crossing) =
        perps_example("indicativeOpeningPrice", 1)
    else {
        panic!("expected indicative_opening_price")
    };
    assert_eq!(not_crossing.msg.indicative_opening_price, None);
    assert_eq!(not_crossing.msg.count, "0.00");

    let MarginDataMessage::Auction(auction) = perps_example("auction", 0) else {
        panic!("expected auction")
    };
    assert_eq!((auction.sid, auction.seq), (14, Some(3)));
    assert_eq!(auction.msg.price, "101.0000");
    assert_eq!(auction.msg.count, "10.00");
    assert_eq!(auction.msg.ts_ms, 1792000900123);

    let MarginDataMessage::ExchangeStatus(status) = perps_example("exchangeStatus", 0) else {
        panic!("expected exchange_status")
    };
    assert_eq!((status.sid, status.seq), (3, Some(1)));
    assert_eq!(status.msg.trading_active, Some(false));
    assert_eq!(status.msg.exchange_active, None);
    assert_eq!(status.msg.ts_ms, 1733047200000);
}
