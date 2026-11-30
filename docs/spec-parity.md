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
- Snapshots include future-dated and TBD changelog entries (on November 30:
  a "December 3" entry, on-request concert markets and the stocks-disclosure
  confirmation). Published parsing/subscription support is not evidence of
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

- Deprecated-but-present fields (`no_sub_title`, Perps `exchange_index`, and
  legacy WebSocket direction and timestamp fields) are `Option` plus
  `#[deprecated]`, even where the spec lists them as required, so their eventual
  removal is not a second break. Perps ignores `exchange_index`; order groups can
  hold orders on any Perps market.
- Per-user `user-ws` hosts (`fill` and `user_orders` today) are documented in
  prose, not the AsyncAPI; `KalshiEnvironment::user_ws_url()` and
  `margin_user_ws_url()` are conveniences, not spec-derived values. The older
  `warp-ws` helpers are `#[deprecated]` because Kalshi deprecated those hosts
  while keeping them running.
- Newly published required fields are modeled as required
  (`MarketPosition::netting_enabled`, `MarginMarket::minimum_quantity`,
  `is_block_trade` on Perps REST and WebSocket trades), so a server that
  omits them fails decoding instead of yielding a fabricated default.
  `minimum_quantity` and REST `is_block_trade` were seen on production on
  November 30; `netting_enabled` and the WebSocket flag rest on the YAML only.
- `GetMarginBalanceResponse::settled_funds` is optional because
  subaccount-restricted keys do not receive it. Perps payment-history
  `subaccount_number` is required but nullable, so it is an `Option` that
  must be present.
- `MarginSubaccountType` is shared by Perps REST and WebSocket. The two specs
  list different subsets (`auto_rebalance` and `swaps` are REST-only), so the
  enum is their union with an `Unknown` fallback.
- An `orderbook_snapshot` for a market with no recorded change can carry an
  empty `market_id` and `clock: 0`. Both decode as sent; identify such
  markets by `market_ticker` and take the `market_id` from the first delta.
- `GET /historical/fills` takes up to 100 comma-separated tickers in one
  `ticker` string; `GET /portfolio/fills` models the same list as a `Vec`.
- eBattle `msg.data` is a JSON-encoded string whose fields exist only in
  channel prose and are individually optional; it is left encoded.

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
- `ebattle_scores` has no match filter on `subscribe`: a new subscription is
  empty until `update_subscription` sends `subscribe_matches`. Reconnect
  replay therefore restores the subscription but not the match selection;
  send `subscribe_matches` again after a reconnect.
- Margin `exchange_status` reports exchange-wide state only. Per-market halts
  and trading-hours closes arrive on margin `market_lifecycle_v2`.

## Verification boundaries

Deterministic behavior checks cover parsing, command validation, subscription
intent/replay and mock transports. Network-gated callers must also compile via
`cargo test --all-targets --features live-tests --no-run`. Actual demo reads
and authenticated subscriptions exercise the exchange independently; offline
tests and schema alignment do not prove production deployment or write-path
qualification. Never use `--all-features` as an offline test command.

The November 30 refresh replayed 46 published event-contract and 4 published
margin server examples through the owned and borrowed parsers. It compared
response shapes against unauthenticated production reads of markets, margin
markets, margin trades, incentive programs and schedules, and weather and
concert availability. Published-example replay is not live-feed
qualification.

The demo hosts were unreachable from the refresh environment and no
credentials were present, so no live-test feature, authenticated REST call or
WebSocket session ran. No order, quote, funding or administrative mutation
was exercised; authenticated and perps runtime qualification remains
separate.
