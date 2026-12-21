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
- The December 21 snapshot includes December 24 and TBD changelog entries
  (Perps pre-open sessions, stock-perps confirmation errors). On-request
  concert markets are published but documented as not live.
  Published parsing/subscription support is not evidence of their live rollout.
  [Settlement floors](https://docs.kalshi.com/getting_started/settlement_bounds.md)
  are explicitly not live yet; their metadata does not authorize floor trading.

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

- Deprecated-but-present fields (`no_sub_title`, Perps `exchange_index`, and
  legacy WebSocket direction and timestamp fields) are `Option` plus
  `#[deprecated]`, even where the spec lists them as required, so their eventual
  removal is not a second break. Perps ignores `exchange_index`; order groups can
  hold orders on any Perps market.
- Fill/order-only `user-ws` hosts are documented in prose, not the AsyncAPI;
  `KalshiEnvironment::user_ws_url()` / `margin_user_ws_url()` are conveniences,
  not spec-derived values. The older `warp-ws` helpers still work upstream and
  are `#[deprecated]`.
- Fields newly published as required on existing response types
  (`MarketPosition.netting_enabled`; Perps `underlying_ticker`,
  `reporting_contract_size`, `minimum_quantity`, `is_block_trade`, and the
  pre-open schedule fields) are `Option`/defaulted so earlier captures still
  decode. Absent `netting_enabled` is `None`, never `false`; absent Perps
  `is_pre_open` reads `false` because pre-open sessions are not live.
- Integer-cent `portfolio_value`, `Settlement.revenue`/`value`, and
  `total_resting_order_value` remain required upstream but are deprecated;
  read the `*_dollars` strings, which Kalshi deliberately leaves out of
  `required`. Whole-cent values round sub-cent payouts down to 0.
- `allowed_leg_misses` absent means the combo's rule is unknown, not standard
  (`0`). Quotes on combos with a positive value must restate it.
- Amend requests keep `count` and `price` mandatory: the YAML requires both
  (matching the December 24 entry), although the December 10 entry briefly
  described `price` as optional.
- Error bodies arrive as `{"error": {...}}`, a top-level error object, or a
  bare `{"msg": ...}`; the last maps to `ErrorResponse.message` with no code.
  429s carry no `Retry-After`, so retries use backoff; `X-RateLimit-*` and
  `X-Retry-After` headers are not surfaced.
- `SettlementResult::Unset` models the published empty-string result.
- Perps REST `pre_open` uses seconds (`start_ts`/`end_ts`) with band widths;
  the WS lifecycle `pre_open` uses milliseconds and has no widths. REST
  `SubaccountType` has more values than the WS enum; both carry `Unknown`, as
  does WS `MarginLastUpdateReason`, so new values cannot drop private frames.
  `MarginMarketStatus::Unknown` is decode-only, not a valid filter.
- Perps `exchange_status` sends no snapshot; seed from
  `GET /margin/exchange/status` after subscribing and after each reconnect.
- `cover_market_lifecycle` reuses `WsMarketLifecycleV2`. `milestone_updated`
  carries the milestone as an untyped JSON map, and `ebattle_scores.data` is a
  JSON-encoded string left undecoded. eBattle match selections are not
  replayed on reconnect; resend `subscribe_matches`.
- WebSocket payloads are JSON only: the binary SBE subprotocols are never
  offered.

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

## Verification boundaries

Deterministic behavior checks cover parsing, command validation, subscription
intent/replay and mock transports. Network-gated callers must also compile via
`cargo test --all-targets --features live-tests --no-run`. Actual demo reads
and authenticated subscriptions exercise the exchange independently; offline
tests and schema alignment do not prove production deployment or write-path
qualification. Never use `--all-features` as an offline test command.

The December 21 refresh replayed captured public production REST responses
(markets, events, trades, series, milestones, collections, incentive
programs/schedules, DLP programs, weather/concert availability, and Perps
markets, schedules, orderbooks, trades, funding and corporate actions) through
the crate's types. New WebSocket payloads were checked against published
examples or, for eBattle, the schema's required fields. Published-example
replay is not live-feed qualification.

The demo hosts were unreachable from the refresh environment and no
credentials were present, so no authenticated REST or WebSocket probe ran. No
order, quote, funding or administrative mutation was exercised; authenticated
and perps runtime qualification remains separate.
