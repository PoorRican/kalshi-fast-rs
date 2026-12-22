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
  Hidden `x-excluded` REST operations (RFQ batches, event-contract exit
  triggers, flight disruption markets) are not a supported public contract.
  Binary SBE WebSocket subprotocols are not offered; the client speaks JSON.
  Deprecated unnested quote-detail aliases are deliberately replaced by the
  canonical RFQ-scoped operations; retired order mutations, announcements and
  multivariate lookups are removed rather than shimmed.
- Each snapshot includes future-dated and TBD changelog entries. Published
  parsing/subscription support is not evidence of their live rollout.
  [Settlement floors](https://docs.kalshi.com/getting_started/settlement_bounds.md),
  Perps pre-open sessions and on-request concert markets were explicitly not
  live at the December 22 snapshot; their metadata does not authorize trading.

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
  `Settlement::revenue`/`value`, `portfolio_value` and
  `total_resting_order_value`, and the multivariate collection flags) are
  `Option` plus `#[deprecated]`, even where the spec lists them as required, so
  their eventual removal is not a second break. List-valued ones
  (`associated_event_tickers`, top-level `GetEventResponse::markets`) stay
  `Vec` and default to empty. Perps ignores `exchange_index`; order groups can
  hold orders on any Perps market.
- The whole-cent fields round down, so a sub-cent payout reads `0`. Their
  `_dollars` replacements are on every current response but are not required
  by the schema, so they are `Option`. An omitted `value_dollars` means no
  recorded settlement value, not `"0.0000"`.
- `allowed_leg_misses` is optional everywhere: `Some(0)` is a standard combo,
  and `None` on a combo or collection means the rule is unknown, never
  standard. Quotes on a combo whose value is above 0 must state the same value.
- Required-but-conditional Perps fields decode tolerantly: `schedule` is
  required but null for 24/7 markets, and the pre-open members
  (`is_pre_open`, `next_pre_open_ts`, `pre_open`, and `is_pre_open` on the
  Perps lifecycle message) are required by the schema but default when absent,
  because pre-open sessions are not live. `settled_funds` is absent for
  subaccount-restricted keys.
- `subaccount_type` `managed_isolated` (subaccounts 64 through 4095) replaced
  `isolated` for a market's isolated subaccount; match both. Response enums
  that Kalshi has extended (`MarginSubaccountType`, `MarginMarketStatus`,
  `PaymentType`) carry an `Unknown` fallback so a new value cannot fail a page.
- REST amendments require both `price` and `count` in both specs; the
  changelog briefly made `price` optional and then reversed it.
- Per-user WebSocket hosts (`user-ws`, `margin-user-ws`) are documented in
  prose, not the AsyncAPI; `KalshiEnvironment::user_ws_url()` is a convenience,
  not a spec-derived value. The deprecated `warp-ws` helpers remain.
- REST error bodies come in three shapes (`error` object, top-level error
  object, top-level `msg` alone); all three populate `KalshiError::Http`.
  `retry_after` carries `X-Retry-After`/`Retry-After`. `X-RateLimit-*`
  headers are not surfaced, because successful calls return only the body.
- A `429` is not always rate limiting. Resource-limit codes
  (`open_rfq_limit_exceeded` and the on-request market creation limits) are
  never retried. `Cancel All` is limited to one request per minute per account.

## Subscription semantics

- Market ticker and ID filters follow each channel's documented vocabulary;
  orderbooks require tickers. CF reference feeds use `index_ids`, while Pyth
  uses `underlying_tickers`; their list actions do not mutate tracked selection.
- `ebattle_scores` selects matches only through `subscribe_matches` after the
  subscription exists; the subscribe command cannot seed them. The client
  therefore replays the subscription empty after a reconnect and does not
  restore the match selection: resend `subscribe_matches` on reconnect.
- `market_lifecycle_v2`, `trade` and `ticker` leave out on-request `KXRFQ`
  markets unless named; `cover_market_lifecycle` carries their lifecycle and
  takes no market filter. `event_finalized` and `milestone_updated` arrive on
  `market_lifecycle_v2`. Perps `exchange_status` has no snapshot: read
  `GET /margin/exchange/status` after subscribing and after every reconnect.
- `GET /communications/quotes` with `rfq_id` applies `limit` as given and must
  not be paged with the cursor; other RFQ, quote and collection listings clamp
  `limit` to their maxima and return a cursor.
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

The December 22 refresh decoded live production responses from the public
Perps market list, events with nested markets, multivariate collections,
incentive programs and schedules, DLP programs, and the weather and concert
availability endpoints. It also replayed 49 published event-contract and 5
published margin server examples through the owned and borrowed parsers.
Published-example replay is not live-feed qualification.

The demo hosts were unreachable from the refresh environment and `/markets`
was rate limited, so nested event markets stood in for the market list. No
authenticated REST or WebSocket probe ran, and no order, quote, funding or
administrative mutation was exercised; authenticated and perps runtime
qualification remains separate.
