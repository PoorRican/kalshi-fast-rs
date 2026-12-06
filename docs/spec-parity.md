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
- The December 6 snapshot includes entries labeled through December 15 and
  TBD. Published parsing/subscription support is not evidence of their live
  rollout; `GET /dlp_programs` returned 404 in production on that date.
- The opt-in binary encoding (`kalshi.predictions.sbe.v1`,
  `kalshi.margin.sbe.v1`) is not implemented. The client never offers the
  subprotocol, so every connection stays on JSON, the documented default.
- Hidden `x-excluded` operations include RFQ batches, flight disruption
  markets and event-contract exit triggers; only their WebSocket messages,
  which the AsyncAPI publishes, are modeled.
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
  `portfolio_value`, `total_resting_order_value`, settlement `revenue`/`value`,
  and collection `is_ordered`) are `Option` plus `#[deprecated]`, even where
  the spec lists them as required, so their eventual removal is not a second
  break. Their dollar replacements are `Option` because Kalshi deliberately
  leaves them out of `required`. An omitted `value_dollars` means no recorded
  settlement value, not a payout of `"0.0000"`.
- `allowed_leg_misses` is absent on non-combos and on combos whose rule cannot
  be read. `None` is therefore not `Some(0)`; never price a combo as standard
  from an absent value.
- Perps `MarginMarket::underlying_ticker` is required in the schema, but
  production responses sampled on December 6 omit it, so it is `Option`.
  Candlestick `ask` OHLC values are required but nullable (empty book).
- Perps `subaccount_type` reports `managed_isolated` where it used to report
  `isolated`; match both. `MarginSubaccountType` and `MarginLastUpdateReason`
  keep an `Unknown` fallback so a new value cannot fail a whole frame or page.
- Amend `price` is optional; `None` keeps the resting price, and an explicit
  `"0.0000"` is rejected as a price change. Perps ignores `exchange_index`; order groups can
  hold orders on any Perps market.
- The per-user `user-ws` hosts (`fill` and `user_orders` today) are documented
  in prose, not the AsyncAPI; `KalshiEnvironment::user_ws_url()` is a
  convenience, not a spec-derived value. The `warp-ws` helpers are deprecated
  with the hosts.
- A `429` can be a non-rate limit (open RFQ limit, on-request market creation
  limits) where retrying does not help. Default retries cover only `GET` and
  `DELETE`, so these `POST` refusals surface immediately; check the error code
  before enabling non-idempotent retries.

## Subscription semantics

- Market ticker and ID filters follow each channel's documented vocabulary;
  orderbooks require tickers. CF reference feeds use `index_ids`, while Pyth
  uses `underlying_tickers`; their list actions do not mutate tracked selection.
- `ebattle_scores` starts empty and `subscribe` cannot seed matches, so a match
  selection is not tracked or replayed. After `WsEvent::Reconnected`, resend
  `subscribe_matches` with the new `sid`. `msg.data` stays a raw JSON string.
- `cover_market_lifecycle` carries `KXRFQ` markets that `market_lifecycle_v2`
  leaves out; its `created` message has no `additional_metadata`.
- The Perps `exchange_status` channel has no snapshot and each message carries
  only the flag that changed; an absent flag means unchanged.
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

The December 6 refresh decoded unauthenticated production reads of markets,
events, multivariate events and collections, incentive programs and schedules,
weather and concert availability, and Perps markets, trades, candlesticks,
schedules and exchange status with the crate's types. It also replays the 48
server examples published in the AsyncAPI through the owned and borrowed
parsers. Published-example replay is not live-feed qualification.

The demo hosts were unreachable from the refresh environment, and no
credentials were present, so no authenticated REST or WebSocket probe and no
order, quote, funding or market-creation mutation was exercised.
`MarketPosition::netting_enabled` and the settlement and balance dollar fields
are modeled from the schema alone.
