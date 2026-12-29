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
- REST uses two origins per environment: `GET` goes to the read host
  (`external-api-read.*`), every other method to the trading host. The OpenAPI
  `servers` block still lists only the production trading host; the split is
  documented in [API environments](https://docs.kalshi.com/getting_started/api_environments.md),
  not in the YAML.
- On-request markets (`/weather_point_markets`, `/concert_cancellation_markets`)
  are modeled as published. Concert markets were announced as not live; the
  `x-excluded` flight-disruption, RFQ-batch REST and event-contract exit-trigger
  operations stay unexposed.
- Each snapshot includes future-dated and TBD changelog entries.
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
- `metadata_updated` is published as its own message but keeps the
  `market_lifecycle_v2` wire type, so it stays on `WsMarketLifecycleV2`.
  `cover_market_lifecycle` (`KXRFQ` markets) reuses that struct and never
  carries `additional_metadata`; read title, rules and strike over REST.
  `event_finalized` is sent on `market_lifecycle_v2` only; multivariate and
  cover events never emit it.
- `milestone_updated` is best-effort and embeds the full REST milestone as an
  owned value, even on the borrowed path; order revisions by
  `last_updated_ts_us`.
- eBattle match filters cannot be seeded on subscribe, so they are not
  replayed after a reconnect: resend `subscribe_matches`. `data` stays an
  undecoded JSON string.
- Margin WebSocket `is_pre_open` and trade `is_block_trade` are required in the
  YAML but `Option` here; absent is not `false`. `MarginWsSubaccountType`
  follows the AsyncAPI's three values with an `Unknown` catch-all, because the
  Perps REST enum (`MarginSubaccountType`) already lists more. The margin
  `auction` channel is published but pre-open sessions are not live;
  `exchange_status` has no snapshot, so read `GET /margin/exchange/status`
  after every connect.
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
  break: `no_sub_title`, market `title`/`subtitle`, event `category`, the
  top-level `markets` of Get Event, the multivariate collection legacy flags,
  whole-cent `portfolio_value`, `total_resting_order_value` and settlement
  `value`/`revenue`, REST and WebSocket legacy direction and timestamp fields,
  and Perps `exchange_index`. Perps ignores `exchange_index`; order groups can
  hold orders on any Perps market.
- The fixed-point replacements `portfolio_value_dollars`,
  `total_resting_order_value_dollars`, `revenue_dollars` and `value_dollars`
  are deliberately not listed as required upstream, so they are `Option`. A
  settlement without `value_dollars` has no recorded settlement value; that is
  not a payout of `"0.0000"`.
- `allowed_leg_misses` is `Option` on markets, RFQs and collections: absent on
  a non-combo, and absent on a combo whose rule cannot be read. Absence never
  means a standard combo. A quote must echo a value above `0`.
- Required-but-conditional Perps fields are `Option`: the schedule's
  `is_pre_open`/`next_pre_open_ts`/`pre_open` and trade `is_auction_trade`
  (pre-open sessions and opening auctions have no launch date), and corporate
  action `halts_trading`/`adjust_mark_price` (required from the December 31
  release; production omitted them on December 29). Balance `settled_funds` is
  omitted for subaccount-restricted keys.
- `MarginMarketStatus` follows the published `inactive`/`active`/`finalized`
  set and `MarginCorporateActionStatus` the published
  `scheduled`/`cancelled`/`applied` set; these enums are closed, so an
  unpublished value is a parse error rather than a silent default.
- Amend requests keep `count` and `price` required on Predictions and Perps, as
  the YAML does. The December 10 changelog entry made `price` optional; the
  December 24 entry requires both again.
- REST error bodies come in three shapes (`{"error": {...}}`, the bare error
  object, and `{"msg": ...}`); all three are read into `KalshiError::Http`'s
  `api_error`, with `msg` exposed as `message`. Rate-limit response headers
  (`X-RateLimit-*`, `X-Retry-After`) are not surfaced.
- Fill/order-only user hosts (`user-ws`, `margin-user-ws`) are documented in
  prose, not the AsyncAPI; `KalshiEnvironment::user_ws_url()` is a convenience,
  not a spec-derived value. The earlier `warp-ws` hosts are deprecated.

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

## Verification boundaries

Deterministic behavior checks cover parsing, command validation, subscription
intent/replay and mock transports. Network-gated callers must also compile via
`cargo test --all-targets --features live-tests --no-run`. Actual demo reads
and authenticated subscriptions exercise the exchange independently; offline
tests and schema alignment do not prove production deployment or write-path
qualification. Never use `--all-features` as an offline test command.

The December 29 refresh decoded live public responses from the production
read host with the updated types: margin markets, margin trades, margin
corporate actions, markets, multivariate collections, incentive programs,
incentive schedules, DLP programs, exchange status, and the weather and
concert availability endpoints. It also replayed the published AsyncAPI
examples (49 event-contract, 8 margin). Published-example replay is not
live-feed qualification.

The demo hosts were unreachable from the refresh environment and no
credentials were present, so the demo read host, every authenticated REST and
WebSocket path, and all write paths were not exercised. No order, quote,
funding or administrative mutation was attempted.
