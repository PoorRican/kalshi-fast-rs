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
- The December 27 snapshot includes changelog entries dated December 31,
  January 7, 2027 and TBD. Published parsing/subscription support is not
  evidence of their live rollout: margin pre-open sessions, the margin
  `auction` channel and on-request concert markets are explicitly not live.
  [Settlement floors](https://docs.kalshi.com/getting_started/settlement_bounds.md)
  are explicitly not live yet; their metadata does not authorize floor trading.
- REST is split across two hosts per
  [API environments](https://docs.kalshi.com/getting_started/api_environments.md):
  every `GET`, authenticated or not, Predictions or Margin, goes to
  `KalshiEnvironment::rest_read_origin`; `POST`, `PUT` and `DELETE` go to
  `rest_origin`. The OpenAPI `servers` blocks list only the trading hosts, so
  the read origin is prose-derived. Paths and signing are identical. A read
  that follows a write therefore lands on a different host; do not assume it
  observes that write immediately. Kalshi will stop serving `GET` on the
  trading hosts on an unannounced date; `with_single_rest_origin()` restores
  one host until then.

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
  legacy WebSocket direction and timestamp fields, the whole-cent
  `portfolio_value`, settlement `revenue`/`value` and
  `total_resting_order_value`, the multivariate collection legacy flags, and
  the top-level `markets` of Get Event) are `Option` or defaulted plus
  `#[deprecated]`, even where the spec lists them as required, so their eventual
  removal is not a second break. Perps ignores `exchange_index`; order groups can
  hold orders on any Perps market.
- The whole-cent fields round down, so a sub-cent scalar payout reads `0`
  there; use the `_dollars` fields. `Settlement::value_dollars` is omitted when
  a market has no recorded settlement value, which is not a payout of
  `"0.0000"`.
- Older REST deprecations that the YAML flags but that predate the December
  refresh (`Market::title`/`subtitle`, `EventData::category`, the legacy
  `side`/`action`/`taker_side` on orders, fills and trades, and
  `CreateRFQRequest::target_cost_centi_cents`) stay optional and documented
  but are not `#[deprecated]`: the YAML names no replacement for the market
  titles, and annotating them would warn on nearly every consumer.
- Required-but-conditional fields are `Option`. `MarketPosition::netting_enabled`
  is required on REST positions but absent from the WebSocket position payload
  that converts into the same struct. Margin `market_lifecycle_v2`
  `is_pre_open` and margin WebSocket `trade.is_block_trade` are required by
  the AsyncAPI, but their rollout is TBD or could not be observed, so an absent
  value stays `None`. The REST counterparts (`MarginMarketSchedule::is_pre_open`,
  `MarginTrade::is_block_trade`/`is_auction_trade`) are served by production
  and are required.
- `allowed_leg_misses` is present on combos and omitted otherwise. A combo or
  collection without it has an unknown rule and is not a standard (`0`) one.
  Quotes must restate a value above `0`.
- `MarginSubaccountType` and `MarginLastUpdateReason` carry an `Unknown`
  catch-all because Kalshi has extended both without notice to exhaustive
  clients; `managed_isolated` replaces `isolated` for a market's isolated
  subaccount, so match both.
- `instrument_type` selects margin event contracts (`swap`); omitting it means
  perpetual futures. It is a body field on order create/amend/decrease and a
  query parameter on cancel and order-group writes (`MarginWriteScope`).
- Fill/order-only `user-ws` hosts (and the deprecated `warp-ws` hosts) are
  documented in prose, not the AsyncAPI; `KalshiEnvironment::user_ws_url()` is
  a convenience, not a spec-derived value.
- A `429` carries bucket headers instead of `Retry-After`; the client waits
  until the bucket affords the request's cost. A `429` with any code other
  than `too_many_requests` is a quota (open RFQ limit, on-request market
  creation limits) and is not retried.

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
- `ebattle_scores` has no subscribe-time match filter: a subscription is empty
  until `subscribe_matches` is sent. Reconnect replay therefore restores the
  channel but not the match selection; resend it after `WsEvent::Reconnected`.
  `cover_market_lifecycle` takes no filter and carries `KXRFQ` markets, which
  `market_lifecycle_v2` and unscoped `ticker`/`trade` subscriptions leave out.
- Margin `exchange_status` and `auction` send no snapshot. Read
  `GET /margin/exchange/status` after subscribing and after every reconnect.

## Verification boundaries

Deterministic behavior checks cover parsing, command validation, subscription
intent/replay and mock transports. Network-gated callers must also compile via
`cargo test --all-targets --features live-tests --no-run`. Actual demo reads
and authenticated subscriptions exercise the exchange independently; offline
tests and schema alignment do not prove production deployment or write-path
qualification. Never use `--all-features` as an offline test command.

The December 27 refresh parsed unauthenticated production responses from the
read host (`external-api-read.kalshi.com`) with the updated types: markets,
events with nested markets, margin markets, margin trades, margin corporate
actions, incentive programs and schedules, DLP programs, weather and concert
availability, multivariate collections, historical cutoff and margin exchange
status. Demo hosts were unreachable from the refresh environment, so the demo
read host and the `user-ws` hosts were not contacted.

No authenticated REST or WebSocket probe ran: the checkout had no `.env.test`
or `test_key.pem`. New WebSocket messages are covered by frames built from the
AsyncAPI, not captured traffic. No order, quote, funding or administrative
mutation was exercised; authenticated and perps runtime qualification remains
separate.
