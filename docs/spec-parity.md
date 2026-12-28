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
- The December 28 snapshot includes December 31, January 7, January 14 and
  TBD changelog entries. Published parsing/subscription support is not
  evidence of their live rollout: Perps pre-open sessions, opening auctions
  (`auction` channel, `is_auction_trade`) and concert cancellation markets
  are documented as not live.
- REST `GET` goes to `rest_read_origin` and every other method to
  `rest_origin`, because the dedicated trading hosts stop serving `GET`
  (demo 2026-12-28, production 2027-01-14 03:00 ET). The OpenAPI still lists
  only the trading host as its server; the split comes from the
  [environments guide](https://docs.kalshi.com/getting_started/api_environments.md).
  A `410 read_endpoint_moved` means a `GET` reached a trading host.
- Binary SBE WebSocket subprotocols are not implemented; JSON is the default
  and is unchanged. RFQ batch, flight-disruption and event-contract
  exit-trigger REST operations are `x-excluded` and stay unexposed.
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
  legacy direction and timestamp fields, and the whole-cent `portfolio_value`,
  `total_resting_order_value`, settlement `revenue`/`value` and collection
  `is_ordered`/`is_single_market_per_event`/`is_all_yes`) are `Option` plus
  `#[deprecated]`, even where the spec lists them as required, so their eventual
  removal is not a second break. Perps ignores `exchange_index`; order groups can
  hold orders on any Perps market. The cent fields round down, so a payout
  below one cent reads 0; the `_dollars` fields are exact.
- Fields the spec newly marks required (`netting_enabled`, Perps
  `underlying_ticker`, `reporting_contract_size`, `minimum_quantity`,
  `is_block_trade`, lifecycle `is_pre_open`) are `Option` so archived or
  earlier payloads still decode. `allowed_leg_misses` absent on a combo means
  the rule is unknown, not a standard combo.
- The December 10 changelog says amends no longer require `price`; the
  December 24 entry and both YAML amend schemas require `price` and `count`.
  The request types follow the YAML.
- Enums Kalshi keeps extending (`PaymentType`, Perps subaccount type, market
  status and last-update reason) carry an `Unknown` fallback so one new value
  cannot fail a whole response or frame. Transfer and payment statuses stay
  strict: an unrecognised money state is a parse error.
- Perps `instrument_type` (`future` default, `swap` for margin event
  contracts) is a body field on order create/amend/decrease and a query
  parameter on cancel and order-group writes (`MarginOrderScope`).
- Fill/order-only user hosts are documented in prose, not the AsyncAPI;
  `KalshiEnvironment::user_ws_url()` is a convenience, not a spec-derived
  value. The earlier `warp-ws` helpers are deprecated with the hosts.
- Response headers other than `Retry-After` on 429 are not surfaced:
  `X-RateLimit-*` and the `X-Retry-After` on `409 quote_timed_out`. Several
  429 codes are limits, not rate limiting (`open_rfq_limit_exceeded`,
  on-request market creation limits); retrying them does not help.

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

- `ebattle_scores` subscriptions start empty and take matches only through
  `subscribe_matches`, which the subscribe command cannot seed. Match
  selections are therefore not replayed on reconnect; resend them after
  `WsEvent::Reconnected`. Access can return to individual approval.
- `cover_market_lifecycle` carries `KXRFQ` markets that `market_lifecycle_v2`
  omits; its `created` frame has no `additional_metadata`. `event_finalized`
  and `milestone_updated` arrive on `market_lifecycle_v2`.
- Perps `exchange_status` has no snapshot; read
  `GET /margin/exchange/status` after subscribing and after every reconnect.

## Verification boundaries

Deterministic behavior checks cover parsing, command validation, subscription
intent/replay and mock transports. Network-gated callers must also compile via
`cargo test --all-targets --features live-tests --no-run`. Actual demo reads
and authenticated subscriptions exercise the exchange independently; offline
tests and schema alignment do not prove production deployment or write-path
qualification. Never use `--all-features` as an offline test command.

The December 28 refresh decoded public production read-host responses for
incentive schedules and programs, DLP programs, weather and concert
availability, Perps markets and exchange status, and replayed 49 published
event-contract and 8 published margin server examples through the owned and
borrowed parsers. Published-example replay is not live-feed qualification.

Demo hosts were unreachable from the refresh environment and no credentials
were present, so the demo read-host cutover and every authenticated REST and
WebSocket path are unverified at runtime. No order, quote, funding or
administrative mutation was exercised.
