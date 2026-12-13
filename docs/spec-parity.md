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
- The December 13 snapshot includes entries dated through December 17 and
  TBD changelog entries (order-group multipliers, enforced list maxima, the
  nested error model, Perps order `subaccount`, concert markets).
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

- Deprecated-but-present fields (`no_sub_title`, Perps `exchange_index`,
  legacy REST and WebSocket direction and timestamp fields, the whole-cent
  `portfolio_value`, `total_resting_order_value`, settlement `revenue` and
  `value`, the multivariate collection flags `is_ordered`,
  `is_single_market_per_event`, `is_all_yes` and `associated_event_tickers`,
  market `title`/`subtitle`, event `category`, and the top-level `markets` of
  Get Event) are `Option` or default-tolerant plus `#[deprecated]`, even where
  the spec lists them as required, so their eventual removal is not a second
  break. Perps ignores `exchange_index`; order groups can hold orders on any
  Perps market. `CreateRFQRequest::target_cost_centi_cents` is deprecated
  upstream but only documented as such: a `#[deprecated]` field on a request
  struct without `Default` would warn on every construction.
- The dollar replacements (`portfolio_value_dollars`,
  `total_resting_order_value_dollars`, `revenue_dollars`, `value_dollars`) are
  on every current response but deliberately not `required` in the YAML, so
  they are `Option`. The cent fields round down: a sub-cent scalar payout
  reads `value: 0`. An omitted `value`/`value_dollars` means no recorded
  settlement value, not a payout of zero.
- `allowed_leg_misses` is optional everywhere it appears (market, RFQ,
  collection, `rfq_created`, `rfq_batch_created`). `Some(0)` is a standard
  combo; `None` on a combo means the rule could not be read, not standard.
  A quote on a combo whose value is above 0 must send the same value.
- Amend requests (Predictions and Perps) omit `price` to keep the resting
  price. An explicit `"0.0000"` is a price change and is rejected; it is not
  a "keep" sentinel.
- REST error bodies come in three shapes (under `error`, the same object at
  the top level, or a lone top-level `msg`). All decode into
  `KalshiError::Http::api_error`, with `msg` read as `message`; `raw_body` is
  always retained. Response headers (`X-RateLimit-*`, the quote
  `X-Retry-After`) are not surfaced; 429 retries use `Retry-After` when
  present and otherwise the configured backoff.
- List `limit` maxima on RFQs (100), quotes (500) and multivariate collections
  (200) are clamped server-side, not rejected; the client does not pre-validate
  them. With `rfq_id`, Get Quotes applies `limit` as given and that listing
  must not be paged with the cursor.
- `MarketPosition::netting_enabled` and Perps `MarginTrade::is_block_trade`,
  `MarginMarket::{underlying_ticker, reporting_contract_size, minimum_quantity}`
  are required by the YAML and by the crate; older captured payloads without
  them no longer decode.
- Per-user `user-ws` hosts (and the deprecated `warp-ws` hosts they replace)
  are documented in prose, not the AsyncAPI; `KalshiEnvironment::user_ws_url()`
  and `margin_user_ws_url()` are conveniences, not spec-derived values.
- The binary `kalshi.predictions.sbe.v1` / `kalshi.margin.sbe.v1` WebSocket
  subprotocols are not offered or decoded; connections negotiate JSON, the
  server default.
- On-request market endpoints cover weather points and concerts. The flight
  disruption, RFQ batch and event-contract exit-trigger REST operations are
  `x-excluded` and not exposed. Concert markets are published but not live.

## Subscription semantics

- `cover_market_lifecycle` carries on-request (`KXRFQ…`) markets, which
  `market_lifecycle_v2` and unscoped `trade`/`ticker` subscriptions leave out.
  `event_finalized` and `milestone_updated` arrive on `market_lifecycle_v2`.
- `ebattle_scores` starts empty: the subscribe command cannot seed matches,
  so `subscribe_matches` selections are not part of reconnect replay. Send
  them again after `WsEvent::Reconnected`. `msg.data` stays a JSON-encoded
  string. Perps `exchange_status` has no snapshot; read the REST status after
  subscribing and after every reconnect.
- A Predictions `orderbook_snapshot` for a market with no recorded change can
  carry an empty `market_id` and `clock` 0; key books by `market_ticker`.
- Perps `subaccount_type` is one enum across REST and WebSocket. A market's
  isolated subaccount (64-4095) now reports `managed_isolated`; match both it
  and `isolated`. `swaps` wallets number 1-63 in their own space.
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

The December 13 refresh decoded unauthenticated production REST reads of
markets (open combos and settled), nested events, multivariate events and
collections, historical markets, trades, milestones, incentive programs and
schedules, DLP programs, weather and concert availability, exchange status,
and Perps markets and trades, with no unmodeled top-level keys on the
flattened types. It also replayed 49 published event-contract and 4 published
margin server examples through the owned and borrowed decoders.
Published-example replay is not live-feed qualification.

The demo hosts were unreachable from the refresh environment and no
credentials were present, so no authenticated REST or WebSocket probe ran.
No order, quote, funding or administrative mutation was exercised;
authenticated and perps runtime qualification remains separate.
