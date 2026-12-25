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
  Hidden `x-excluded` REST operations (RFQ batches, event-contract exit
  triggers, flight disruption markets) are not a supported public contract.
  The opt-in SBE binary WebSocket subprotocols are not implemented; the
  client speaks JSON, which Kalshi keeps as the default.
  Deprecated unnested quote-detail aliases are deliberately replaced by the
  canonical RFQ-scoped operations; retired order mutations, announcements and
  multivariate lookups are removed rather than shimmed.
- The December 25 snapshot includes December 31, January 7 and TBD changelog
  entries. Published parsing/subscription support is not evidence of their
  live rollout. Perps pre-open sessions, the `auction` channel,
  `is_auction_trade` and concert cancellation markets are stated as not live;
  their spec-required fields are `Option` so current payloads still decode.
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
  legacy REST and WebSocket direction fields, legacy WebSocket timestamps,
  the whole-cent `portfolio_value`, `total_resting_order_value` and
  settlement `revenue`/`value`, multivariate collection legacy flags, event
  `category`, and the top-level `markets` of Get Event. Perps ignores
  `exchange_index`; order groups can hold orders on any Perps market.
- The whole-cent fields round down, so a scalar payout below one cent reads
  0; use the `_dollars` strings. The schema does not list the new `_dollars`
  fields as required although Kalshi states they are on every response, so
  they are `Option` too. An omitted settlement `value_dollars` means no
  recorded value, not `"0.0000"`.
- `allowed_leg_misses` is omitted for non-combos and for combos whose rule is
  unknown. Absence never means a standard (`0`) combo.
- Amendments must send both `price` and `count`; the December 10 entry that
  made `price` optional was superseded and the YAML requires both.
- Response enums that Kalshi extends (`PaymentType`, `MarginSubaccountType`,
  weather variables, concert covers) carry an `Unknown` catch-all. Request
  enums and `MarginMarketStatus` do not.
- An `orderbook_snapshot` for a market with no recorded change can carry an
  empty `market_id` and `clock` 0; identify the market by `market_ticker`.
- Markets created on request (`KXRFQ...`) are left out of unscoped market and
  trade listings and of `market_lifecycle_v2`; use `cover_market_lifecycle`.
- `ebattle_scores` subscriptions start empty and are filled with
  `subscribe_matches`. Match filters are not replayed after a reconnect;
  resend them. `msg.data` stays an undecoded JSON string.
- REST `GET` requests go to the `external-api-read` host for Kalshi trading
  and shared origins; writes stay on the trading host. The read hosts, the
  per-user `user-ws` hosts and the deprecated `warp-ws` hosts are documented
  in [prose](https://docs.kalshi.com/getting_started/api_environments.md),
  not in the specs' `servers` lists, so the URL helpers are conveniences
  rather than spec-derived values. A PrivateLink endpoint for the trading
  host does not cover the read host; use `with_read_host_routing(false)`.
- Error codes stay strings. `429` responses carry `X-RateLimit-*` headers
  but no `Retry-After`, so retries fall back to the configured backoff.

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

The December 25 refresh was validated offline only: schema field sets were
compared against the four YAML documents, and `tests/refresh_2026_12.rs`
replays the published AsyncAPI examples for the new message types. One
unauthenticated production read confirmed the read host answers; the demo
read host was unreachable from the refresh environment. No live test suite,
authenticated call, order, quote, funding or administrative mutation was
run, so the new endpoints and read-host routing are not live-qualified.
