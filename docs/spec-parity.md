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
- The December 7 snapshot includes entries headed December 10, December 15
  and TBD. Published parsing/subscription support is not evidence of their
  live rollout; `GET /dlp_programs` still returned 404 in production that day,
  and Kalshi documents on-request concert markets as not live yet.
- The optional binary (SBE) subprotocols are not implemented. The handshake
  never sends `Sec-WebSocket-Protocol`, so connections stay on the JSON default.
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
  legacy WebSocket direction and timestamp fields, whole-cent
  `portfolio_value`, settlement `revenue`/`value`,
  `total_resting_order_value`, and collection `is_ordered`) are `Option` plus
  `#[deprecated]`, even where the spec lists them as required, so their eventual
  removal is not a second break. Perps ignores `exchange_index`; order groups can
  hold orders on any Perps market.
- The fixed-point replacements (`portfolio_value_dollars`, `revenue_dollars`,
  `total_resting_order_value_dollars`) are on every response but deliberately
  not listed as required upstream, so they are `Option`. Settlement `value` and
  `value_dollars` are both omitted when no settlement value is recorded; that
  is not a payout of `"0.0000"`.
- `allowed_leg_misses` is never defaulted. `None` on a combo market, RFQ or
  collection means the rule is unknown (quotes are refused), not standard.
- `netting_enabled` and Perps `minimum_quantity` / `is_block_trade` are
  required as published. `MarginMarket.underlying_ticker` is schema-required
  but production omitted it on 2026-12-07, so it stays `Option`.
- Isolated Perps rows now report `managed_isolated`; accept it alongside
  `isolated`. A `swaps` row's subaccount number (1 through 63) is a swaps
  code, not a numbered subaccount.
- Amend requests omit `price` when `None` to keep the resting price. A price
  of `"0.0000"` is a price change and is rejected upstream.
- `KalshiError::Http::retry_after` carries `Retry-After` or `X-Retry-After`
  (the remaining quote timeout on `409 quote_timed_out`). Kalshi `429`
  responses carry neither; `X-RateLimit-*` headers are not surfaced.
- Per-user (`user-ws`) and deprecated `warp-ws` hosts are documented in prose,
  not the AsyncAPI; the `KalshiEnvironment` URL helpers are conveniences, not
  spec-derived values. External feeds are migrating to dedicated
  `external-feeds` hosts with the old URLs still supported; set `ws_url`
  explicitly to use them.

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

- eBattle match filters are not replayed on reconnect: `subscribe` has no
  `match_ids` seed, so re-send `subscribe_matches` after `Reconnected` once
  the new `sid` is acknowledged. `ebattle_scores.data` stays a raw JSON string.
- `market_lifecycle_v2` leaves out on-request (`KXRFQ`) markets; their
  lifecycle arrives on `cover_market_lifecycle`. `event_finalized` is not sent
  for `KXMVE` or `KXRFQ` events. An `orderbook_snapshot` for a market with no
  recorded change can carry an empty `market_id` and clock 0; identify it by
  `market_ticker`.
- Perps `exchange_status` sends no snapshot and an absent flag means
  unchanged, not false; read `GET /margin/exchange/status` after each
  (re)subscribe.

## Verification boundaries

Deterministic behavior checks cover parsing, command validation, subscription
intent/replay and mock transports. Network-gated callers must also compile via
`cargo test --all-targets --features live-tests --no-run`. Actual demo reads
and authenticated subscriptions exercise the exchange independently; offline
tests and schema alignment do not prove production deployment or write-path
qualification. Never use `--all-features` as an offline test command.

The December 7 refresh parsed public production responses for markets
(including combos), events, multivariate collections, incentive programs and
schedules, weather and concert availability, and Perps markets and trades with
the crate's types. Demo hosts were unreachable from the refresh environment.
Published WebSocket examples were replayed offline; that is not live-feed
qualification.

Authenticated REST and WebSocket probes were not run: the checkout had no
credentials and live-network suites need the owner's authorization. No order,
quote, funding or administrative mutation was exercised; authenticated and
perps runtime qualification remains separate.
