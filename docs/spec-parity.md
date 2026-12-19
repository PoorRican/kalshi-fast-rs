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
- The December 19 snapshot includes December 24 and TBD changelog entries.
  Published parsing/subscription support is not evidence of their live rollout.
  [Settlement floors](https://docs.kalshi.com/getting_started/settlement_bounds.md),
  perps pre-open sessions and on-request concert markets are explicitly not
  live yet; their metadata does not authorize trading them.
- The binary (SBE) WebSocket subprotocols are not offered; connections stay on
  the default JSON encoding. Hidden `x-excluded` RFQ batch, flight disruption
  and predictions exit-trigger REST operations are not exposed, although the
  published RFQ batch WebSocket notifications are parsed.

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
  timestamp fields, the whole-cent `portfolio_value`, `total_resting_order_value`
  and settlement `revenue`/`value`, the legacy multivariate collection flags and
  `associated_event_tickers`, and the top-level `GetEventResponse::markets`.
  Perps ignores `exchange_index`; order groups can hold orders on any Perps market.
- The whole-cent fields round down, so a sub-cent scalar payout reads 0. Their
  `_dollars` replacements are not listed as required and stay optional. An
  omitted settlement `value_dollars` means no recorded settlement value, not a
  payout of `"0.0000"`.
- `allowed_leg_misses` is optional everywhere it appears. Absence means the
  combo's rule is unknown (or the market is not a combo), never a standard
  combo; a quote on a combo whose value is above 0 must repeat it.
- Required-but-conditional fields stay optional: perps `is_pre_open`,
  `next_pre_open_ts` and `pre_open` are listed as required while pre-open
  sessions have no launch date, and `GetMarginBalanceResponse::settled_funds`
  is omitted for subaccount-restricted keys. An absent `is_pre_open` is `None`,
  not `false`.
- Amend requests keep `price` and `count` required, as the specs list them.
  The changelog briefly made `price` optional (December 10) and then required
  both again (December 24); repeat the current value to keep it.
- A new `orderbook_snapshot` can carry an empty `market_id` and `clock` 0 for a
  market with no recorded change. Identify such markets by `market_ticker`.
- Per-user `user-ws` hosts (and the deprecated `warp-ws` hosts they replace)
  are documented in prose, not the AsyncAPI; `KalshiEnvironment::user_ws_url()`
  is a convenience, not a spec-derived value.
- REST error bodies are read under `error` when present and otherwise from the
  top level. A `400` that carries only `msg` leaves `api_error` empty; read
  `raw_body`. Response headers (`X-RateLimit-*`, `X-Retry-After`) are not
  surfaced, and the client-side limiter does not consume them.

## Subscription semantics

- Market ticker and ID filters follow each channel's documented vocabulary;
  orderbooks require tickers. CF reference feeds use `index_ids`, while Pyth
  uses `underlying_tickers`; their list actions do not mutate tracked selection.
- `ebattle_scores` starts empty: `subscribe` takes no match IDs, so matches are
  selected with `subscribe_matches` afterwards. That selection cannot be folded
  into replayable subscribe parameters; send it again after a reconnect.
- `market_lifecycle_v2` leaves out multivariate (`KXMVE`) and on-request cover
  (`KXRFQ`) markets, which have their own lifecycle channels. `trade` and
  `ticker` deliver `KXRFQ` markets only to subscriptions that name them.
- The perps `exchange_status` channel has no snapshot; read
  `GET /margin/exchange/status` after subscribing and after every reconnect.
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

The December 19 refresh was offline only: the automation environment could
not reach the Kalshi API hosts, so no demo REST read or WebSocket probe ran,
public or authenticated. It replayed the 49 published event-contract and 5
published margin server examples through the owned and borrowed decoders, plus
the 12 captured control/orderbook frames, and checked every touched struct
against the property and `required` sets of the four specs. Published-example
replay is not live-feed qualification.

The fields and endpoints added by this refresh have therefore not been
observed on the wire. No order, quote, funding or administrative mutation was
exercised; authenticated and perps runtime qualification remains separate.
