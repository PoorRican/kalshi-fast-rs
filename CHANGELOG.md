# Changelog

This file records release history for `kalshi-fast-rs`.

Release entries may include a `Compatibility` block summarizing the upstream
Kalshi docs snapshot tracked by that release.

For crate versioning policy and bump rules, see [`VERSIONING.md`](VERSIONING.md).

## [Unreleased]

## [0.12.0] - 2026-12-30

### Compatibility

- Docs snapshot: 2026-12-30
- OpenAPI: 3.43.0
- AsyncAPI: 2.0.0
- Perps OpenAPI: 0.0.1
- Perps AsyncAPI: 2.0.0
- Validated through changelog: 2026-12-30
- The fetched sources also publish December 31, January 7, January 14 and TBD entries. Their
  published schemas are covered without asserting that the future-dated behavior is deployed.

### Breaking

- [Rust API] Version bump is minor per `VERSIONING.md` ("Minor releases are for any intentional
  breaking change to the public Rust API, or any change likely to require downstream code changes
  even if it originates from upstream Kalshi churn").
- [Rust API] `KalshiEnvironment` gains the public field `rest_read_origin`; struct literals must
  set it. Every REST `GET` now goes to that origin and every write to `rest_origin`.
- [Rust API] Removed `Market::expiration_time` (use `latest_expiration_time`) and
  `Market::functional_strike`; both left the OpenAPI `Market` schema.
- [Rust API] Now `Option` and `#[deprecated]` (were required): `GetBalanceResponse::portfolio_value`,
  `GetPortfolioRestingOrderTotalValueResponse::total_resting_order_value`, `Settlement::revenue`,
  and `MultivariateEventCollection::{is_ordered, is_single_market_per_event, is_all_yes}`.
- [Rust API] New required response fields: `MarketPosition::netting_enabled` (also on
  `MarketPositionRef`); `MarginMarket::{underlying_ticker, reporting_contract_size,
  minimum_quantity}`; `MarginMarketSchedule::{is_pre_open, next_pre_open_ts, pre_open}`;
  `MarginTrade::{is_block_trade, is_auction_trade}`.
- [Rust API] `GetMarginBalanceResponse::settled_funds` is now `Option<String>` (omitted for
  subaccount-restricted keys). `MarginMarketCandlestick::ask` is now `MarginAskDistribution` with
  nullable OHLC.
- [Rust API] Enum changes: `MarginMarketStatus` drops `Closed`, adds `Finalized` and `Unknown`;
  `MarginCorporateActionStatus` drops `Lapsed`, adds `Unknown`; `MarginSubaccountType` adds
  `ManagedIsolated`, `Swaps`, `Unknown`; `PaymentType` adds `BankTransfer`, `CashVoucher`, `Points`,
  `Unknown`; `IntraExchangeInstanceTransferStatus` adds `Failed`, `Unknown`; `FCMAssetClass` adds
  `Indices`, `Energy`, `Fx`.
- [Rust API] New fields on literal-constructed request types: `CreateQuoteRequest::allowed_leg_misses`;
  `instrument_type` on `CreateMarginOrderRequest`, `AmendMarginOrderRequest`,
  `DecreaseMarginOrderRequest`, `GetFCMSubtraderRiskControlsParams` and
  `DeleteFCMSubtraderRiskControlsParams`; `GetIncentiveProgramsParams::{series_ticker, event_ticker}`
  and `GetPositionsParams::sort_by` (both `Default`).
- [Rust API] WebSocket: `WsChannelV2` adds `CoverMarketLifecycle`, `EbattleScores`; `WsMsgType`,
  `WsDataMessageV2` and `WsDataMessageRef` add `CoverMarketLifecycle`, `EventFinalized`,
  `MilestoneUpdated`, `EbattleScores`, `EbattleScoresMatchlist` (previously `Unknown`);
  `WsUpdateAction` adds `SubscribeMatches`, `UnsubscribeMatches`, `Matchlist`;
  `WsUpdateSubscriptionParamsV2` and the `ok` payloads add `match_ids`; `WsRfqCreated` and
  `WsRfqBatchCreated` add `allowed_leg_misses`; `WsLastUpdateReason` adds `Unknown`.
- [Rust API] Margin WebSocket: `MarginChannel` adds `Auction`, `ExchangeStatus`; `MarginDataMessage`
  adds `IndicativeOpeningPrice`, `Auction`, `ExchangeStatus`; `MarginLastUpdateReason` adds
  `SettlementBoundsCancel`, `Unknown`; `TradeMsg` adds required `is_block_trade`;
  `MarketLifecycleV2Msg` adds `is_pre_open`, `pre_open`; `OrderbookDeltaMsg`, `FillMsg` and
  `UserOrderMsg` add `subaccount_type`.

### Deprecated

- [Rust API] `#[deprecated]` on fields the OpenAPI flags `deprecated: true`: the cent fields listed
  under Breaking; `Settlement::value`; `Order::{side, action}`, `Fill::{side, action}`,
  `Trade::taker_side`; `EventData::category`; `GetEventResponse::markets`;
  `MultivariateEventCollection::associated_event_tickers`; `Market::{title, subtitle}`.
- [Rust API] `KalshiEnvironment::warp_ws_url()` / `margin_warp_ws_url()`: use `user_ws_url()` /
  `margin_user_ws_url()`.

### Added

- [Rust API] `KalshiEnvironment::rest_read_origin`, `with_rest_origin()`, `user_ws_url()`,
  `margin_user_ws_url()`.
- [Rust API] Predictions endpoints: `get_order_group_multipliers`, `update_order_group_multiplier`,
  `get_quote_stats`, `cancel_block_trade_proposal`, `reject_block_trade_proposal`,
  `create_weather_point_market`, `get_weather_point_availability`,
  `create_concert_cancellation_market`, `get_concert_cancellation_availability`, `get_concerts`,
  `search_concerts`, `get_incentive_schedules`, `get_dlp_programs`.
- [Rust API] Perps endpoints: `get_margin_corporate_action_payment_history`,
  `create_margin_fcm_position_transfer`, `get_fcm_im_cap`, `update_fcm_im_cap`, `delete_fcm_im_cap`.
- [Rust API] `MarginOrderQuery` (subaccount + `instrument_type`) on margin order cancel and
  order-group delete/reset/trigger/limit, and `GetMarginMarketsParams` (`status`, `tickers`) on
  `get_margin_markets`; existing `Option<u32>` / `Option<MarginMarketStatus>` arguments still compile.
- [Rust API] New optional response fields: `portfolio_value_dollars`,
  `total_resting_order_value_dollars`, `Settlement::{revenue_dollars, value_dollars}`,
  `allowed_leg_misses` (markets, RFQs, collections), `ApiKey::key_type`,
  `IncentiveProgram::{series_ticker, event_ticker}`, `MarginOrder::subaccount`,
  `MarginMarket::{expiration_ts, taker_long_volume_24h, taker_short_volume_24h, image_url}`,
  exit-trigger slippage caps, corporate-action `halts_trading`/`halt_time`/`reopen_time`/
  `adjust_mark_price`, `MarginMarketScheduleDetails::kalshi_trading_schedule`.
- [Rust API] WebSocket messages `event_finalized`, `milestone_updated`, `cover_market_lifecycle`,
  `ebattle_scores`, `ebattle_scores_matchlist`; margin `indicative_opening_price`, `auction`,
  `exchange_status`.
- [Tests] Replay of every example published in both AsyncAPI documents; read/write origin routing.

### Changelog mapping (since 2026-11-02)

REST hosts and transport
- Dec 23/28 "Move all REST GET requests to the new read endpoints" and the demo (Dec 28) and
  production (Jan 14) cutoffs: `rest_read_origin` routing above.
- Nov 12 user hosts for fill and order updates; `warp-ws` deprecated: URL helpers above.
- Nov 19 rate-limit response headers; Dec 3 `X-Retry-After` on `quote_timed_out`: no change needed;
  the client does not surface response headers (see `docs/spec-parity.md`).
- Nov 12 `Cache-Control` on market and event reads; Nov 19 NUL/invalid UTF-8 returns 400: no change
  needed; server behavior only.
- Dec 17 error bodies declared under `error`; Dec 10 newly declared 4xx/429 responses: no change
  needed; the error parser already accepts wrapped and flat bodies. `Deposit.type`/`Withdrawal.type`
  additions from that entry: `PaymentType` above.

Predictions REST
- Nov 5 `netting_enabled` on positions: required field above.
- Nov 5 `KXRFQ` markets left out of unscoped listings; Nov 19 `expected_expiration_time` capped:
  no change needed; server behavior only.
- Nov 19 `expiration_time` removed from markets; Dec 17 `functional_strike` removed: removed.
- Dec 17 `strike_period` omitted when unused: no change needed; already `Option`.
- Dec 17 deprecation flags on collections and `GetEventResponse.markets`: `#[deprecated]` above.
- Nov 12 `key_type` on API keys: `ApiKey::key_type`.
- Nov 12 weather point markets; Nov 19 no grid snapping; Nov 26 `end_date`, `max_window_days`/
  `max_window_hours`, location time zone, per-account creation limit: endpoints and types above.
- Nov 19 concert cancellation endpoints; Nov 26 seven-day rule and resolution rules: endpoints
  above. Kalshi documents these markets as not live.
- Nov 19 `GET /incentive_schedules` and incentive program filters; Dec 10 `GET /dlp_programs`: added.
- Nov 26 `sort_by=event_ticker` on positions: `GetPositionsParams::sort_by`.
- Nov 26 `GET /historical/fills` accepts up to 100 tickers: documented on the existing string field.
- Nov 26 `side` validation codes; Nov 12 `insufficient_shard_balance` details; Dec 24
  `DECREASE_POSITION_ONLY` message and `409 order_in_progress`; Dec 3 `invalid_parameters` details:
  no change needed; error codes pass through as strings.
- Dec 3 `value_dollars`/`revenue_dollars` on settlements, `portfolio_value_dollars`,
  `total_resting_order_value_dollars`: added; cent fields deprecated.
- Dec 3 `status: failed` on intra-exchange transfers: enum above.
- Dec 3 `is_ordered` always false: deprecated above.
- Dec 4 `allowed_leg_misses` on combo markets, RFQs and quotes; Dec 10 on collections: added.
- Dec 10 quote burst and `GET /communications/quotes/stats`: `get_quote_stats`.
- Dec 10 `rfq_creation_blocked`; Nov 12 `open_rfq_limit_exceeded`/`rfq_market_not_open`; Dec 24
  `rfq_cost_exceeds_limit`, RFQ detail access; Nov 26 obscured creator IDs on `KXRFQ` RFQs; Dec 31
  post-only quote crossing: no change needed; server behavior and error codes only.
- Dec 10 amend `price` optional, superseded by Dec 24 "send both count and price": no change
  needed; the YAML requires both.
- Dec 17 order group multipliers: endpoints above.
- Dec 17 `limit` clamped on RFQs, quotes and collections: no change needed; callers follow `cursor`.
- Dec 17 lookback shortening to 35 days; Dec 24 Cancel All limit: no change needed.
- Dec 24 `points` deposit type: `PaymentType::Points`.
- Dec 31 post-only cross cancels omitted from GET endpoints: no change needed; 404 passes through.
- Dec 31 RFQ batch limits (two entries): no change needed; RFQ batch REST operations are
  `x-excluded`, and WebSocket batch children are unbounded `Vec`s.
- Jan 7 self-clearing `intra_exchange_instance_transfer`: no change needed; request shape unchanged.
- Nov 12 balance documentation; Nov 12 MCP read access (two entries): no change needed.

Perps REST
- Nov 5 price band changes sides; Nov 19 overnight equities band; Nov 27 and Dec 15 decimal order
  entry dates: no change needed.
- Nov 11 `minimum_quantity`; Dec 3 `expiration_ts`, `taker_long_volume_24h`/`taker_short_volume_24h`;
  Dec 10 `reporting_contract_size`, `tickers` filter: `MarginMarket` and `GetMarginMarketsParams`.
- Nov 12 `settled_funds` optional for subaccount-restricted keys: now `Option`.
- Nov 19 `swaps` and Dec 3 `managed_isolated` subaccount types: enum above, plus `instrument_type`.
- Nov 26 corporate action payment history: endpoint above.
- Nov 26 `take_profit_already_breached`/`stop_loss_already_breached`: no change needed.
- Dec 17 exit trigger slippage caps: request and response fields above.
- Dec 17 `subaccount` on margin orders: `MarginOrder::subaccount`.
- Dec 31 corporate action `halts_trading`, `halt_time`, `reopen_time`, `adjust_mark_price`: added as
  optional (absent in production on Dec 30); 30-day window: no change needed; removed status
  value: `Lapsed` removed.
- Dec 31 six-decimal `funding_amount`: no change needed; already a string.
- TBD pre-open schedule fields, `is_auction_trade`: added (production already returns them).
- TBD `stock_perps_application_required`/`stock_perps_confirmation_required`, `market_deactivated`
  exit trigger reason: no change needed.

WebSocket
- Nov 5 `KXRFQ` markets left out of unscoped subscriptions, `update_interval_ms`: no change needed;
  the interval was already supported.
- Nov 12 `ebattle_scores` channel: channel, messages and `subscribe_matches` added.
- Nov 12 margin lifecycle on trading hours: no change needed.
- Nov 19 empty `market_id`/`clock` 0 snapshots; Dec 31 zero and negative spread levels: no change
  needed; covered by new tests.
- Nov 19 `SettlementBoundsCancel`: added to `MarginLastUpdateReason`.
- Dec 3 `milestone_updated`; Dec 10 `event_finalized`: added.
- Dec 3 `managed_isolated` on margin order, fill and delta messages: `subaccount_type` added.
- Dec 4 `allowed_leg_misses` on `rfq_created`/`rfq_batch_created`: added.
- Dec 31 `PostOnlyCrossCancel` on `user_orders`: no change needed; already present.
- TBD margin `auction` channel and lifecycle `is_pre_open`/`pre_open`: added.
- Dec 3 SBE v1 and Dec 24 SBE v2 binary subprotocols: no change needed; the client speaks JSON,
  which remains the default.

Not implemented surfaces (no change needed)
- FIX: Nov 5 mass cancel, Nov 12 `MDExecID` and security status cost, Nov 26 listener sessions,
  Dec 3 RFQ batch messages, `RFQBatchId` and sharding, Dec 10 `AllocAccount`, security status
  snapshot and Tag 58 reasons, Dec 17 `IMMEDIATE_OR_CANCELLED`, Dec 24 Cancel/Replace fields.
- Clearing Member API: Nov 5 `_fp` fields, Jan 7 settlement balances.

## [0.11.0] - 2026-11-03

### Compatibility

- Docs snapshot: 2026-11-03
- OpenAPI: 3.35.0
- AsyncAPI: 2.0.0
- Perps OpenAPI: 0.0.1
- Perps AsyncAPI: 2.0.0
- Validated through changelog: 2026-11-02

### Breaking

- [Rust API] Version bump is minor per `VERSIONING.md` (pre-1.0: a change likely to require downstream
  code changes is a minor release, even when it originates from upstream churn).
- [Rust API] `no_sub_title` on `WsMarketLifecycleAdditionalMetadata`/`Ref` is now `Option` (was
  `String`/`Cow`), because Kalshi deprecated it (equal to `yes_sub_title`) and it may be dropped.
- [Rust API] Owned and borrowed WebSocket `trade.taker_side`, `trade.ts`, `ticker.ts`,
  `ticker.time`, `fill.side`, `fill.action`, `fill.purchased_side`, `fill.ts`,
  `user_order.side`, and `user_order.is_yes` are now `Option`; omitted and null
  deprecated fields decode as `None`.
- [Rust API] `MarginMarket::exchange_index` is now `Option<u32>` (was `u32`); Perps ignores it.

### Deprecated

- [Rust API] `#[deprecated]`: `Market::no_sub_title` and the WS lifecycle metadata `no_sub_title`
  (use `yes_sub_title`); Perps `exchange_index` on `MarginMarket`, order-group request/response types,
  and `ApplyMarginSubaccountTransferRequest`.
- [Rust API] WebSocket `trade.taker_side` → `taker_outcome_side`; `fill.side`,
  `fill.action`, `fill.purchased_side`, `user_order.side`, and `user_order.is_yes` →
  `outcome_side` / `book_side`.
- [Rust API] WebSocket `ticker.ts`, `ticker.time`, `trade.ts`, `fill.ts`, and
  `orderbook_delta.ts` → `ts_ms`; `user_order.created_time`, `last_update_time`,
  and `expiration_time` → `created_ts_ms`, `last_updated_ts_ms`, and
  `expiration_ts_ms`, respectively. Omitted user-order legacy timestamps decode as `None`.

### Added

- [Rust API] `KalshiEnvironment::warp_ws_url()` / `margin_warp_ws_url()` for the new low-latency
  `warp-ws` hosts, which serve only `fill` and `user_orders` (other channels return error code 8).

### Changelog mapping (since 2026-10-29)

- Nov 2 "Market no_sub_title deprecated": deprecated + optional as above.
- [Upstream] [Kalshi changelog](https://docs.kalshi.com/changelog.md): April 15
  deprecated legacy WebSocket timestamps; May 6 deprecated legacy direction fields;
  the published November 5 entry deprecates `no_sub_title`.
- Nov 2 "Higher Perps Write budgets": server-side budgets, no change needed. Order groups spanning any
  Perps market and `exchange_index` deprecation: see Deprecated above.
- Nov 2 "Dedicated hosts for fill and order updates": additive URL helpers above.
- Oct 30 "Fixed-point dollar fields in the Clearing Member API": no change needed; `/klear-api/v1` is not implemented.
- Oct 29 "market_closed is now market_inactive": no change needed; neither string appears in any spec
  (`MarginMarketStatus` already `inactive`), and the crate has no such enum value.
- Oct 29 "Exit trigger market deactivation reason": no change needed; `ExitTriggerReason::MarketDeactivated` exists.

## [0.10.0] - 2026-11-02

### Compatibility

- Docs snapshot: 2026-11-02
- OpenAPI: 3.35.0
- AsyncAPI: 2.0.0
- Perps OpenAPI: 0.0.1
- Perps AsyncAPI: 2.0.0
- Validated through changelog: 2026-10-29
- The fetched sources also publish November 5 and TBD entries. Their published schemas are
  covered without asserting that the future-dated behavior is deployed. Settlement floors
  remain explicitly unlaunched in Kalshi's settlement-bounds guide.

### Breaking

- [Rust API] Prepare `0.10.0` as a clean cutover to current fixed-point and shard-aware
  request/response models. Removed upstream fields are no longer exposed as optional
  compatibility fields.
- [Rust API] Removed legacy V1 order mutations, exchange announcements, and multivariate
  lookup operations/types. Use V2 event orders and the current multivariate create operation.
  Quote detail, deletion, acceptance, and confirmation now require the RFQ ID and use the
  canonical nested RFQ quote paths instead of deprecated unnested aliases.
- [Rust API] Balance, API-key listing, event detail, series detail, subaccount creation,
  order-group operations, and scoped order amendments/decreases have updated parameters.
  Market/position event filters are singular; order event and fill-market filters follow
  their documented CSV contracts.
- [Rust API] Current REST trades, orders, fills, and accounting responses use the published
  normalized direction, fixed-point, shard, and required-field shapes. Subaccount transfer
  history uses `transfers`; historical candles retain their distinct unsuffixed dollar fields.
- [Rust API] WebSocket channel/message enums and subscription/envelope structs gain current
  feed variants, send timestamps, pricing/conflation controls, and underlying selections.
  Update exhaustive matches and struct literals accordingly.

### Added

- [WebSocket] `WsReconnectConfig::connect_timeout` bounds each connect attempt (TCP, TLS and the
  WebSocket handshake). A timed-out attempt returns `websocket connect timed out after <duration>` and
  goes through the normal reconnect and backoff path. Default `None` keeps the previous unbounded
  behavior. Adding the field is breaking for struct literals without `..Default::default()`.
- [WebSocket] Each connect attempt signs a fresh `KALSHI-ACCESS-TIMESTAMP` immediately before the
  handshake request is sent, so reconnects after a stalled connect no longer reuse a stale signature.
- [Rust API] Added Ed25519 PKCS#8 authentication alongside RSA PKCS#8/PKCS#1. Signing keys are
  parsed and retained once; `KalshiAuth` clones share them and debug output excludes key material.
- [REST] Added historical positions, ledger histories, shard transfers and allocation controls,
  event fee changes, canonical RFQ quote operations, block-trade proposals, weather/event live
  data, API-tier progress/upgrade, and current event-contract FCM operations.
- [REST] Expanded perps coverage with exit triggers, corporate actions, premium-index history,
  multi-orderbooks, schedules, fee rates, cancellation, and FCM risk controls.
- [WebSocket] Added typed CF Benchmarks 5 Hz and Pyth feeds, current communications notifications,
  orderbook clocks, transmission timestamps, and margin corporate-action/lifecycle messages.
- [WebSocket] Exposed published `use_yes_price`, `update_interval_ms`, communications
  `user_filter`, and Pyth underlying-selection controls without opting existing subscriptions
  into different pricing or conflation modes.

### Fixed

- [WebSocket] Application commands and reconnect replay now share command-ID
  allocation, preventing a new command sent before replay acknowledgements from
  replacing a pending replay. Both direct and background readers preserve streams
  across subsequent reconnects.
- [WebSocket] Split multi-channel acknowledgements retain channel-specific options
  only on their owning channels. Both active and partially acknowledged requests
  replay without leaking communications sharding or orderbook conflation options.
  The channel-independent `skip_ticker_ack` preference is preserved on every replay.

### Tests

- [Tests] Mock-server tests for connect timeout with a retry that succeeds, fresh signature timestamps
  per attempt, keepalive silence within the pong window not disconnecting, and silence past the window
  disconnecting with the keepalive cause.
- [Tests] Added regressions for RSA/Ed25519 signing, current fixed-point and
  required/nullable response shapes, historical-position pagination, nested RFQ
  operations, subscription validation/replay, and owned/borrowed WebSocket payloads.


## [0.9.2] - 2026-10-19

### Fixed

- [WebSocket] Disconnect errors carry their cause. A reconnect triggered by a transport error reports
  that error in `WsEvent::Disconnected` (and as the final error after retries are exhausted) instead
  of the generic `websocket disconnected`.
- [WebSocket] Peer Close frames report the close code and reason (for example
  `websocket closed by peer: code 1011 reason "backpressure: queue full"`) instead of `websocket closed`.
- [WebSocket] A keepalive deadline no longer declares a socket dead while a pong is already buffered
  behind an outgoing send that blocked past the deadline. The reader drains one buffered frame before
  timing out. The keepalive timeout message names the pong timeout.

### Tests

- [Tests] Added deterministic mock-server tests for keepalive blackholes reporting a cause, peer Close
  code and reason reporting, and a stalled consumer not triggering keepalive disconnect.

### Compatibility

- Error text only. Consumers that match on the previous error strings must update. No public API
  change.

## [0.9.1] - 2026-09-29

### Fixed

- [WebSocket] Defer subscription tracking mutations until acknowledgment frames arrive (`subscribed`,
  `unsubscribed`, `ok`, `error`). Commands sent over the wire record desired pending state before
  transmission with rollback on local send failure, preventing dropped subscriptions on fast ACKs
  and keeping reconnect replay aligned with caller intent.
- [WebSocket] `GetSnapshot` and `Indexlist` subscription updates are non-mutating and no longer
  accumulate pending entries in the tracker.
- [WebSocket] Subscription errors (`error` control frames) cancel pending subscribe, unsubscribe, and
  update intents.
- [WebSocket] Reconnect replay applies pending updates in ascending command-id order and folds pending
  unsubscribes before re-subscribing.

### Tests

- [Tests] Added ACK-deferred tracker tests covering update application on `ok`, rollback on send error,
  unsubscribe on ACK, resubscribe folding, error-ACK intent cancellation, non-recording of
  non-mutating updates, and raw control message parsing for `ok`, `error`, and `unsubscribed` frames.
## [0.9.0] - 2026-09-29

### Breaking

- [Rust API] `WsReconnectConfig` gains the public `ping_interval` and `pong_timeout` fields.
  Downstream exhaustive struct literals must add `..Default::default()` or provide both fields.

### Added

- [WebSocket] Added opt-in background-reader keepalive pings with a configurable inbound-frame
  timeout. Keepalive is disabled by default.
- [WebSocket] The background reader now exits promptly when its event receiver is dropped while
  idle.

### Fixed

- [WebSocket] Reject zero keepalive intervals and zero pong timeouts when keepalive is enabled,
  avoiding Tokio interval panics and immediate timeout loops.

### Tests

- [Tests] Added keepalive ping, timeout/reconnect, default-disabled, zero-duration validation, and
  idle receiver-close coverage.

## [0.8.0] - 2026-09-28

### Compatibility

- Docs snapshot: 2026-09-28
- OpenAPI: 3.20.0
- AsyncAPI: 2.0.0
- Perps OpenAPI: 0.0.1
- Perps AsyncAPI: 2.0.0
- Validated through changelog: 2026-09-28

### Breaking

- [Rust API] `KalshiEnvironment` gains `margin_ws_url`; downstream exhaustive struct literals must
  provide the margin WebSocket endpoint.
- [Rust API] `KalshiWsClient` and `KalshiWsLowLevelClient` are now aliases of generic protocol
  client types.
- [Rust API] `WsEvent`, `WsEventReceiver`, and `WsTimedEvent` gain a defaulted message type
  parameter for protocol-specific events.

### Added

- [Rust API] Added generic event-contract and margin WebSocket protocol clients and perps/margin
  REST and WebSocket support.
- [Rust API] Added generic reader support for raw and owned event-contract and margin messages.

### Fixed

- [WebSocket] Restored raw reader mode, receiver-close handling, and single-parse owned frames.
- [WebSocket] Preserved direct-path reconnect behavior for both transport and message parse errors.

### Tests

- [Tests] Added raw and owned reader coverage for subscription tracking and malformed frames.

## [0.7.1] - 2026-09-29

### Compatibility

- Docs snapshot: 2026-06-08
- OpenAPI: 3.20.0
- AsyncAPI: 2.0.0
- Validated through changelog: 2026-06-08

### Added

- [Rust API] Added the opt-in `timed-reader` feature for pre-handoff WebSocket event timing. The
  feature is disabled by default.


### Tests

- [Tests] Fixed the `ListSubscriptions` test patterns to account for the `sid` and `seq` fields
  added to the public message variants.

## [0.7.0] - 2026-08-12

### Compatibility

- Docs snapshot: 2026-06-08
- OpenAPI: 3.20.0
- AsyncAPI: 2.0.0
- Validated through changelog: 2026-06-08

### Fixed

- [Rust API] Preserved Kalshi WebSocket subscription cursor metadata on unknown frames in both
  owned and borrowed parsing paths. `WsMessageV2::subscription_id()` / `.sequence()` and
  `WsMessageRef::subscription_id()` / `.sequence()` now return unknown-frame `sid` / `seq`.

### Breaking

- [Rust API] All public `WsMessageV2` and `WsMessageRef` control and `Unknown` variants carry
  `sid` and `seq`. Downstream constructors and exhaustive matches must supply or handle the new
  fields (or use `..`). Consumers accounting for the per-subscription cursor MUST use
  `subscription_id()` and `sequence()` rather than matching message variants.


## [0.6.0] - 2026-06-08

### Compatibility

- Docs snapshot: 2026-06-08
- OpenAPI: 3.20.0
- AsyncAPI: 2.0.0
- Validated through changelog: 2026-06-08

**Changelog entries since 0.5.0 watermark (2026-06-04) and disposition:**

| Entry | Action |
|---|---|
| Margin fee-tier returns active rates (2026-06-03/11) | No code change — exchange bug fix only |
| Perps volume/OI notional fields on margin markets (2026-06-05/11) | No code change — margin market types not in crate |
| Tick size on `GET /margin/markets` (2026-06-03/11) | No code change — margin market types not in crate |
| Automated API rate-limit tiers / grants (2026-06-06) | **Breaking** — replaced `GetAccountApiLimitsResponse`; added `BucketLimit`, `ApiUsageLevelGrant`; added `GET /account/endpoint_costs` (`get_account_endpoint_costs`, `GetAccountEndpointCostsResponse`, `EndpointTokenCost`) |
| Fractional contract quantities for RFQs (2026-05-26/2026-06-11) | No code change — `contracts_fp` already present in `CreateRfqRequest` |
| Legacy order endpoints cost 10× rate-limit tokens (2026-06-04) | No code change — operational rate-limit change only |
| Post Only Cross Cancel `last_update_reason` value (2026-06-04) | No code change — `last_update_reason` not modeled in `Order`; tolerated by existing `extra` flatten if present |
| Transfer-scoped API key permissions (2026-06-03) | No code change — scopes stored as `Vec<String>` already |
| Block trade indicators on public trade endpoints (2026-05-29/2026-06-01) | Added `is_block_trade` to `Trade` and `GetTradesParams` |
| V2 event-order endpoints (`/portfolio/events/orders/*`) | Added all V2 types and six new `KalshiRestClient` methods |
| `cfbenchmarks_value` AsyncAPI channel | Added full channel, subscription, and message support |
| `FeeType::quadratic_with_maker_fees` | Added `QuadraticWithMakerFees` variant to `FeeType` enum |

### Added

- [Rust API] Added `is_block_trade: bool` (with `#[serde(default)]`) to the public REST `Trade`
  struct (2026-05-29). Defaults to `false` for payloads predating the flag.
- [Rust API] Added `is_block_trade: Option<bool>` filter to `GetTradesParams` so callers can filter
  by block-trade status on `GET /markets/trades` and `GET /historical/trades`.
- [Rust API] Added all V2 event-order types and six new `KalshiRestClient` methods for the lower-cost
  `/portfolio/events/orders/*` endpoints: `create_order_v2`, `cancel_order_v2`, `amend_order_v2`,
  `decrease_order_v2`, `batch_create_orders_v2`, `batch_cancel_orders_v2`. These endpoints use a
  single price + `BookSide` instead of separate yes/no prices.
  New request/response types: `CreateOrderV2Request`, `CreateOrderV2Response`,
  `CancelOrderV2Params`, `CancelOrderV2Response`, `AmendOrderV2Request`, `AmendOrderV2Response`,
  `DecreaseOrderV2Request`, `DecreaseOrderV2Response`, `BatchCreateOrdersV2Request`,
  `BatchCreateOrderV2OrderResponse`, `BatchCreateOrdersV2Response`,
  `BatchCancelOrderV2RequestOrder`, `BatchCancelOrdersV2Request`,
  `BatchCancelOrderV2OrderResponse`, `BatchCancelOrdersV2Response`.
- [Rust API] Added `BucketLimit` and `ApiUsageLevelGrant` structs (2026-06-06). `BucketLimit` holds
  `refill_rate: i64` and `bucket_capacity: i64`. `ApiUsageLevelGrant` holds `exchange_instance`,
  `level`, `source: String`, and `expires_ts: Option<i64>` (absent for non-expiring grants).
- [Rust API] Added `get_account_endpoint_costs()` method and `GetAccountEndpointCostsResponse` /
  `EndpointTokenCost` structs for the new public `GET /account/endpoint_costs` endpoint, which lists
  API v2 endpoints whose token cost differs from the default cost.
- [Rust API] Added CF Benchmarks subscription-update support so the documented post-subscribe
  workflow is reachable: `WsUpdateAction::SubscribeIndices` / `UnsubscribeIndices` / `Indexlist`
  variants and an `index_ids: Option<Vec<String>>` field on `WsUpdateSubscriptionParamsV2`. The
  subscription tracker now folds index add/remove updates into the resubscribe state, and
  `validate_update` enforces that index actions carry no market targets and that
  `subscribe_indices` / `unsubscribe_indices` include `index_ids`.
- [Rust API] Added `FeeType::QuadraticWithMakerFees` variant (serialized
  `quadratic_with_maker_fees`). `FeeType` now also carries an `#[serde(other)] Unknown` catch-all
  so unknown future variants never panic.
- [Rust API] Added full `cfbenchmarks_value` channel support:
  - `WsChannelV2::CfbenchmarksValue` variant
  - `index_ids: Option<Vec<String>>` parameter on `WsSubscriptionParamsV2` (use `["all"]` for all
    indices)
  - `WsMsgType::CfbenchmarksValue` and `WsMsgType::CfbenchmarksValueIndexlist` variants
  - New types `WsCfBenchmarksValue`, `WsCfBenchmarksValueRef`, `WsCfBenchmarksAvgData`,
    `WsCfBenchmarksIndexList`, `WsCfBenchmarksIndexListRef` in `ws::types::messages::cfbenchmarks`
  - `WsDataMessageV2::CfbenchmarksValue` and `WsDataMessageV2::CfbenchmarksValueIndexlist` variants
    routed through both the wire and envelope parse paths


### Changed

- [Rust API] `GetAccountApiLimitsResponse` now reflects the current OpenAPI shape: nested
  `read: BucketLimit` and `write: BucketLimit` objects plus `grants: Vec<ApiUsageLevelGrant>`.
  The old flat `read_limit: i64` / `write_limit: i64` fields are removed.

### Breaking

- [Rust API] `GetAccountApiLimitsResponse` field layout changed (automated API rate-limit tiers,
  2026-06-06). Replace `resp.read_limit` → `resp.read.refill_rate` (or `.bucket_capacity`) and
  `resp.write_limit` → `resp.write.refill_rate`. The `grants` field is new; downstream exhaustive
  struct destructuring must add it.
- [Rust API] `WsUpdateAction` gained `SubscribeIndices`, `UnsubscribeIndices`, and `Indexlist`
  variants, and `WsUpdateSubscriptionParamsV2` gained an `index_ids` field. Downstream code with
  exhaustive matches over `WsUpdateAction` or struct-literal construction of
  `WsUpdateSubscriptionParamsV2` must be updated.



## [0.5.0] - 2026-05-29

### Compatibility

- Docs snapshot: 2026-05-29
- Validated through changelog: 2026-06-04

### Added

- [Rust API] Added `BookSide` enum (`Bid` | `Ask` | `Unknown`) to `types.rs` for the normalized
  `book_side` field added to order/fill responses on 2026-05-07.
- [Rust API] Added `outcome_side: Option<YesNo>` and `book_side: Option<BookSide>` fields to
  `Order`, `Fill`, `WsFill`, `WsFillRef`, and `WsUserOrder`. These are the normalized direction
  fields Kalshi added on 2026-05-07 (`bid` ≡ `yes`, `ask` ≡ `no`).
- [Rust API] Added `taker_outcome_side: Option<TradeTakerSide>` and `taker_book_side:
  Option<BookSide>` to the public `Trade` (REST) and `WsTrade` / `WsTradeRef` (WebSocket) objects,
  matching the normalized taker-direction fields added to trade responses on 2026-05-07.
- [Rust API] Added `balance_dollars: Option<FixedPointDollars>` to `GetBalanceResponse` for the
  centi-cent precision balance field added on 2026-05-28 (direct members only).
- [Rust API] Added `subaccount: Option<u32>` to `CreateOrderGroupResponse` for the field added on
  2026-05-07 (0 = primary, 1–32 = subaccount).
- [Rust API] Added `rfq_user_filter: Option<String>` to `GetQuotesParams` for the filter parameter
  added on 2026-05-07. Pass `"self"` to restrict to quotes on the authenticated user's RFQs.
- [Rust API] Added `WsMarketLifecycleEventType::MetadataUpdated` variant for the new lifecycle event
  type added on 2026-05-11, fired when market metadata (name, title, subtitles) changes.
- [Rust API] Surfaced the top-level `metadata_updated` payload values on `WsMarketLifecycleV2` /
  `WsMarketLifecycleV2Ref`: added `floor_strike: Option<f64>` and `yes_sub_title: Option<String>`
  (per AsyncAPI these appear at the top level only on `metadata_updated`, distinct from the
  `additional_metadata.*` copies emitted on creation), plus a top-level flatten `extra` map so other
  conditional lifecycle keys are no longer silently discarded.
- [Rust API] Added the `event_fee_update` WebSocket message: new `WsEventFeeUpdate` /
  `WsEventFeeUpdateRef` types, a `WsMsgType::EventFeeUpdate` variant, and
  `WsDataMessageV2::EventFeeUpdate` / `WsDataMessageRef::EventFeeUpdate` variants. This message is
  delivered on the existing `market_lifecycle_v2` channel and carries `event_ticker`,
  `fee_type_override`, and `fee_multiplier_override` (both overrides `null` when cleared).
  Previously these messages surfaced as `WsMessageV2::Unknown`.
- [Rust API] Added the spec-required `ts_ms` (matching-engine timestamp, ms) to `WsOrderGroupUpdate`
  and `WsOrderGroupUpdateRef`, which were previously dropping the field.
- [Rust API] Added `get_margin_fee_tiers()` method and `GetMarginFeeTiersResponse` struct for the
  `GET /margin/fee_tiers` endpoint. The response uses `maker_fee_rates` / `taker_fee_rates` (market
  ticker → decimal fee rate maps, fee = `notional * rate`).
- [Tests] Added `ws_fill_normalized_fields_parse` test covering the new `outcome_side` / `book_side`
  fields on `WsFill`.

### Changed

- [Rust API] Updated `KalshiEnvironment::demo()` and `KalshiEnvironment::production()` to use the
  dedicated external API hosts introduced on 2026-05-07. REST hosts: `external-api.demo.kalshi.co` /
  `external-api.kalshi.com`. WS hosts: `external-api-ws.demo.kalshi.co` /
  `external-api-ws.kalshi.com`. The old hosts (`demo-api.kalshi.co`, `api.elections.kalshi.com`)
  are no longer used.

### Breaking

- [Rust API] `Order.side` changed from `YesNo` to `Option<YesNo>`. The `side` field was deprecated
  by Kalshi on 2026-05-07 and removed ~2026-05-28. Downstream code must use `outcome_side` (or
  handle `None`).
- [Rust API] `Order.action` changed from `BuySell` to `Option<BuySell>`. Same deprecation/removal
  timeline as `Order.side`. Use `book_side` instead.
- [Rust API] `Fill.side` changed from `YesNo` to `Option<YesNo>` for the same reason.
- [Rust API] `Fill.action` changed from `BuySell` to `Option<BuySell>` for the same reason.
- [Rust API] `WsFill.side` changed from `YesNo` to `Option<YesNo>` for the same reason.
- [Rust API] `WsFill.action` changed from `BuySell` to `Option<BuySell>` for the same reason.
- [Rust API] `Trade.taker_side` and `WsTrade.taker_side` changed from `TradeTakerSide` to
  `Option<TradeTakerSide>`. The `taker_side` field was deprecated on 2026-05-07 in favor of
  `taker_outcome_side` / `taker_book_side`. Downstream code must handle `None`.
- [Rust API] `KalshiEnvironment::demo()` and `KalshiEnvironment::production()` now point to the new
  dedicated external API hostnames. Code that hard-coded the old host strings must update.
- [Upstream] `GET /margin/fee_tiers` response no longer returns `maker_fee_tiers` /
  `taker_fee_tiers` tier-name maps; it now returns `maker_fee_rates` / `taker_fee_rates` decimal
  maps. `GetMarginFeeTiersResponse` was added with the new shape (no old shape existed in this
  crate).


## [0.4.0] - 2026-04-18

### Compatibility

- Docs snapshot: 2026-04-18
- OpenAPI: 3.13.0
- AsyncAPI: 2.0.0
- Validated through changelog: 2026-04-16

### Added

- [Rust API] Added REST helpers for current Kalshi endpoints and aliases, including `get_market_orderbooks`, `get_trades_historical`, `get_fills_historical`, `get_live_data_by_milestone`, `get_game_stats`, and `get_market_candlesticks_historical`.
- [Rust API] Added current OpenAPI fields used by the refreshed docs, including `occurrence_datetime` on event and market payloads, `series_ticker` on historical market filters, and fixed-point quote contract fields.
- [Docs] Added `VERSIONING.md` plus repo guidance that points refresh work at the live Kalshi docs, changelog RSS, OpenAPI, and AsyncAPI documents instead of checked-in spec snapshots.

### Changed

- [Rust API] Restored `GetOrderQueuePositionsParams` to the current OpenAPI behavior by allowing unfiltered queue-position requests.
- [Rust API] Migrated the WebSocket public surface to the current V2 contract, including `WsChannelV2`, `WsMessageV2`, `WsDataMessageV2`, `WsSubscriptionParamsV2`, and the `subscribe_v2` / `unsubscribe_v2` / `update_subscription_v2` / `start_reader_v2` / `next_event_v2` methods.
- [Rust API] Aligned authenticated REST response structs with the current OpenAPI fixed-point contract for `Order`, `Trade`, `Fill`, `Settlement`, `MarketPosition`, and `EventPosition`.
- [Rust API] Aligned communications REST and WebSocket quote/RFQ payloads with the current fixed-point-only docs by removing stale integer compatibility fields and relying on `*_dollars` and `*_fp` fields.
- [Upstream] Validated the current Kalshi docs snapshot against the changelog items covering historical `series_ticker` filtering, fixed-point response cleanup, millisecond WebSocket timestamps, and `occurrence_datetime` on market responses.
- [Tests] Refreshed parsing fixtures to the current OpenAPI/AsyncAPI field sets, added coverage for `occurrence_datetime`, and added deterministic V2 WebSocket command-behavior coverage.
- [Tests] Updated live integration coverage to use the filters and account-scope assumptions required by the current communications, queue-position, and FCM-only portfolio endpoints.
- [Upstream] Updated docs, examples, and tests for Kalshi's current WebSocket handshake behavior, which now requires authenticated connections even when subscribing only to public channels.
- [Docs] Tightened the refresh workflow to remove upstream-removed schema fields and response shapes from the public Rust API instead of preserving compatibility shims by default.

### Removed

- [Docs] Removed vendored OpenAPI/AsyncAPI snapshots, spec manifest artifacts, the parity generation script, and raw spec contract tests in favor of live upstream docs plus concise `docs/spec-parity.md` notes.
- [Rust API] Removed stale REST compatibility fields and aliases that are no longer present in the current OpenAPI, including legacy fill/settlement fixed-point aliases.
- [Rust API] Removed stale WebSocket fill aliases for `yes_price_fixed` and `no_price_fixed` so parsing follows the current AsyncAPI names.
- [Rust API] Removed stale quote and RFQ integer compatibility fields from REST and WebSocket communications payloads.
- [Rust API] Removed stale WebSocket compatibility fields and shapes from `WsTicker`, `WsTrade`, `WsOrderbookSnapshot`, `WsOrderbookDelta`, and `WsFill`; downstream consumers must use the current `*_dollars` and `*_fp` fields from the live AsyncAPI contract.
- [Rust API] Removed the stale `GetMarketOrderbookResponse.orderbook` compatibility view and its synthesized integer orderbook shape; the current OpenAPI response is `orderbook_fp` only.

### Breaking

- [Rust API] Downstream WebSocket code must migrate from the pre-V2 types and methods such as `WsChannel`, `WsMessage`, `WsDataMessage`, `subscribe`, `unsubscribe`, `update_subscription`, `start_reader`, and `next_event` to the V2 names and `*_v2` methods.
- [Rust API] `KalshiWsClient::connect` and `KalshiWsLowLevelClient::connect` no longer provide an unauthenticated public-channel path; downstream code must use `connect_authenticated`, even for public subscriptions.
- [Rust API] V2 subscription validation is stricter: `orderbook_delta` requires `market_ticker` or `market_tickers`, rejects `market_id` and `market_ids`, and enforces exclusive market-target fields on subscribe and update commands.
- [Rust API] Downstream code must update authenticated REST response field access to the current spec names such as `fill_count_fp`, `remaining_count_fp`, `initial_count_fp`, `last_update_time`, `subaccount_number`, `total_traded_dollars`, `market_exposure_dollars`, `total_cost_dollars`, and `total_cost_shares_fp`.
- [Rust API] Legacy integer/count response fields and compatibility aliases previously accepted by `Order`, `Trade`, `Fill`, `Settlement`, `MarketPosition`, and `EventPosition` are no longer exposed by the public Rust types.
- [Rust API] Downstream WebSocket code can no longer access removed compatibility fields such as `price`, `yes_bid`, `yes_ask`, `volume`, `open_interest`, `count`, `yes_price`, `no_price`, `delta`, `no_price_dollars`, or the legacy integer orderbook snapshot levels on current V2 message types.
- [Rust API] Downstream REST code must read `GetMarketOrderbookResponse.orderbook_fp` directly; the legacy `orderbook` field has been removed.

## [0.3.0] - 2026-03-05

### Compatibility

- Not recorded for this historical release.

### Added

- [Rust API] Added `MarketStatusConversionError` for strict lifecycle/query status conversions.
- [Rust API] Added best-effort `From` conversions between lifecycle `MarketStatus` and query `MarketStatusQuery`.
- [Rust API] Added strict `TryFrom<&...>` conversions for exact one-to-one status mapping.
- [Tests] Added and expanded parsing tests for status serialization and conversion behavior.
- [Rust API] Added `KalshiError::Parse` with parse context, human-readable reason, raw payload bytes, and optional serde source error.
- [Rust API] Added public parse accessors on `KalshiError`: `parse_context()`, `parse_error_reason()`, and `parse_raw_bytes()`.
- [Tests] Added regression tests covering REST and WebSocket parse failures to verify reason text and raw-byte preservation.

### Changed

- [Rust API] Renamed query enum `MarketStatus` to `MarketStatusQuery`.
- [Rust API] Renamed REST market lifecycle enum `MarketState` to `MarketStatus`.
- [Rust API] Updated `GetMarketsParams.status` to use `Option<MarketStatusQuery>`.
- [Rust API] Updated `Market.status` to use `Option<MarketStatus>`.
- [Docs] Updated examples, tests, and REST module docs to use the new names.
- [Rust API] REST success-response decoding now returns `KalshiError::Parse` with raw bytes instead of a plain serde JSON error.
- [Rust API] WebSocket envelope and message parsing now returns `KalshiError::Parse` with clearer parse-failure context and preserved raw payload bytes.

### Removed

- [Rust API] Removed old `MarketState` and old query `MarketStatus` names without aliases.

### Breaking

- [Rust API] Downstream consumers must update imports and enum references to the new names.
- [Rust API] Downstream exhaustive `match` statements over `KalshiError` must handle the new `Parse` variant.
