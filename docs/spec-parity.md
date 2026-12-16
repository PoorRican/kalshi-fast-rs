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
- The December 16 snapshot includes December 17, December 24 and TBD changelog
  entries. Published parsing/subscription support is not evidence of their live rollout.
  [Settlement floors](https://docs.kalshi.com/getting_started/settlement_bounds.md)
  are explicitly not live yet; their metadata does not authorize floor trading.
  Concert cancellation markets and Perps pre-open sessions are likewise
  published but not live.
- The binary (SBE) WebSocket subprotocols `kalshi.predictions.sbe.v1` and
  `kalshi.margin.sbe.v1` are not offered; the client speaks the default JSON.
  The external-feeds WebSocket endpoint is not a built-in environment URL.
- RFQ batch, event-contract exit-trigger and flight-disruption REST operations
  are `x-excluded` and therefore not exposed, although the WebSocket batch
  messages are parsed.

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
- The December 16 snapshot deprecates whole-cent integers in favour of exact
  dollar strings: `portfolio_value`, settlement `revenue`/`value` and
  `total_resting_order_value` are `Option` plus `#[deprecated]` although the
  spec still lists three of them as required. Their `_dollars` replacements
  are on every response but deliberately not listed as required, so they are
  `Option` too. An absent settlement `value_dollars` means no recorded
  settlement value, not a payout of `"0.0000"`.
- Collection `is_ordered`, `is_single_market_per_event` and `is_all_yes` are
  `Option<bool>` plus `#[deprecated]` (always false). Two deprecated lists,
  collection `associated_event_tickers` and the top-level `markets` of Get
  Event, stay `Vec` plus `#[deprecated]`: absent or null already decodes as
  empty, which is the same tolerance without a second break. `Market::title`,
  `Market::subtitle` and `EventData::category` are flagged deprecated in the
  spec without a named replacement and carry no attribute.
- `allowed_leg_misses` is optional everywhere and its absence is meaningful: a
  combo, RFQ or collection without it has no readable rule and must not be
  treated as a standard (`0`) combo.
- Required-but-conditional fields are `Option`. The Perps pre-open fields
  (`is_pre_open`, `next_pre_open_ts`, `pre_open` on the REST schedule, and
  `is_pre_open` on the margin lifecycle message) are listed as required, but
  pre-open sessions are not live and production omitted them on December 16.
  REST reports pre-open bounds in seconds, the WebSocket in milliseconds.
- `MarginSubaccountType` and the margin WebSocket `last_update_reason` decode
  unpublished values as `Unknown`; Kalshi extended both in this snapshot. A
  managed isolated subaccount (64 through 4095) reports `managed_isolated`,
  not `isolated`; a `swaps` row's `subaccount` is its swaps code.
- `milestone_updated` keeps its `milestone` as a raw object because the
  AsyncAPI leaves it untyped; `parse_milestone()` decodes it on demand.
- Per-user `user-ws` hosts (and the deprecated `warp-ws` hosts) are documented
  in prose, not the AsyncAPI; `KalshiEnvironment::user_ws_url()` is a
  convenience, not a spec-derived value.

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
- An `orderbook_snapshot` for a market with no recorded change can carry an
  empty `market_id` and a `clock` of 0; identify such markets by
  `market_ticker` until the first delta supplies the ID.
- `ebattle_scores` subscriptions start empty: `subscribe` cannot seed matches,
  so send `subscribe_matches` afterwards. For the same reason the match filter
  is not replayed after a reconnect and must be sent again.
- On-request (`KXRFQ`) markets are left out of unscoped `trade`, `ticker` and
  `market_lifecycle_v2` subscriptions; their lifecycle arrives on
  `cover_market_lifecycle`.
- REST list helpers follow cursors, so clamped `limit` maxima need no change.
  The exception is quotes filtered by `rfq_id`, which Kalshi says not to page
  by cursor: the quote pager and `get_quotes_all` stop after one page there.

## Verification boundaries

Deterministic behavior checks cover parsing, command validation, subscription
intent/replay and mock transports. Network-gated callers must also compile via
`cargo test --all-targets --features live-tests --no-run`. Actual demo reads
and authenticated subscriptions exercise the exchange independently; offline
tests and schema alignment do not prove production deployment or write-path
qualification. Never use `--all-features` as an offline test command.

The December 16 refresh fetched public production REST reads (margin markets,
schedules and trades, markets, multivariate events and collections, incentive
programs and schedules, DLP programs, weather and concert availability, and
the historical cutoff) and decoded every response through the crate's types
with no unmodelled fields. Published AsyncAPI examples for the new lifecycle
messages are replayed in all four decode paths.

The demo hosts were not reachable from the refresh environment and no
credentials were present, so authenticated REST, every WebSocket feed and all
write paths were validated against the published schemas only. No order,
quote, funding or administrative mutation was exercised.
