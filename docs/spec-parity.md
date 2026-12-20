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
  Hidden `x-excluded` REST operations (RFQ batches, flight disruption markets,
  event-contract exit triggers) are not a supported public contract.
  The optional binary encoding (`kalshi.predictions.sbe.v1`,
  `kalshi.margin.sbe.v1`) is not implemented; the client never offers the
  subprotocol, so connections stay on the default JSON.
  Deprecated unnested quote-detail aliases are deliberately replaced by the
  canonical RFQ-scoped operations; retired order mutations, announcements and
  multivariate lookups are removed rather than shimmed.
- Snapshots include future-dated and TBD changelog entries (the December 20
  snapshot carries December 24 and TBD ones). Published parsing/subscription
  support is not evidence of their live rollout. On-request concert markets
  and Perps pre-open sessions are documented as not live yet.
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
  break: `no_sub_title`, Perps `exchange_index`, legacy WebSocket direction and
  timestamp fields, the whole-cent `portfolio_value`,
  `total_resting_order_value` and settlement `revenue`/`value`, the top-level
  `markets` of Get Event, and the collection flags `associated_event_tickers`,
  `is_ordered`, `is_single_market_per_event` and `is_all_yes`. Perps ignores
  `exchange_index`; order groups can hold orders on any Perps market.
- The dollar replacements (`portfolio_value_dollars`,
  `total_resting_order_value_dollars`, `revenue_dollars`) are on every current
  response but deliberately not `required` in the schema, so they are `Option`.
  The whole-cent fields round down: a fractional-cent payout reads `0`. A
  settlement without `value_dollars` has no recorded value, not a zero payout.
- `allowed_leg_misses` is present on combos and omitted otherwise; `None` on a
  combo means its rule is unknown, never that it is standard. A quote on a
  combo whose value is above `0` must restate it.
- Fields the schema requires and production returns are modeled as required:
  `MarketPosition::netting_enabled`, and Perps `underlying_ticker`,
  `reporting_contract_size`, `minimum_quantity`, `is_block_trade` and the
  schedule's `is_pre_open`. The Perps WebSocket lifecycle `is_pre_open` is also
  required by its schema, but its changelog entry is undated and it could not
  be observed, so it is `Option<bool>` until the rollout is confirmed.
- An `orderbook_snapshot` for a market with no recorded change can carry an
  empty `market_id` and a `clock` of 0. Identify such markets by
  `market_ticker`; the first delta carries the `market_id`.
- `ebattle_scores` has no match seed on `subscribe`, so match selections are
  not part of reconnect replay: the subscription comes back empty and
  `subscribe_matches` must be sent again. `msg.data` stays a JSON string.
- REST errors come in three bodies that the kind of mistake does not predict:
  the error object under `error`, the same object at the top level, or a bare
  `msg`. All three populate `KalshiError::Http::api_error`; a bare `msg` has no
  `code`. A `429` whose code ends in `_limit_exceeded` is a quota, not rate
  limiting, and is never retried. `Retry-After`/`X-Retry-After` is exposed as
  `retry_after`; the `X-RateLimit-*` response headers are not surfaced, and
  current 429s carry no `Retry-After`, so retries use backoff.
- Fill/order-only user hosts are documented in prose, not the AsyncAPI;
  `KalshiEnvironment::user_ws_url()` is a convenience, not a spec-derived
  value. The earlier `warp-ws` hosts still work but are deprecated.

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

`tests/ws_published_examples.rs` replays every server example published in
the two AsyncAPI documents (49 event-contract, 5 margin at the December 20
snapshot) through the owned and borrowed parsers. Published-example replay is
not live-feed qualification.

The December 20 refresh decoded unauthenticated production GET responses for
markets, events, multivariate events and collections, trades, milestones,
incentive programs and schedules, DLP programs, weather and concert
availability, historical cutoff, exchange status, and Perps markets, trades,
funding rates and exchange status. The demo hosts were unreachable from the
refresh environment, and no credentials were present, so no authenticated
read, WebSocket session, order, quote, funding or administrative mutation was
exercised; authenticated and perps runtime qualification remains separate.
