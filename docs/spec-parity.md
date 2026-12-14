# Spec Notes

The compatibility tuple in [`CHANGELOG.md`](../CHANGELOG.md) identifies the
published schema snapshot. Kalshi can change payloads without changing its
AsyncAPI `info.version`; the snapshot date matters.

## Surface and rollout boundaries

- Predictions and perps use their separate Trade REST and WebSocket specs:
  [OpenAPI](https://docs.kalshi.com/openapi.yaml),
  [AsyncAPI](https://docs.kalshi.com/asyncapi.yaml),
  [perps OpenAPI](https://docs.kalshi.com/perps_openapi.yaml), and
  [perps AsyncAPI](https://docs.kalshi.com/perps_asyncapi.yaml).
- The separate Clearing Member `/klear-api/v1` and FIX APIs are not implemented.
  Hidden `x-excluded` REST operations are not a supported public contract.
  Deprecated unnested quote-detail aliases are deliberately replaced by the
  canonical RFQ-scoped operations; retired order mutations, announcements and
  multivariate lookups are removed rather than shimmed.
- The December 14 snapshot includes entries headed December 15 and 17 and
  TBD entries. Published parsing/subscription support is not evidence of their
  live rollout. [Settlement floors](https://docs.kalshi.com/getting_started/settlement_bounds.md)
  and on-request concert markets are explicitly not live yet.
- The binary SBE subprotocols (`kalshi.predictions.sbe.v1`,
  `kalshi.margin.sbe.v1`) are not offered; the client speaks the default JSON.
- On-request weather and concert market endpoints are implemented. Flight
  disruption markets, RFQ batch REST operations and event-contract exit
  triggers are `x-excluded` and therefore not exposed.

## Intentional parsing distinctions

- `MarketStatusQuery` filters and response `MarketStatus` lifecycle values are
  different taxonomies. The `paused` filter maps to `Inactive`; `determined`,
  `disputed`, and `amended` map to the closed filter. The Get Markets prose
  summary omits `paused`, but its referenced query schema and the
  [lifecycle guide](https://docs.kalshi.com/getting_started/market_lifecycle.md)
  explicitly support it.
- Market/event objects retain partial-response tolerance where previously
  supported, but removed fields are not synthesized. Current REST normalized
  trade/order/fill direction fields are modeled directly. Legacy direction
  fields still present as deprecated in the specs remain optional; read the
  normalized fields instead. See [order direction](https://docs.kalshi.com/getting_started/order_direction.md).
- Fixed-point values remain strings. Live candles use suffixed dollar/count
  fields; historical candle distributions have their own unsuffixed
  fixed-point dollar fields. Do not substitute integer cents or assume the two
  response schemas are identical.
- Current orderbook snapshots/deltas specify `clock`. Owned and borrowed
  payloads retain `Option<i64>` so the captured pre-clock frames in
  `tests/fixtures/control_frame_mutation.jsonl` still decode. An absent clock
  stays absent; it is never fabricated as zero.
- Ticker/trade `ts_ms` remains best-effort because captured exchange messages
  can omit it. Deprecated `ts` may also be absent; neither timestamp is guaranteed.
  `sending_ts_ms` is a separate server-transmission timestamp, not event time
  or the timed reader's process-local availability time.
- Unknown event-contract frames retain their raw payload. Both event and perps
  unknown frames retain subscription cursor metadata; future message types
  are not a reason to discard `sid`/`seq`.
- `event_fee_update` belongs to `market_lifecycle_v2`, not a separate channel.
  Its nullable override strings preserve raw fee-type values; REST `FeeType`
  also includes the published maker/combo-maker variants and an unknown case.
- Rate-limit grants may omit `expires_ts` for permanent grants. Exchange-lane
  identity stays a string. `GET /account/endpoint_costs` is public as specified;
  its costs are tokens, not requests per second.

- Deprecated-but-present response fields are `Option` plus `#[deprecated]`,
  even where the spec lists them as required, so their eventual removal is not
  a second break: `no_sub_title`, Market `title`/`subtitle`, Perps
  `exchange_index`, legacy REST and WebSocket direction and timestamp fields,
  the whole-cent `portfolio_value`, `total_resting_order_value`, settlement
  `revenue`/`value`, and the collection flags `is_ordered`,
  `is_single_market_per_event`, `is_all_yes`. Deprecated lists
  (`associated_event_tickers`, top-level `GetEventResponse::markets`) stay
  `Vec` and decode as empty when absent. Perps ignores `exchange_index`.
- The whole-cent fields round down; a sub-cent scalar payout reads `0` there.
  Their `_dollars` replacements are on every response but not `required` in
  the schema, so they are `Option` too. A settlement with neither `value` nor
  `value_dollars` has no recorded value; that is not a `"0.0000"` payout.
- Deprecated request fields (`CreateRFQRequest::target_cost_centi_cents`) are
  documented but not `#[deprecated]`: struct literals must still name them.
- Fields the schema marks required but the changelog never announced are
  `Option` because their rollout date is unknown: Perps `underlying_ticker` on
  markets and `is_block_trade` on REST and WebSocket trades.
- `allowed_leg_misses` absent on a combo market, RFQ or collection means the
  rule is unknown, not `0`. Quotes on combos with a positive value must echo it.
- Amend `price` is optional on both exchanges; omit it to keep the resting
  price. An explicit `"0.0000"` is a rejected price change, not "keep".
- `user-ws` hosts (and the deprecated `warp-ws` hosts they replace) are
  documented in prose, not the AsyncAPI; `KalshiEnvironment::user_ws_url()` is
  a convenience, not a spec-derived value.
- A `429` whose code ends in `_limit_exceeded` (open RFQs, on-request market
  creation) is a standing limit, not request-rate limiting, and is never
  retried. `KalshiError::Http::retry_after` carries `Retry-After` or
  `X-Retry-After` (for example on `409 quote_timed_out`). The
  `X-RateLimit-*` response headers are not surfaced.
- Error bodies arrive as `{"error": {...}}`, a top-level error object, or a
  top-level `msg` alone; all three populate `api_error` (`msg` as `message`).

## Subscription semantics

- Market ticker and ID filters follow each channel's documented vocabulary;
  orderbooks require tickers. CF reference feeds use `index_ids`, while Pyth
  uses `underlying_tickers`; their list actions do not mutate tracked selection.
- Pricing mode and conflation are explicit options. The client does not
  convert NO-leg prices, enable conflation, or infer book completeness from a
  clock. Follow each subscription's sequence and replace books on snapshots.
- The current `use_yes_price` default is false, with an announced future
  default flip and eventual flag removal but no concrete dates. Conflation
  accepts only the published 0/100/1000 millisecond options. See
  [orderbook updates](https://docs.kalshi.com/websockets/orderbook-updates.md)
  for same-SID repeated subscriptions and recovery rules.

- `ebattle_scores` subscriptions start empty and take `subscribe_matches`
  updates. The match selection is not replayed after a reconnect; resend it.
  `msg.data` stays a JSON-encoded string. `cover_market_lifecycle` carries
  the `KXRFQ*` markets that `market_lifecycle_v2` leaves out and reuses its
  payload type; `created` frames have no `additional_metadata`.
- The Perps `exchange_status` channel has no snapshot: read
  `GET /margin/exchange/status` after subscribing and after every reconnect.

## Verification boundaries

Deterministic behavior checks cover parsing, command validation, subscription
intent/replay and mock transports. Network-gated callers must also compile via
`cargo test --all-targets --features live-tests --no-run`. Actual demo reads
and authenticated subscriptions exercise the exchange independently; offline
tests and schema alignment do not prove production deployment or write-path
qualification. Never use `--all-features` as an offline test command.

The December 14 refresh was schema-only: this environment's network policy
blocks the Kalshi API hosts, so no demo or production read ran. Every server
example published in the Predictions (49) and Perps (4) AsyncAPI documents is
replayed by `tests/ws_published_examples.rs` through the owned and borrowed
parsers. Published-example replay is not live-feed qualification, and no
order, quote, funding or administrative mutation was exercised.
