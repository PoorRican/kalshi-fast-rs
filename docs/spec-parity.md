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
- The December 31 snapshot includes entries dated January 2027 and TBD.
  Published parsing/subscription support is not evidence of their live rollout.
- REST `GET` requests go to `KalshiEnvironment::rest_read_origin`
  (`external-api-read`), every other method to `rest_origin`: the dedicated
  trading hosts stopped accepting `GET` in Demo on December 28, 2026 and stop
  in production on January 14, 2027. The OpenAPI `servers` list names the
  read hosts only in prose. Signing and paths are identical on both hosts;
  `with_rest_origin` collapses them for a shared host or PrivateLink name.
- Margin event contracts (`instrument_type: swap`) are not modelled. The
  selector appears in Perps request bodies and as a query parameter on
  order, order-group, balance and FCM operations; none is exposed, so every
  Perps call addresses the default `future` product. The `swaps` subaccount
  type and the WebSocket `exchange_status` instrument type are parsed.
- Binary (SBE) WebSocket subprotocols are not implemented; the client never
  offers one, so the exchange sends JSON.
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

- Deprecated-but-present fields (`no_sub_title`, Perps `exchange_index`,
  legacy WebSocket direction fields and `ts`, integer-cent `portfolio_value`,
  `total_resting_order_value`, settlement `revenue` and `value`, the legacy
  collection flags, and the top-level `markets` of Get Event) are `Option` or
  defaulted plus `#[deprecated]`, even where the spec lists them as required,
  so their eventual removal is not a second break. Perps ignores
  `exchange_index`; order groups can hold orders on any Perps market.
- The `_dollars` replacements for those integer-cent fields are on every
  current response but deliberately not `required` in the schema, so they are
  `Option`. Settlement `value_dollars` is omitted when no settlement value is
  recorded; an omitted value is not a payout of zero.
- WebSocket `ticker.time`, `orderbook_delta.ts` and the user-order
  `created_time`, `last_update_time` and `expiration_time` were deprecated in
  April 2026 and un-deprecated on December 31, 2026 with microsecond
  precision. They are no longer `#[deprecated]` but stay `Option`: frames
  captured in between omit them, and on Margin Kalshi dates their rollout
  January 7, 2027 although the perps AsyncAPI already lists `ticker.time`
  and `created_time` as required.
- Perps WebSocket `market_lifecycle_v2.is_pre_open` and `trade.is_block_trade`
  are spec-required but optional here: pre-open sessions are still dated TBD
  and no authenticated capture has confirmed either on every frame. The REST
  counterparts are required; production `GET /margin/markets` and
  `GET /margin/trades` return them today. REST `schedule.pre_open` is
  required but nullable.
- `allowed_leg_misses` is omitted when a combo's rule cannot be read. An
  absent value is unknown, not `0`; quotes on such a combo are refused.
- `MarketPosition.netting_enabled` and the corporate-action `halts_trading`
  and `adjust_mark_price` flags follow the spec as required fields.
- `user-ws` hosts for per-user channels are documented in prose, not the
  AsyncAPI; `KalshiEnvironment::user_ws_url()` is a convenience, not a
  spec-derived value. The superseded `warp-ws` helpers are `#[deprecated]`.
- A `400` body can be the nested `error` object, the same object at the top
  level, or a lone `msg`. All three populate `KalshiError::Http::api_error`.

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
- `ebattle_scores` takes its match filter only through `update_subscription`
  (`subscribe_matches`), never through `subscribe`. The filter therefore
  cannot be folded into the replayed subscription: after a reconnect the
  channel is resubscribed empty and `subscribe_matches` must be sent again.
- `cover_market_lifecycle` carries `KXRFQ` on-request markets, which
  `market_lifecycle_v2` and unscoped `ticker`/`trade` subscriptions leave out.

## Verification boundaries

Deterministic behavior checks cover parsing, command validation, subscription
intent/replay and mock transports. Network-gated callers must also compile via
`cargo test --all-targets --features live-tests --no-run`. Actual demo reads
and authenticated subscriptions exercise the exchange independently; offline
tests and schema alignment do not prove production deployment or write-path
qualification. Never use `--all-features` as an offline test command.

The December 31 refresh decoded unauthenticated production read-host
responses with the crate's types: events with nested markets, multivariate
collections, incentive programs and schedules, DLP programs, weather and
concert availability, and margin markets, trades, schedules and corporate
actions. `GET /markets` was rate limited and not sampled directly. New
WebSocket message types were checked against the published AsyncAPI
examples only. Published-example replay is not live-feed qualification.

Demo hosts were unreachable from the refresh environment and no credentials
were present, so no authenticated REST or WebSocket probe ran. No order,
quote, funding or administrative mutation was exercised; authenticated and
perps runtime qualification remains separate.
