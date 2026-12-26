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
- The December 26 snapshot includes December 31, January 7, 2027 and TBD
  changelog entries (Perps pre-open sessions and auctions, stock confirmation
  rejections, on-request concert markets). Published parsing/subscription
  support is not evidence of their live rollout.
- Hidden `x-excluded` operations at this snapshot: REST RFQ batches,
  event-contract exit triggers (including `orders/with_exit_trigger`) and
  flight disruption markets. Schemas with no referencing operation (market
  indexes, legacy `CreateOrderRequest`/`AmendOrderRequest`) are not modeled.
- REST `GET` requests go to the dedicated read hosts, writes to the trading
  hosts. The OpenAPI `servers` block does not list the read hosts; the mapping
  comes from the [environments guide](https://docs.kalshi.com/getting_started/api_environments.md).
  Only Kalshi trading/shared hosts are rewritten; a custom origin keeps reads
  where it was configured. Kalshi has announced, without a date, that trading
  hosts will stop serving `GET`.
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
  timestamp fields, the whole-cent `portfolio_value`, settlement `revenue` and
  `value`, `total_resting_order_value`, and the multivariate collection flags
  `associated_event_tickers`, `is_ordered`, `is_single_market_per_event` and
  `is_all_yes` (all always false/legacy). The deprecated top-level
  `GetEventResponse::markets` stays a defaulted `Vec` (empty when absent).
  Perps ignores `exchange_index`; order groups can hold orders on any Perps market.
- The dollar-string replacements (`portfolio_value_dollars`,
  `total_resting_order_value_dollars`, `revenue_dollars`) are always returned
  but deliberately not `required` upstream, so they are `Option`. An omitted
  settlement `value_dollars` means no recorded settlement value, not `"0.0000"`.
- `allowed_leg_misses` is omitted for non-combos and when a combo's collection
  can no longer be read. Absent is not `0`: do not treat it as a standard combo.
  Quotes on combos with a value above `0` must echo it.
- Order amendments (Predictions and Perps) require both `price` and `count`.
  The December 10 changelog entry made `price` optional; the December 24 entry
  and the YAML require both again, so the request structs keep them mandatory.
- Perps `schedule.pre_open` and `next_pre_open_ts` are required but nullable,
  and `schedule` itself is null for 24/7 markets. `MarginMarketStatus` is
  `inactive`/`active`/`finalized`; the former `closed` value is gone.
  `is_auction_trade` is already returned (always false until auctions launch).
- Payment `type` grows without notice (`bank_transfer`, `cash_voucher`,
  `points`), so `PaymentType` has an `Unknown` catch-all; payment and transfer
  statuses stay strict.
- Error bodies: the wrapped `{"error": {...}}` form, the bare top-level form
  and the `{"msg": ...}`-only form are all parsed into `ErrorResponse`
  (`msg` surfaces as `message`). `X-RateLimit-*` and quote `X-Retry-After`
  response headers are not surfaced; 429s without `Retry-After` fall back to
  exponential backoff, and the client-side limiter is configuration-driven.
- Fill/order-only user WebSocket hosts are documented in prose, not the
  AsyncAPI; `KalshiEnvironment::user_ws_url()` / `margin_user_ws_url()` are
  conveniences, not spec-derived values. The `warp-ws` helpers are deprecated
  with the hosts.

- Perps WebSocket: lifecycle `is_pre_open` is required upstream but defaults to
  false when absent, because pre-open sessions are not live. Trade
  `is_block_trade` is strict, as specified. `MarginWsSubaccountType` is the
  WebSocket taxonomy (`cross`/`isolated`/`managed_isolated`, with an `Unknown`
  catch-all, so REST-only `swaps` does not fail a frame); it is distinct from
  REST `MarginSubaccountType`.
- `milestone_updated` keeps `milestone` as an open JSON object, as published.
  Deprecated `fill.action` values beyond buy/sell decode as `Unknown`.

## Subscription semantics

- The eBattle match filter cannot be seeded by `subscribe`, so it is not
  replayed on reconnect: resend `subscribe_matches` for the new `sid`.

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

The December 26 refresh deserialized unauthenticated production payloads
fetched from the read host into the updated types: markets (including combos),
events with nested markets, multivariate events and collections, public trades,
incentive programs and schedules, DLP programs, weather point and concert
availability, and Perps markets, trades, schedules and corporate actions.
The WebSocket side replayed the examples published in both AsyncAPI documents.
Published-example replay is not live-feed qualification.

The demo read host was not reachable from the refresh environment, and no
authenticated REST or WebSocket probe ran (no demo credentials in the
checkout). No order, quote, funding, market-creation or administrative
mutation was exercised; authenticated and perps runtime qualification remains
separate.
