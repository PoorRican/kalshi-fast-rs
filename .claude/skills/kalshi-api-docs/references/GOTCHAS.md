# Gotchas

## WebSocket Connections Require Auth

This applies to WebSockets.

- Even channels labeled `public` still require an authenticated WebSocket handshake.
- In WebSocket docs, `public` means public market data, not anonymous access.

## Multiple URLs Exist

The external API hosts were introduced on 2026-05-07. Use these:

- Live REST root: `https://external-api.kalshi.com/trade-api/v2` for `POST`/`PUT`/`DELETE`;
  `https://external-api-read.kalshi.com/trade-api/v2` for every `GET`
- Live WebSocket root: `wss://external-api-ws.kalshi.com/trade-api/ws/v2`
- Demo REST root: `https://external-api.demo.kalshi.co/trade-api/v2` for `POST`/`PUT`/`DELETE`;
  `https://external-api-read.demo.kalshi.co/trade-api/v2` for every `GET`
- Demo WebSocket root: `wss://external-api-ws.demo.kalshi.co/trade-api/ws/v2`
- Demo credentials are separate from live credentials.

The dedicated trading hosts stop accepting `GET` on 2026-12-28 (demo) and 2027-01-14 (production).
The shared hosts (`api.elections.kalshi.com`, `demo-api.kalshi.co`) still accept reads and writes;
the crate has not used them since 0.5.0, and the bundled scripts still do.
