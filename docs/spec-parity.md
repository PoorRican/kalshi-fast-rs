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
- The December 18 snapshot includes December 24 and TBD changelog entries.
  Published parsing/subscription support is not evidence of their live rollout.
  Perps pre-open fields (`is_pre_open`, `next_pre_open_ts`, `pre_open`) are
  listed as required but decode as `Option` until Kalshi launches pre-open
  sessions. Concert cancellation markets are published but not live.
- Binary (SBE) WebSocket data is opt-in by subprotocol; the client never offers
  one, so JSON remains the wire format. RFQ batch and flight-disruption REST
  operations are `x-excluded` and unimplemented.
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
  `portfolio_value`, `total_resting_order_value` and settlement `revenue` /
  `value`, the legacy multivariate-collection flags, and the top-level
  `GetEventResponse::markets`) are `Option` plus `#[deprecated]`, even where
  the spec lists them as required, so their eventual removal is not a second
  break. The whole-cent fields round down: a sub-cent scalar payout reads 0.
  Their `_dollars` replacements are on every response but not `required`
  upstream, so they are `Option` too. `Market::title` / `subtitle` carry a
  bare `deprecated: true` with no named replacement or removal date.
- `allowed_leg_misses` is omitted on non-combos and when a combo's rule is
  unknown; `None` is never evidence of a standard combo. Quotes on combos with
  a value above 0 must state the same value.
- `netting_enabled` is required on positions and reflects the subaccount's
  first order in the event, not its current netting setting.
- Amend requests require both `price` and `count` in the YAML; a December 10
  changelog entry making `price` optional was superseded on December 17. To
  change one, repeat the other.
- Perps isolated subaccounts 64-4095 report `managed_isolated`, not
  `isolated`; match both. `SettlementBoundsCancel` is named only on the
  WebSocket; REST returns an empty `last_update_reason`. Perps ignores `exchange_index`; order groups can
  hold orders on any Perps market.
- Per-user `user-ws` hosts (fills and order updates) are documented in prose,
  not the AsyncAPI; `KalshiEnvironment::user_ws_url()` is a convenience, not a
  spec-derived value. The `warp-ws` helpers are deprecated with their hosts.
- REST errors arrive as `{"error": {...}}`, as the bare object, or as a
  top-level `msg`; all three populate `KalshiError::Http::api_error`. The YAML
  still declares only the bare object.

## Subscription semantics

- Market ticker and ID filters follow each channel's documented vocabulary;
  orderbooks require tickers. CF reference feeds use `index_ids`, while Pyth
  uses `underlying_tickers`; eBattle scores use `match_ids` via
  `subscribe_matches`, which the spec offers only as an update, so the client
  replays it after each `subscribed` ack. List actions (including `matchlist`)
  do not mutate tracked selection.
- `event_finalized` and `milestone_updated` arrive on `market_lifecycle_v2`.
  `cover_market_lifecycle` carries `KXRFQ` markets, which unscoped
  subscriptions and listings leave out. Perps `exchange_status` has no
  snapshot; read REST status after each (re)subscribe.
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

The December 18 refresh was validated offline only: unit and fixture parsing
against the published schemas and examples. No demo or production request was
made, so required fields added in this refresh (`netting_enabled`, Perps
`underlying_ticker`, `reporting_contract_size`, `minimum_quantity`,
`is_block_trade`) are confirmed against the YAML, not against live responses.
No order, quote, funding or administrative mutation was exercised.
