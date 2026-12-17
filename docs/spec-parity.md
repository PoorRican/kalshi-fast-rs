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
- Snapshots include future-dated and TBD changelog entries (as of December 17:
  Perps pre-open sessions, stock-perps confirmations, concert markets).
  Published parsing/subscription support is not evidence of their live rollout.
- Binary SBE WebSocket subprotocols (`kalshi.predictions.sbe.v1`,
  `kalshi.margin.sbe.v1`) are not offered; connections stay on JSON. The
  separately signed external-feeds WebSocket endpoint is not implemented.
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
  break: `no_sub_title`, Market `title`/`subtitle`, Perps `exchange_index`,
  legacy REST and WebSocket direction and timestamp fields, the cent-denominated
  `portfolio_value`, `total_resting_order_value` and settlement
  `revenue`/`value`, the top-level `markets` of Get Event, and the legacy
  multivariate collection flags. Perps ignores `exchange_index`; order groups
  can hold orders on any Perps market. `CreateRFQRequest::target_cost_centi_cents`
  is deprecated upstream but carries only a doc note, because that request has
  no `Default` and an attribute would warn on every construction.
- The dollar replacements (`portfolio_value_dollars`,
  `total_resting_order_value_dollars`, `revenue_dollars`, `value_dollars`) are
  deliberately not spec-required and stay `Option`. A settlement without
  `value`/`value_dollars` has no recorded value; that is not a zero payout.
- `allowed_leg_misses` is `Option` everywhere. On a combo, `None` means the
  collection's rule is unknown, never "standard"; it is not defaulted to 0. A
  quote on a combo with a positive value must restate it.
- Amend requests follow the YAML: `price` and `count` are both required on
  Predictions and Perps. The December 10 changelog entry made `price` optional;
  the December 24 entry restores the requirement. Repeat the current price or
  total quantity to keep it.
- Shared error responses still declare a top-level body in the YAML while the
  changelog documents three live shapes. `KalshiError::Http::api_error` reads
  the object under `error`, the top-level object, or a lone `msg` (as `message`).
- `X-RateLimit-*` response headers and the `X-Retry-After` header on
  `409 quote_timed_out` are not surfaced; 429 retries use `Retry-After` when
  present and otherwise the configured backoff.
- Perps pre-open fields (`schedule.is_pre_open`, `next_pre_open_ts`, `pre_open`,
  and the lifecycle `is_pre_open`) are spec-required but tied to an unlaunched
  feature, so they are `Option` and never fabricated. REST Perps
  `last_update_reason` stays a string because its published enum is narrower
  than the WebSocket one; the WebSocket subaccount-type vocabulary is likewise
  narrower than REST (`auto_rebalance` and `swaps` are REST-only).
- `milestone_updated.milestone` is published as a free-form object and kept as
  an untyped JSON map. An orderbook snapshot for an untouched market can carry
  an empty `market_id` and clock 0; key such books by `market_ticker`.
- Per-user WebSocket hosts are documented in prose, not the AsyncAPI;
  `KalshiEnvironment::user_ws_url()` / `margin_user_ws_url()` are conveniences,
  not spec-derived values. The earlier `warp-ws` helpers are `#[deprecated]`.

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

- `ebattle_scores` match filters are update actions, not `subscribe`
  parameters, so reconnect replay restores only the bare channel; re-send
  `subscribe_matches` with the new `sid` after `Reconnected`. The Perps
  `exchange_status` channel has no snapshot; read
  `GET /margin/exchange/status` after subscribing and after each reconnect.

## Verification boundaries

Deterministic behavior checks cover parsing, command validation, subscription
intent/replay and mock transports. Network-gated callers must also compile via
`cargo test --all-targets --features live-tests --no-run`. Actual demo reads
and authenticated subscriptions exercise the exchange independently; offline
tests and schema alignment do not prove production deployment or write-path
qualification. Never use `--all-features` as an offline test command.

The December 17 refresh was offline only: no demo or production request was
made, and live-gated suites were compiled but not run. It replayed all 49
published event-contract and 5 published margin server examples through the
owned and borrowed decoders. Published-example replay is not live-feed
qualification; authenticated and perps runtime qualification remains separate.
