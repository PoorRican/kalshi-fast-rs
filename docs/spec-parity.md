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
- REST uses two origins: `rest_read_origin` for every `GET` and `rest_origin`
  for writes. The dedicated trading hosts answer `GET` with `410 Gone`
  (`read_endpoint_moved`) from 2026-12-28 in demo and 2027-01-14 in
  production. The OpenAPI still lists only the trading host as its server;
  use `KalshiEnvironment::with_rest_origin` for a shared host or one private
  endpoint.
- The December 30 snapshot includes December 31, January 7, January 14 and TBD
  changelog entries (Perps pre-open sessions, the `auction` channel, stock
  confirmation rejections, concert markets).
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
- The same rule covers the whole-cent `portfolio_value`,
  `total_resting_order_value`, settlement `revenue`/`value`, REST
  `side`/`action`/`taker_side`, event `category`, and the collection flags
  `is_ordered`/`is_single_market_per_event`/`is_all_yes`. The replacement
  `_dollars` fields are on every response but not `required`, so they are
  `Option`. `GetEventResponse::markets` and `associated_event_tickers` stay
  `Vec` (empty when omitted) with `#[deprecated]`.
- The OpenAPI flags `Market.title` and `subtitle` as deprecated without a
  changelog entry or named replacement; production still returns `title`. They
  carry `#[deprecated]` because the YAML is authoritative for shape.
- `CreateRFQRequest::target_cost_centi_cents` is deprecated upstream but only
  documented as such: a struct literal must name it, so `#[deprecated]` would
  warn on every construction.
- `allowed_leg_misses` is omitted when a combo's rule is unknown; `None` on a
  combo market, RFQ or collection does not mean a standard combo.
- Amend requests keep `price` required. The December 10 changelog entry made it
  optional; the December 24 entry and the YAML require both `count` and `price`.
- The changelog says the specs will declare errors under an `error` object;
  the YAML still declares the flat `ErrorResponse`. The client accepts both.
- Perps corporate-action `adjust_mark_price` and `halts_trading` are `required`
  in the YAML but were absent from production on 2026-12-30 (rollout dated
  December 31), so they are `Option`. Schedule `next_pre_open_ts`/`pre_open`
  and payment-history `subaccount_number` are required-but-nullable. Margin
  candlestick asks are required-but-null when the book had no asks.
- REST enums touched in this refresh (payment type, transfer status, margin
  market status, margin subaccount type, corporate action status) decode
  unpublished values as `Unknown` instead of failing the response.
- `MarginOrderQuery` and `GetMarginMarketsParams` convert from the earlier
  `Option<u32>` / `Option<MarginMarketStatus>` arguments. `instrument_type`
  defaults to `future`; swaps wallets are created by Kalshi.
- `ebattle_scores` subscriptions start empty and their match filter is not
  replayed on reconnect: resend `subscribe_matches` after
  `WsEvent::Reconnected`. `msg.data` stays a JSON-encoded string, and
  `milestone_updated.milestone` is kept as a JSON map.
- `cover_market_lifecycle` reuses the lifecycle message type and never carries
  `additional_metadata`. Perps `exchange_status` carries only the flag that
  changed; an absent flag is unchanged, not false.
- Perps WebSocket `is_pre_open` defaults to false when absent (TBD rollout).
  The Perps AsyncAPI `subaccountType` has no `swaps`, and its
  `lastUpdateReason` keeps `CloseCancel`/`HaltCancel`, unlike the REST enum.
- Fill/order-only user hosts (`user-ws`, `margin-user-ws`) are documented in
  prose, not the AsyncAPI; `KalshiEnvironment::user_ws_url()` is a convenience,
  not a spec-derived value. The `warp-ws` helpers are `#[deprecated]`.
- `X-RateLimit-*` response headers and `X-Retry-After` are not surfaced; 429
  retries use `Retry-After` when present and otherwise exponential backoff.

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

The December 30 refresh decoded unauthenticated production read-host responses
for margin markets, trades, candlesticks, schedules and corporate actions,
combo markets, multivariate collections, incentive programs and schedules, DLP
programs, and weather/concert availability through the crate's types. It also
replays 49 published event-contract server examples, 28 command examples and 8
published margin examples. Published-example replay is not live-feed
qualification.

Demo hosts were unreachable from the refresh environment, and no credentials
were present, so no demo or authenticated REST/WebSocket probe ran. No order, quote, funding or administrative mutation was
exercised; authenticated and perps runtime qualification remains separate.
