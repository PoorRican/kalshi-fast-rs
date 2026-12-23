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
- The December 23 snapshot includes December 24, December 31, January 7, 2027
  and TBD changelog entries. Published parsing/subscription support is not
  evidence of their live rollout; pre-open sessions, opening auctions and
  on-request concert markets are explicitly not live yet.
  [Settlement floors](https://docs.kalshi.com/getting_started/settlement_bounds.md)
  are explicitly not live yet; their metadata does not authorize floor trading.
- Binary (SBE) WebSocket data is opt-in through a subprotocol offer the client
  never sends; JSON is the only supported encoding.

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

- Deprecated-but-present fields (`no_sub_title`, Perps `exchange_index`, legacy
  WebSocket direction and timestamp fields, the whole-cent `revenue`, `value`,
  `portfolio_value` and `total_resting_order_value`, and the multivariate
  collection legacy flags) are `Option` plus `#[deprecated]`, even where the
  spec lists them as required, so their eventual removal is not a second break.
  Deprecated lists (`GetEventResponse::markets`, `associated_event_tickers`)
  stay `Vec` and decode as empty when absent. Perps ignores `exchange_index`;
  order groups can hold orders on any Perps market.
- The cent fields round down, so a payout below one cent reads `0`; their
  `_dollars` replacements are exact but not `required`, and stay optional.
- Required-but-unreleased fields are `Option`: Perps REST `is_auction_trade`
  (live trades omit it) and margin lifecycle `is_pre_open`. The REST schedule's
  `is_pre_open` is required and already present on live responses.
- `allowed_leg_misses` is omitted when a combo's rule cannot be read. `None` on
  a combo market, RFQ or collection is unknown, not the standard `0`.
- The December 10 changelog made amend `price` optional; the YAML and the
  December 24 entry require both `price` and `count`, so both stay required.
- The changelog says error bodies nest under `error`; the YAML still declares
  them flat. Errors decode from `error` when present, otherwise from the top
  level; a bare top-level `msg` is only available in `raw_body`.
- Margin `last_update_reason` and `subaccount_type` carry an `Unknown` variant
  so a newly published value cannot drop a private frame or balance response.
- An `orderbook_snapshot` for a market with no recorded change can carry an
  empty `market_id` and clock 0; identify such markets by `market_ticker`.
- Read hosts and fill/order-only `user-ws` hosts are documented in prose, not
  in the specs' server lists. `rest_read_origin()` and `user_ws_url()` are
  conveniences, not spec-derived values. `GET` routing applies only to Kalshi's
  published REST hosts; a custom `rest_origin` is never rewritten. The earlier
  `warp-ws` hosts are deprecated upstream.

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
- A new `ebattle_scores` subscription is empty until `subscribe_matches` is
  sent, and `subscribe` accepts no match seed. The match selection is therefore
  not replayed after a reconnect; resend it after `subscribed`.

## Verification boundaries

Deterministic behavior checks cover parsing, command validation, subscription
intent/replay and mock transports. Network-gated callers must also compile via
`cargo test --all-targets --features live-tests --no-run`. Actual demo reads
and authenticated subscriptions exercise the exchange independently; offline
tests and schema alignment do not prove production deployment or write-path
qualification. Never use `--all-features` as an offline test command.

The December 23 refresh decoded public production reads fetched from the read
host: margin markets, trades, candlesticks and schedules; markets, events,
multivariate collections and milestones; incentive programs and schedules, DLP
programs, and weather and concert availability. It also replayed 49 published
event-contract and 8 published margin server examples through the owned and
borrowed decoders. Published-example replay is not live-feed qualification.

The demo read host was unreachable from the refresh environment, and no
credentials were available. Authenticated reads on the read host, the new
write endpoints, and every WebSocket channel remain unexercised; authenticated
and perps runtime qualification remains separate.
