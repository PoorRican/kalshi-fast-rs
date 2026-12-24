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
- The December 24 snapshot includes December 31, January 7, 2027 and TBD
  changelog entries (on-request concert markets, perps pre-open sessions and
  opening auctions). Published parsing/subscription support is not evidence of
  their live rollout.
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

- Deprecated-but-present fields are `Option` plus `#[deprecated]`, even where
  the spec lists them as required, so their eventual removal is not a second
  break: `no_sub_title`, market `title`/`subtitle`, Perps `exchange_index`,
  legacy REST and WebSocket direction and timestamp fields, the cent-valued
  `portfolio_value`, `total_resting_order_value` and settlement
  `revenue`/`value`, the legacy collection flags, and the top-level `markets`
  on Get Event. The cent fields round down, so read the `*_dollars` fields: a
  sub-cent scalar payout reads `0` in cents. Perps ignores `exchange_index`.
- Required fields tied to an unlaunched (TBD) rollout are `Option` so hosts
  that predate them still decode: `is_pre_open` on the perps schedule and
  lifecycle message, and `MarginTrade::is_auction_trade`. Required fields from
  dated releases (`netting_enabled`, `underlying_ticker`,
  `reporting_contract_size`, `minimum_quantity`, `is_block_trade`) are required
  in Rust too.
- `allowed_leg_misses` is omitted when a combo's rule cannot be read. `None` on
  a combo market, RFQ or collection is "unknown", never "standard".
- The changelog briefly made `price` optional on amend requests (December 10)
  and then required both `count` and `price` (December 24). The YAML lists both
  as required, so the request types do too; repeat the current value to keep it.
- REST reads and writes use different hosts. `GET` goes to
  `rest_read_origin` when the environment has one and everything else to
  `rest_origin`; a 429 on a read is retried on the read host only. The read
  and user WebSocket hosts are documented in prose, not in the specs' server
  lists, so `rest_read_origin`, `user_ws_url()` and `margin_user_ws_url()` are
  conveniences rather than spec-derived values. The `warp-ws` helpers remain
  for the deprecated hosts.
- Perps `instrument_type` (`future` by default, `swap` for margin event
  contracts) travels in the body on create, amend and decrease but in the
  query on cancel and order-group writes; `MarginWriteScope` carries the latter.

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

- An `ebattle_scores` subscription is empty until `subscribe_matches` is sent,
  and the match filter is not part of `subscribe`. Reconnect replay restores
  the channel but not the filter: send `subscribe_matches` again after a
  reconnect. `cover_market_lifecycle` accepts no market filter or updates.
- The perps `exchange_status` channel has no snapshot; read
  `GET /margin/exchange/status` after subscribing and after every reconnect.

## Verification boundaries

Deterministic behavior checks cover parsing, command validation, subscription
intent/replay and mock transports. Network-gated callers must also compile via
`cargo test --all-targets --features live-tests --no-run`. Actual demo reads
and authenticated subscriptions exercise the exchange independently; offline
tests and schema alignment do not prove production deployment or write-path
qualification. Never use `--all-features` as an offline test command.

The December 24 refresh read public production endpoints on the read host
(incentive schedules and programs, DLP programs, weather and concert
availability, collections, nested events, and perps markets, schedules and
trades) to confirm the new shapes. Demo hosts were unreachable from the
refresh environment, so no demo read ran. New WebSocket messages are covered
by replaying the published payload shapes, which is not live-feed
qualification.

No authenticated REST or WebSocket call ran, and no order, quote, funding or
administrative mutation was exercised; authenticated and perps runtime
qualification remains separate.
