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
- The December 15 snapshot includes December 17 and TBD changelog entries.
  Published parsing/subscription support is not evidence of their live rollout;
  Kalshi documents concert cancellation markets as not live yet.
- Hidden `x-excluded` operations at this snapshot are RFQ batches, flight
  disruption markets and event-contract exit triggers; none is exposed.
  `MarketIndex*` schemas are published without any operation and are not modeled.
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
  timestamp fields, the whole-cent `portfolio_value`, settlement `revenue`/`value`
  and `total_resting_order_value`, the collection flags `associated_event_tickers`,
  `is_ordered`, `is_single_market_per_event` and `is_all_yes`, and the top-level
  `markets` of Get Event. Perps ignores `exchange_index`.
- The dollar-string replacements (`portfolio_value_dollars`, `revenue_dollars`,
  `total_resting_order_value_dollars`) are always returned but deliberately not
  `required` upstream, so they are `Option`. `value_dollars` and `value` are
  omitted when no settlement value is recorded; absence is not a zero payout.
- `allowed_leg_misses` is present only on combos. An absent value on a combo
  means the rule is unknown, not that the combo is standard; quotes on combos
  with a positive value must state it.
- Amend `price` is optional (omit to keep the resting price). An explicit
  `"0.0000"` is a price change and is rejected; the client does not rewrite it.
- `MarketPosition.netting_enabled` and Perps `MarginTrade.is_block_trade`,
  `underlying_ticker`, `reporting_contract_size` and `minimum_quantity` are
  required upstream and non-optional here; a server that omits them fails decode.
- Perps `subaccount_type` gained `managed_isolated` (replacing `isolated` for a
  market's isolated subaccount) and `swaps`; the REST and WebSocket enums keep an
  `Unknown` catch-all. `settled_funds` is omitted for subaccount-restricted keys.
- The per-user `user-ws` hosts and the deprecated `warp-ws` hosts are documented
  in prose and the changelog, not the AsyncAPI; `KalshiEnvironment::user_ws_url()`
  is a convenience, not a spec-derived value.
- The changelog announces a December 17 error-model change (fields under
  `error`, plus top-level and `msg`-only 400 bodies). The YAML still declares the
  flat shape. `KalshiError::Http` already reads both the wrapped and flat object
  and keeps `raw_body`; a `msg`-only body leaves `api_error` empty.
- `X-RateLimit-*` response headers are not surfaced, and 429s no longer carry
  `Retry-After`; retries fall back to the configured backoff.
- `ebattle_scores` match filters are set only through `update_subscription`, so
  they are not replayed on reconnect; re-send `subscribe_matches` afterwards.
  Its `data` payload is an unparsed JSON string because the schema is prose-only.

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

The December 15 refresh was verified offline only: schema-derived unit tests,
published AsyncAPI examples for the new lifecycle, cover, RFQ and exchange-status
frames, and a compile of the network-gated targets. eBattle frames were built
from the payload schema because no example is published. No live REST or
WebSocket probe ran in this refresh, so the new endpoints and messages are not
runtime-qualified.
