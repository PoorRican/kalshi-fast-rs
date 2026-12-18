use crate::auth::KalshiAuth;
use crate::env::KalshiEnvironment;
use crate::error::KalshiError;
#[cfg(feature = "timed-reader")]
use crate::ws::event::WsTimedEvent;
use crate::ws::event::{WsEvent, WsEventReceiver, WsReaderConfig};
use crate::ws::low_level::WsLowLevelClient;
use crate::ws::protocol::{Channel, EventContractProtocol, WsProtocol};
use crate::ws::reader::reader_loop;
use crate::ws::reconnect::WsReconnectConfig;
use crate::ws::subscription::{SubscriptionTracker, follow_up_frame};
use crate::ws::types::{
    WsListSubscriptionsCmd, WsMessageV2, WsSubscribeCmd, WsSubscriptionParamsV2, WsUnsubscribeCmd,
    WsUnsubscribeParamsV2, WsUpdateSubscriptionCmd, WsUpdateSubscriptionParamsV2,
    validate_subscription, validate_update,
};

use std::marker::PhantomData;
use std::sync::Arc;
use tokio::sync::{Mutex, mpsc, watch};
use tokio::task::JoinHandle;
#[cfg(feature = "timed-reader")]
use tokio::time::Instant;
use tokio::time::{Duration, sleep, timeout as tokio_timeout};
use tokio_tungstenite::tungstenite::Message;

pub type KalshiWsClient = GenericWsClient<EventContractProtocol>;
pub type MarginWsClient = GenericWsClient<super::protocol::MarginProtocol>;

pub struct GenericWsClient<P: WsProtocol> {
    env: KalshiEnvironment,
    auth: Option<KalshiAuth>,
    client: Option<WsLowLevelClient<P>>,
    config: WsReconnectConfig,
    tracker: Arc<Mutex<SubscriptionTracker<P>>>,
    reader: Option<WsEventReceiver<P::Message>>,
    outgoing: Option<mpsc::Sender<Message>>,
    shutdown: Option<watch::Sender<bool>>,
    reader_task: Option<JoinHandle<()>>,
    reader_shutdown_timeout: Duration,
    _protocol: PhantomData<P>,
}

impl<P: WsProtocol> GenericWsClient<P> {
    /// Connect with auth headers for private channels.
    pub async fn connect_authenticated(
        env: KalshiEnvironment,
        auth: KalshiAuth,
        config: WsReconnectConfig,
    ) -> Result<Self, KalshiError> {
        let client = WsLowLevelClient::<P>::connect_authenticated_within(
            env.clone(),
            auth.clone(),
            config.connect_timeout,
        )
        .await?;
        Ok(Self {
            env,
            auth: Some(auth),
            client: Some(client),
            config,
            tracker: Arc::new(Mutex::new(SubscriptionTracker::default())),
            reader: None,
            outgoing: None,
            shutdown: None,
            reader_task: None,
            reader_shutdown_timeout: Duration::from_secs(5),
            _protocol: PhantomData,
        })
    }

    /// Subscribe to one or more channels using this protocol's subscription params.
    pub async fn subscribe(&mut self, params: P::SubscribeParams) -> Result<u64, KalshiError> {
        P::validate_subscribe(&params)?;
        let id = self.tracker.lock().await.next_cmd_id();

        let cmd = WsSubscribeCmd {
            id,
            cmd: "subscribe",
            params: params.clone(),
        };

        let text = serde_json::to_string(&cmd)?;
        {
            let mut tracker = self.tracker.lock().await;
            tracker.record_subscribe_cmd(id, params);
        }

        if let Err(err) = self.send_command(Message::Text(text)).await {
            let mut tracker = self.tracker.lock().await;
            tracker.drop_pending_subscribe(id);
            return Err(err);
        }

        Ok(id)
    }

    async fn send_command(&mut self, msg: Message) -> Result<(), KalshiError> {
        if let Some(sender) = &self.outgoing {
            sender
                .send(msg)
                .await
                .map_err(|_| KalshiError::Ws("websocket writer closed".to_string()))?;
            return Ok(());
        }
        if let Some(client) = &mut self.client {
            return client.send_raw(msg).await;
        }
        Err(KalshiError::Ws(
            "websocket client not connected".to_string(),
        ))
    }

    /// Unsubscribe from one or more subscriptions by SID.
    pub async fn unsubscribe(&mut self, params: WsUnsubscribeParamsV2) -> Result<u64, KalshiError> {
        if params.sids.is_empty() {
            return Err(KalshiError::InvalidParams(
                "unsubscribe: at least one sid is required".to_string(),
            ));
        }

        let id = self.tracker.lock().await.next_cmd_id();

        let cmd = WsUnsubscribeCmd {
            id,
            cmd: "unsubscribe",
            params: params.clone(),
        };

        let text = serde_json::to_string(&cmd)?;
        {
            let mut tracker = self.tracker.lock().await;
            tracker.record_unsubscribe_cmd(id, params.sids);
        }

        if let Err(err) = self.send_command(Message::Text(text)).await {
            let mut tracker = self.tracker.lock().await;
            tracker.drop_pending_unsubscribe(id);
            return Err(err);
        }

        Ok(id)
    }

    /// Request a list of active subscriptions from the server.
    pub async fn list_subscriptions(&mut self) -> Result<u64, KalshiError> {
        let id = self.tracker.lock().await.next_cmd_id();

        let cmd = WsListSubscriptionsCmd {
            id,
            cmd: "list_subscriptions",
        };
        let text = serde_json::to_string(&cmd)?;
        self.send_command(Message::Text(text)).await?;
        Ok(id)
    }

    pub async fn start_reader(
        &mut self,
        config: WsReaderConfig,
    ) -> Result<WsEventReceiver<P::Message>, KalshiError> {
        if self.reader.is_some() {
            return Err(KalshiError::InvalidParams(
                "websocket reader already started".to_string(),
            ));
        }
        if config.buffer_size == 0 {
            return Err(KalshiError::InvalidParams(
                "websocket reader buffer_size must be > 0".to_string(),
            ));
        }
        if let Some(interval) = self.config.ping_interval
            && interval.is_zero()
        {
            return Err(KalshiError::InvalidParams(
                "ping_interval must be greater than zero".to_string(),
            ));
        }
        if self.config.ping_interval.is_some() && self.config.pong_timeout.is_zero() {
            return Err(KalshiError::InvalidParams(
                "pong_timeout must be greater than zero when ping_interval is set".to_string(),
            ));
        }

        let client = self
            .client
            .take()
            .ok_or_else(|| KalshiError::Ws("websocket client not connected".to_string()))?;

        let (event_tx, event_rx) = mpsc::channel(config.buffer_size);
        let (outgoing_tx, outgoing_rx) = mpsc::channel(config.buffer_size);
        let (shutdown_tx, shutdown_rx) = watch::channel(false);

        let tracker = self.tracker.clone();
        let env = self.env.clone();
        let auth = self.auth.clone();
        let reconnect_cfg = self.config.clone();

        let task = tokio::spawn(async move {
            reader_loop::<P>(
                client,
                env,
                auth,
                reconnect_cfg,
                tracker,
                event_tx,
                outgoing_rx,
                shutdown_rx,
                config.mode,
            )
            .await;
        });

        let receiver = WsEventReceiver::new(event_rx);
        self.reader = Some(receiver.clone());
        self.outgoing = Some(outgoing_tx);
        self.shutdown = Some(shutdown_tx);
        self.reader_task = Some(task);

        Ok(receiver)
    }

    /// Configure how long [`close`](Self::close) waits for the reader task.
    pub fn shutdown_timeout(&mut self, timeout: Duration) -> &mut Self {
        self.reader_shutdown_timeout = timeout;
        self
    }

    /// Gracefully close the WebSocket and stop background tasks.
    pub async fn close(&mut self) -> Result<(), KalshiError> {
        if let Some(sender) = &self.outgoing {
            let _ = sender.send(Message::Close(None)).await;
        } else if let Some(client) = &mut self.client {
            let _ = client.close().await;
        }

        self.signal_shutdown();
        self.outgoing = None;

        if let Some(mut task) = self.reader_task.take() {
            match tokio_timeout(self.reader_shutdown_timeout, &mut task).await {
                Ok(joined) => {
                    if let Err(err) = joined
                        && !err.is_cancelled()
                    {
                        return Err(KalshiError::Ws(format!(
                            "websocket reader task failed: {err}",
                        )));
                    }
                }
                Err(_) => {
                    task.abort();
                    return Err(KalshiError::Ws(format!(
                        "websocket reader shutdown timed out after {:?}",
                        self.reader_shutdown_timeout
                    )));
                }
            }
        }

        self.reader = None;
        self.shutdown = None;
        self.client = None;

        Ok(())
    }

    /// Wait for the next event (message, reconnect, or disconnect).
    pub async fn next_event(&mut self) -> Result<WsEvent<P::Message>, KalshiError> {
        if let Some(reader) = &self.reader {
            return reader
                .next()
                .await
                .ok_or_else(|| KalshiError::Ws("websocket reader closed".to_string()));
        }
        self.next_direct_event().await
    }

    async fn next_direct_event(&mut self) -> Result<WsEvent<P::Message>, KalshiError> {
        let bytes = {
            let client = self
                .client
                .as_mut()
                .ok_or_else(|| KalshiError::Ws("websocket client not connected".to_string()))?;
            client.next_json_bytes().await
        };
        match bytes {
            Ok(bytes) => match P::parse_message(&bytes) {
                Ok(msg) => {
                    if let Some(action) = P::control_action(&msg) {
                        let follow_up = self.tracker.lock().await.handle_control_action(action);
                        if let Some(frame) = follow_up_frame::<P>(follow_up)?
                            && let Some(client) = self.client.as_mut()
                        {
                            // The acknowledgement is still delivered. A failed
                            // send leaves the follow-up recorded, the next read
                            // reports the broken transport, and the reconnect
                            // replay restores the selection.
                            let _ = client.send_raw(frame).await;
                        }
                    }
                    Ok(WsEvent::Message(msg))
                }
                Err(err) => self.reconnect_loop(err).await,
            },
            Err(err) => self.reconnect_loop(err).await,
        }
    }

    #[cfg(feature = "timed-reader")]
    pub async fn next_event_timed(&mut self) -> Result<WsTimedEvent<P::Message>, KalshiError> {
        if let Some(reader) = &self.reader {
            return reader
                .next_timed()
                .await
                .ok_or_else(|| KalshiError::Ws("websocket reader closed".to_string()));
        }
        Ok(WsTimedEvent {
            event: self.next_direct_event().await?,
            available_at: Instant::now(),
        })
    }

    async fn reconnect_loop(
        &mut self,
        mut err: KalshiError,
    ) -> Result<WsEvent<P::Message>, KalshiError> {
        let mut attempt: u32 = 0;
        loop {
            attempt = attempt.saturating_add(1);
            if let Some(max) = self.config.max_retries
                && attempt > max
            {
                return Ok(WsEvent::Disconnected { error: err });
            }
            let delay = self.config.backoff_delay(attempt);
            if !delay.is_zero() {
                sleep(delay).await;
            }
            match self.reconnect().await {
                Ok(()) => return Ok(WsEvent::Reconnected { attempt }),
                Err(e) => err = e,
            }
        }
    }

    async fn reconnect(&mut self) -> Result<(), KalshiError> {
        let new_client = match &self.auth {
            Some(auth) => {
                WsLowLevelClient::<P>::connect_authenticated_within(
                    self.env.clone(),
                    auth.clone(),
                    self.config.connect_timeout,
                )
                .await?
            }
            None => return Err(KalshiError::AuthRequired("WebSocket connection")),
        };
        self.client = Some(new_client);

        if self.config.resubscribe {
            let params = {
                let mut tracker = self.tracker.lock().await;
                tracker.prepare_resubscribe()
            };
            for p in params {
                let client = self
                    .client
                    .as_mut()
                    .ok_or_else(|| KalshiError::Ws("websocket client not connected".to_string()))?;
                let id = {
                    let mut tracker = self.tracker.lock().await;
                    let id = tracker.next_cmd_id();
                    tracker.record_subscribe_cmd(id, p.clone());
                    id
                };
                if let Err(err) = client.subscribe_with_id(id, p).await {
                    let mut tracker = self.tracker.lock().await;
                    tracker.drop_pending_subscribe(id);
                    return Err(err);
                }
            }
        }

        Ok(())
    }

    fn signal_shutdown(&mut self) {
        if let Some(tx) = &self.shutdown {
            let _ = tx.send(true);
        }
    }
}

impl GenericWsClient<EventContractProtocol> {
    // -----------------------------------------------
    // Connection (no-reader mode)
    // -----------------------------------------------

    /// Connect without auth.
    ///
    /// Kalshi now requires authentication at WebSocket handshake time for all
    /// connections, including subscriptions to public channels.
    pub async fn connect(
        _env: KalshiEnvironment,
        _config: WsReconnectConfig,
    ) -> Result<Self, KalshiError> {
        Err(KalshiError::AuthRequired("WebSocket connection"))
    }

    // -----------------------------------------------
    // Commands
    // -----------------------------------------------

    /// Subscribe to one or more channels. Returns the command `id`.
    pub async fn subscribe_v2(
        &mut self,
        params: WsSubscriptionParamsV2,
    ) -> Result<u64, KalshiError> {
        let needs_auth = params.channels.iter().any(|c| c.is_private());
        if needs_auth && self.auth.is_none() {
            return Err(KalshiError::AuthRequired(
                "WebSocket private channel subscription",
            ));
        }
        validate_subscription(&params)?;
        self.subscribe(params).await
    }

    /// Unsubscribe from one or more subscriptions by SID. Returns the command `id`.
    pub async fn unsubscribe_v2(
        &mut self,
        params: WsUnsubscribeParamsV2,
    ) -> Result<u64, KalshiError> {
        self.unsubscribe(params).await
    }

    pub async fn update_subscription_v2(
        &mut self,
        params: WsUpdateSubscriptionParamsV2,
    ) -> Result<u64, KalshiError> {
        validate_update(&params)?;
        let id = self.tracker.lock().await.next_cmd_id();

        let cmd = WsUpdateSubscriptionCmd {
            id,
            cmd: "update_subscription",
            params: params.clone(),
        };

        let text = serde_json::to_string(&cmd)?;
        {
            let mut tracker = self.tracker.lock().await;
            tracker.record_update_cmd(id, params);
        }

        if let Err(err) = self.send_command(Message::Text(text)).await {
            let mut tracker = self.tracker.lock().await;
            tracker.drop_pending_update(id);
            return Err(err);
        }

        Ok(id)
    }

    // -----------------------------------------------
    // Reader + event loop
    // -----------------------------------------------

    /// Start the background reader task.
    pub async fn start_reader_v2(
        &mut self,
        config: WsReaderConfig,
    ) -> Result<WsEventReceiver<WsMessageV2>, KalshiError> {
        self.start_reader(config).await
    }

    /// Wait for the next event.
    pub async fn next_event_v2(&mut self) -> Result<WsEvent<WsMessageV2>, KalshiError> {
        self.next_event().await
    }
    /// Wait for the next event with its reader-available timestamp.
    #[cfg(feature = "timed-reader")]
    pub async fn next_event_v2_timed(&mut self) -> Result<WsTimedEvent, KalshiError> {
        self.next_event_timed().await
    }
}

impl GenericWsClient<super::protocol::MarginProtocol> {
    /// Update a margin subscription; changes become replay intent after the ACK.
    pub async fn update_subscription(
        &mut self,
        params: crate::margin::ws::subscription::MarginUpdateSubscriptionParams,
    ) -> Result<u64, KalshiError> {
        crate::margin::ws::subscription::validate_update(&params)?;
        let id = self.tracker.lock().await.next_cmd_id();
        let cmd = WsUpdateSubscriptionCmd {
            id,
            cmd: "update_subscription",
            params: params.clone(),
        };
        let text = serde_json::to_string(&cmd)?;
        self.tracker.lock().await.record_update_cmd(id, params);
        if let Err(err) = self.send_command(Message::Text(text)).await {
            self.tracker.lock().await.drop_pending_update(id);
            return Err(err);
        }
        Ok(id)
    }
}

impl<P: WsProtocol> Drop for GenericWsClient<P> {
    fn drop(&mut self) {
        self.signal_shutdown();
        if let Some(task) = &self.reader_task {
            task.abort();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::KalshiEnvironment;
    use crate::auth::tests::load_test_auth;
    use crate::ws::event::WsReaderMode;
    use crate::ws::types::{WsChannelV2, WsUpdateAction};
    use futures::{SinkExt, StreamExt};
    use serde_json::json;
    use tokio::net::TcpListener;
    use tokio::time::{Duration, Instant};
    use tokio_tungstenite::accept_async;
    use tokio_tungstenite::tungstenite::Message;
    use url::Url;

    fn test_env(addr: std::net::SocketAddr) -> KalshiEnvironment {
        KalshiEnvironment {
            rest_origin: Url::parse("http://127.0.0.1/").expect("url"),
            ws_url: format!("ws://{}", addr),
            margin_ws_url: format!("ws://{}", addr),
        }
    }
    fn ticker_frame(market_ticker: &str, market_id: &str, sequence: u64) -> String {
        json!({
            "type": "ticker",
            "sid": 1,
            "seq": sequence,
            "msg": {
                "market_ticker": market_ticker,
                "market_id": market_id,
                "price_dollars": "0.01",
                "yes_bid_dollars": "0.01",
                "yes_ask_dollars": "0.02",
                "yes_bid_size_fp": "1.00",
                "yes_ask_size_fp": "2.00",
                "last_trade_size_fp": "1.00",
                "volume_fp": "0.00",
                "open_interest_fp": "0.00",
                "dollar_volume": 0,
                "dollar_open_interest": 0,
                "ts": 0,
                "ts_ms": 0,
                "time": "1970-01-01T00:00:00Z"
            }
        })
        .to_string()
    }

    #[cfg(feature = "timed-reader")]
    async fn client_with_ticker_frames() -> (KalshiWsClient, JoinHandle<()>) {
        let listener = TcpListener::bind("127.0.0.1:0").await.expect("bind");
        let addr = listener.local_addr().expect("addr");
        let server = tokio::spawn(async move {
            let (stream, _) = listener.accept().await.expect("accept");
            let mut ws = accept_async(stream).await.expect("accept ws");
            for (ticker, market_id, sequence) in [("A", "1", 1), ("B", "2", 2)] {
                ws.send(Message::Text(ticker_frame(ticker, market_id, sequence)))
                    .await
                    .expect("send ticker");
            }
        });
        let client = KalshiWsClient::connect_authenticated(
            test_env(addr),
            load_test_auth(),
            WsReconnectConfig::default(),
        )
        .await
        .expect("connect");
        (client, server)
    }

    #[cfg(feature = "timed-reader")]
    fn event_sequence(event: WsEvent) -> u64 {
        match event {
            WsEvent::Message(message) => message.sequence().expect("sequence"),
            other => panic!("unexpected event: {other:?}"),
        }
    }

    #[tokio::test]
    async fn inline_next_event_promotes_subscribed_tracker() {
        let listener = TcpListener::bind("127.0.0.1:0").await.expect("bind");
        let addr = listener.local_addr().expect("addr");

        let server = tokio::spawn(async move {
            let (stream, _) = listener.accept().await.expect("accept");
            let mut ws = accept_async(stream).await.expect("accept ws");
            let request = ws
                .next()
                .await
                .expect("subscribe frame")
                .expect("valid subscribe frame");
            let Message::Text(request) = request else {
                panic!("expected text subscribe frame");
            };
            let id =
                serde_json::from_str::<serde_json::Value>(&request).expect("subscribe JSON")["id"]
                    .as_u64()
                    .expect("subscribe command id");
            ws.send(Message::Text(
                json!({"type": "subscribed", "id": id, "sid": 42}).to_string(),
            ))
            .await
            .expect("send subscribed");
        });

        let mut client = KalshiWsClient::connect_authenticated(
            test_env(addr),
            load_test_auth(),
            WsReconnectConfig::default(),
        )
        .await
        .expect("connect");
        client
            .subscribe_v2(WsSubscriptionParamsV2 {
                channels: vec![WsChannelV2::Ticker],
                market_tickers: Some(vec!["A".to_string()]),
                ..Default::default()
            })
            .await
            .expect("subscribe");

        assert!(matches!(
            client.next_event_v2().await.expect("next event"),
            WsEvent::Message(WsMessageV2::Subscribed {
                id: Some(1),
                sid: Some(42),
                ..
            })
        ));
        client
            .update_subscription_v2(WsUpdateSubscriptionParamsV2 {
                action: WsUpdateAction::AddMarkets,
                sid: Some(42),
                sids: None,
                market_ticker: Some("B".to_string()),
                market_tickers: None,
                market_id: None,
                market_ids: None,
                send_initial_snapshot: None,
                index_ids: None,
                underlying_tickers: None,
                match_ids: None,
            })
            .await
            .expect("update");
        let replay = client.tracker.lock().await.prepare_resubscribe();
        assert_eq!(
            replay[0].market_tickers,
            Some(vec!["A".to_string(), "B".to_string()])
        );

        server.await.expect("server");
    }

    #[tokio::test]
    async fn inline_reconnect_matches_resubscribe_acknowledgement_id() {
        let listener = TcpListener::bind("127.0.0.1:0").await.expect("bind");
        let addr = listener.local_addr().expect("addr");

        let server = tokio::spawn(async move {
            let (stream, _) = listener.accept().await.expect("accept initial");
            let mut ws = accept_async(stream).await.expect("accept initial ws");
            let request = ws
                .next()
                .await
                .expect("initial subscribe frame")
                .expect("valid initial subscribe frame");
            let Message::Text(request) = request else {
                panic!("expected initial text subscribe frame");
            };
            let initial_id = serde_json::from_str::<serde_json::Value>(&request)
                .expect("initial subscribe JSON")["id"]
                .as_u64()
                .expect("initial command id");
            ws.send(Message::Text(
                json!({"type": "subscribed", "id": initial_id, "sid": 41}).to_string(),
            ))
            .await
            .expect("send initial subscribed");
            ws.close(None).await.expect("close initial");

            let (stream, _) = listener.accept().await.expect("accept reconnect");
            let mut ws = accept_async(stream).await.expect("accept reconnect ws");
            let request = ws
                .next()
                .await
                .expect("resubscribe frame")
                .expect("valid resubscribe frame");
            let Message::Text(request) = request else {
                panic!("expected resubscribe text frame");
            };
            let resubscribe_id = serde_json::from_str::<serde_json::Value>(&request)
                .expect("resubscribe JSON")["id"]
                .as_u64()
                .expect("resubscribe command id");
            ws.send(Message::Text(
                json!({"type": "subscribed", "id": resubscribe_id, "sid": 42}).to_string(),
            ))
            .await
            .expect("send resubscribed");
        });

        let reconnect = WsReconnectConfig {
            max_retries: Some(1),
            base_delay: Duration::ZERO,
            max_delay: Duration::ZERO,
            jitter: 0.0,
            resubscribe: true,
            ..Default::default()
        };
        let mut client =
            KalshiWsClient::connect_authenticated(test_env(addr), load_test_auth(), reconnect)
                .await
                .expect("connect");
        client
            .subscribe_v2(WsSubscriptionParamsV2 {
                channels: vec![WsChannelV2::Ticker],
                market_tickers: Some(vec!["A".to_string()]),
                ..Default::default()
            })
            .await
            .expect("subscribe");

        assert!(matches!(
            client
                .next_event_v2()
                .await
                .expect("initial acknowledgement"),
            WsEvent::Message(WsMessageV2::Subscribed {
                id: Some(1),
                sid: Some(41),
                ..
            })
        ));
        assert!(matches!(
            client.next_event_v2().await.expect("reconnect"),
            WsEvent::Reconnected { attempt: 1 }
        ));
        assert!(matches!(
            client
                .next_event_v2()
                .await
                .expect("resubscribe acknowledgement"),
            WsEvent::Message(WsMessageV2::Subscribed {
                id: Some(2),
                sid: Some(42),
                ..
            })
        ));
        client
            .update_subscription_v2(WsUpdateSubscriptionParamsV2 {
                action: WsUpdateAction::AddMarkets,
                sid: Some(42),
                sids: None,
                market_ticker: Some("B".to_string()),
                market_tickers: None,
                market_id: None,
                market_ids: None,
                send_initial_snapshot: None,
                index_ids: None,
                underlying_tickers: None,
                match_ids: None,
            })
            .await
            .expect("update after reconnect");
        let replay = client.tracker.lock().await.prepare_resubscribe();
        assert_eq!(
            replay[0].market_tickers,
            Some(vec!["A".to_string(), "B".to_string()])
        );

        server.await.expect("server");
    }

    async fn multi_channel_reconnect_preserves_ids(background: bool) {
        let listener = TcpListener::bind("127.0.0.1:0").await.expect("bind");
        let addr = listener.local_addr().expect("addr");
        let (close_initial, initial_closed) = tokio::sync::oneshot::channel::<()>();
        let (close_replay, replay_closed) = tokio::sync::oneshot::channel::<()>();
        let server = tokio::spawn(async move {
            async fn command(
                ws: &mut tokio_tungstenite::WebSocketStream<tokio::net::TcpStream>,
            ) -> serde_json::Value {
                let frame = ws
                    .next()
                    .await
                    .expect("command frame")
                    .expect("valid frame");
                let Message::Text(text) = frame else {
                    panic!("expected text command")
                };
                serde_json::from_str(&text).expect("command JSON")
            }
            async fn ack(
                ws: &mut tokio_tungstenite::WebSocketStream<tokio::net::TcpStream>,
                id: u64,
                sid: u64,
                channel: &str,
            ) {
                ws.send(Message::Text(
                    json!({
                        "type": "subscribed", "id": id,
                        "msg": {"sid": sid, "channel": channel}
                    })
                    .to_string(),
                ))
                .await
                .expect("send ACK");
            }
            let (stream, _) = listener.accept().await.expect("initial connection");
            let mut ws = accept_async(stream).await.expect("initial handshake");
            let initial = command(&mut ws).await;
            let initial_id = initial["id"].as_u64().expect("initial id");
            assert_eq!(initial["params"]["channels"], json!(["ticker", "trade"]));
            ack(&mut ws, initial_id, 10, "ticker").await;
            ack(&mut ws, initial_id, 11, "trade").await;
            initial_closed.await.expect("initial ACKs consumed");
            ws.close(None).await.expect("close initial");

            let (stream, _) = listener.accept().await.expect("first reconnect");
            let mut ws = accept_async(stream).await.expect("first handshake");
            let mut commands = Vec::new();
            for _ in 0..6 {
                commands.push(command(&mut ws).await);
            }
            let mut ids = std::collections::HashSet::from([initial_id]);
            for cmd in &commands {
                assert!(
                    ids.insert(cmd["id"].as_u64().expect("command id")),
                    "duplicate command ID"
                );
            }
            assert_eq!(commands[0]["cmd"], "subscribe");
            assert_eq!(commands[1]["cmd"], "subscribe");
            assert_eq!(commands[2]["params"]["channels"], json!(["fill"]));
            assert_eq!(commands[3]["cmd"], "list_subscriptions");
            assert_eq!(commands[4]["cmd"], "update_subscription");
            assert_eq!(commands[5]["cmd"], "unsubscribe");
            for (i, cmd) in commands.iter().take(3).enumerate() {
                let channel = cmd["params"]["channels"][0].as_str().expect("channel");
                ack(&mut ws, cmd["id"].as_u64().unwrap(), 20 + i as u64, channel).await;
            }
            replay_closed.await.expect("replay ACKs consumed");
            ws.close(None).await.expect("close replay");

            let (stream, _) = listener.accept().await.expect("second reconnect");
            let mut ws = accept_async(stream).await.expect("second handshake");
            let mut replay_channels = Vec::new();
            for _ in 0..3 {
                let cmd = command(&mut ws).await;
                assert!(ids.insert(cmd["id"].as_u64().expect("second replay id")));
                replay_channels.push(cmd["params"]["channels"][0].as_str().unwrap().to_owned());
            }
            replay_channels.sort();
            assert_eq!(replay_channels, ["fill", "ticker", "trade"]);
        });

        let config = WsReconnectConfig {
            max_retries: Some(2),
            base_delay: Duration::ZERO,
            max_delay: Duration::ZERO,
            jitter: 0.0,
            ..Default::default()
        };
        let mut client =
            KalshiWsClient::connect_authenticated(test_env(addr), load_test_auth(), config)
                .await
                .expect("connect");
        if background {
            client
                .start_reader(WsReaderConfig::default())
                .await
                .expect("start reader");
        }
        let initial_id = client
            .subscribe_v2(WsSubscriptionParamsV2 {
                channels: vec![WsChannelV2::Ticker, WsChannelV2::Trade],
                ..Default::default()
            })
            .await
            .expect("initial subscribe");
        assert_eq!(initial_id, 1);
        for _ in 0..2 {
            assert!(matches!(
                client.next_event().await.expect("initial ACK"),
                WsEvent::Message(WsMessageV2::Subscribed { .. })
            ));
        }
        close_initial.send(()).expect("allow initial close");
        assert!(matches!(
            client.next_event().await.expect("first reconnect"),
            WsEvent::Reconnected { .. }
        ));
        let fill_id = client
            .subscribe_v2(WsSubscriptionParamsV2 {
                channels: vec![WsChannelV2::Fill],
                ..Default::default()
            })
            .await
            .expect("fill subscribe");
        let list_id = client.list_subscriptions().await.expect("list");
        let update_id = client
            .update_subscription_v2(WsUpdateSubscriptionParamsV2 {
                action: WsUpdateAction::AddMarkets,
                sid: Some(999),
                sids: None,
                market_ticker: Some("Z".into()),
                market_tickers: None,
                market_id: None,
                market_ids: None,
                send_initial_snapshot: None,
                index_ids: None,
                underlying_tickers: None,
                match_ids: None,
            })
            .await
            .expect("update");
        let unsubscribe_id = client
            .unsubscribe(WsUnsubscribeParamsV2 { sids: vec![999] })
            .await
            .expect("unsubscribe");
        assert_eq!([fill_id, list_id, update_id, unsubscribe_id], [4, 5, 6, 7]);
        for _ in 0..3 {
            assert!(matches!(
                client.next_event().await.expect("replay ACK"),
                WsEvent::Message(WsMessageV2::Subscribed { .. })
            ));
        }
        close_replay.send(()).expect("allow replay close");
        assert!(matches!(
            client.next_event().await.expect("second reconnect"),
            WsEvent::Reconnected { .. }
        ));
        server.await.expect("server");
    }

    /// `subscribe` has no match filter, so the client applies the selection
    /// with `subscribe_matches` once the SID is known, and again after replay.
    async fn ebattle_selection_follows_ack_and_replay(background: bool) {
        let listener = TcpListener::bind("127.0.0.1:0").await.expect("bind");
        let addr = listener.local_addr().expect("addr");
        let (close_initial, initial_closed) = tokio::sync::oneshot::channel::<()>();
        let server = tokio::spawn(async move {
            type Socket = tokio_tungstenite::WebSocketStream<tokio::net::TcpStream>;
            async fn command(ws: &mut Socket) -> serde_json::Value {
                let frame = ws
                    .next()
                    .await
                    .expect("command frame")
                    .expect("valid frame");
                let Message::Text(text) = frame else {
                    panic!("expected text command")
                };
                serde_json::from_str(&text).expect("command JSON")
            }
            async fn send(ws: &mut Socket, value: serde_json::Value) {
                ws.send(Message::Text(value.to_string()))
                    .await
                    .expect("send frame");
            }
            /// Serve one subscribe and its follow-up; returns the command ids.
            async fn serve(ws: &mut Socket, sid: u64, match_ids: serde_json::Value) -> [u64; 2] {
                let subscribe = command(ws).await;
                assert_eq!(subscribe["cmd"], "subscribe");
                assert_eq!(
                    subscribe["params"],
                    json!({"channels": ["ebattle_scores"]}),
                    "match_ids must not ride the subscribe command"
                );
                let subscribe_id = subscribe["id"].as_u64().expect("subscribe id");
                send(
                    ws,
                    json!({
                        "type": "subscribed", "id": subscribe_id,
                        "msg": {"sid": sid, "channel": "ebattle_scores"}
                    }),
                )
                .await;
                let follow_up = command(ws).await;
                assert_eq!(follow_up["cmd"], "update_subscription");
                assert_eq!(
                    follow_up["params"],
                    json!({"sid": sid, "action": "subscribe_matches", "match_ids": match_ids})
                );
                let follow_up_id = follow_up["id"].as_u64().expect("follow-up id");
                send(
                    ws,
                    json!({
                        "type": "ok", "id": follow_up_id, "sid": sid, "seq": 1,
                        "msg": {"match_ids": match_ids}
                    }),
                )
                .await;
                [subscribe_id, follow_up_id]
            }

            let (stream, _) = listener.accept().await.expect("initial connection");
            let mut ws = accept_async(stream).await.expect("initial handshake");
            let mut ids = serve(&mut ws, 30, json!(["m-1"])).await.to_vec();
            // Left unacknowledged: replay must still carry the latest intent.
            let update = command(&mut ws).await;
            assert_eq!(update["params"]["match_ids"], json!(["m-2"]));
            ids.push(update["id"].as_u64().expect("update id"));
            initial_closed.await.expect("client ready for close");
            ws.close(None).await.expect("close initial");

            let (stream, _) = listener.accept().await.expect("reconnect");
            let mut ws = accept_async(stream).await.expect("reconnect handshake");
            ids.extend(serve(&mut ws, 31, json!(["m-1", "m-2"])).await);
            let unique: std::collections::HashSet<_> = ids.iter().copied().collect();
            assert_eq!(unique.len(), ids.len(), "duplicate command ID in {ids:?}");
            // Keep the socket open until the client has read the last frame.
            let _ = ws.next().await;
        });

        let config = WsReconnectConfig {
            max_retries: Some(2),
            base_delay: Duration::ZERO,
            max_delay: Duration::ZERO,
            jitter: 0.0,
            ..Default::default()
        };
        let mut client =
            KalshiWsClient::connect_authenticated(test_env(addr), load_test_auth(), config)
                .await
                .expect("connect");
        if background {
            client
                .start_reader(WsReaderConfig::default())
                .await
                .expect("start reader");
        }
        client
            .subscribe_v2(WsSubscriptionParamsV2 {
                channels: vec![WsChannelV2::EbattleScores],
                match_ids: Some(vec!["m-1".into()]),
                ..Default::default()
            })
            .await
            .expect("subscribe");
        async fn expect_ack_then_filter(client: &mut KalshiWsClient, sid: u64, expected: &[&str]) {
            assert!(matches!(
                client.next_event().await.expect("subscribe ACK"),
                WsEvent::Message(WsMessageV2::Subscribed {
                    sid: Some(acked),
                    channel: Some(WsChannelV2::EbattleScores),
                    ..
                }) if acked == sid
            ));
            match client.next_event().await.expect("follow-up ACK") {
                WsEvent::Message(WsMessageV2::Ok { msg: Some(msg), .. }) => {
                    assert_eq!(msg.match_ids.as_deref().unwrap(), expected);
                }
                other => panic!("expected match filter acknowledgement, got {other:?}"),
            }
        }
        expect_ack_then_filter(&mut client, 30, &["m-1"]).await;
        client
            .update_subscription_v2(WsUpdateSubscriptionParamsV2 {
                action: WsUpdateAction::SubscribeMatches,
                sid: Some(30),
                sids: None,
                market_ticker: None,
                market_tickers: None,
                market_id: None,
                market_ids: None,
                send_initial_snapshot: None,
                index_ids: None,
                underlying_tickers: None,
                match_ids: Some(vec!["m-2".into()]),
            })
            .await
            .expect("add match");
        close_initial.send(()).expect("allow initial close");
        assert!(matches!(
            client.next_event().await.expect("reconnect"),
            WsEvent::Reconnected { .. }
        ));
        expect_ack_then_filter(&mut client, 31, &["m-1", "m-2"]).await;
        let replay = client.tracker.lock().await.prepare_resubscribe();
        assert_eq!(replay.len(), 1);
        assert_eq!(replay[0].channels, [WsChannelV2::EbattleScores]);
        assert_eq!(
            replay[0].match_ids,
            Some(vec!["m-1".to_string(), "m-2".to_string()])
        );
        client.close().await.expect("close");
        server.await.expect("server");
    }

    #[tokio::test]
    async fn direct_ebattle_selection_follows_ack_and_replay() {
        tokio::time::timeout(
            Duration::from_secs(10),
            ebattle_selection_follows_ack_and_replay(false),
        )
        .await
        .expect("test timed out");
    }

    #[tokio::test]
    async fn background_ebattle_selection_follows_ack_and_replay() {
        tokio::time::timeout(
            Duration::from_secs(10),
            ebattle_selection_follows_ack_and_replay(true),
        )
        .await
        .expect("test timed out");
    }

    #[tokio::test]
    async fn low_level_client_rejects_a_match_seed_it_cannot_apply() {
        let listener = TcpListener::bind("127.0.0.1:0").await.expect("bind");
        let addr = listener.local_addr().expect("addr");
        let server = tokio::spawn(async move {
            let (stream, _) = listener.accept().await.expect("accept");
            let mut ws = accept_async(stream).await.expect("handshake");
            assert!(
                ws.next()
                    .await
                    .is_none_or(|frame| !matches!(frame, Ok(Message::Text(_))))
            );
        });
        let mut client = WsLowLevelClient::<EventContractProtocol>::connect_authenticated(
            test_env(addr),
            load_test_auth(),
        )
        .await
        .expect("connect");
        let error = client
            .subscribe_v2(WsSubscriptionParamsV2 {
                channels: vec![WsChannelV2::EbattleScores],
                match_ids: Some(vec!["all".into()]),
                ..Default::default()
            })
            .await
            .expect_err("match seed rejected");
        assert!(matches!(error, KalshiError::InvalidParams(_)));
        client.close().await.expect("close");
        server.await.expect("server");
    }

    #[tokio::test]
    async fn direct_multi_channel_reconnect_preserves_ids() {
        tokio::time::timeout(
            Duration::from_secs(10),
            multi_channel_reconnect_preserves_ids(false),
        )
        .await
        .expect("test timed out");
    }

    #[tokio::test]
    async fn background_multi_channel_reconnect_preserves_ids() {
        tokio::time::timeout(
            Duration::from_secs(10),
            multi_channel_reconnect_preserves_ids(true),
        )
        .await
        .expect("test timed out");
    }

    #[tokio::test]
    async fn close_stops_reader_without_waiting_for_reconnect_backoff() {
        let listener = TcpListener::bind("127.0.0.1:0").await.expect("bind");
        let addr = listener.local_addr().expect("addr");

        let server = tokio::spawn(async move {
            let (stream, _) = listener.accept().await.expect("accept");
            let mut ws = accept_async(stream).await.expect("accept ws");
            let _ = ws.close(None).await;
        });

        let auth = load_test_auth();
        let env = KalshiEnvironment {
            rest_origin: Url::parse("http://127.0.0.1/").expect("url"),
            ws_url: format!("ws://{}", addr),
            margin_ws_url: format!("ws://{}", addr),
        };
        let config = WsReconnectConfig {
            max_retries: None,
            base_delay: Duration::from_secs(5),
            max_delay: Duration::from_secs(5),
            jitter: 0.0,
            resubscribe: false,
            ..Default::default()
        };
        let mut client = KalshiWsClient::connect_authenticated(env, auth, config)
            .await
            .expect("connect");

        client
            .start_reader_v2(WsReaderConfig {
                buffer_size: 4,
                mode: WsReaderMode::Owned,
            })
            .await
            .expect("start reader");

        tokio::time::sleep(Duration::from_millis(100)).await;
        client.shutdown_timeout(Duration::from_secs(1));
        let start = Instant::now();
        client.close().await.expect("close");

        assert!(start.elapsed() < Duration::from_secs(1));
        assert!(client.reader_task.is_none());

        server.await.expect("server");
    }
    #[cfg(feature = "timed-reader")]
    #[tokio::test]
    async fn timed_event_reads_directly_without_a_background_reader() {
        let (mut client, server) = client_with_ticker_frames().await;
        let timed = client.next_event_v2_timed().await.expect("timed event");
        assert_eq!(event_sequence(timed.event), 1);
        assert!(timed.available_at <= Instant::now());
        server.await.expect("server");
    }

    #[cfg(feature = "timed-reader")]
    #[tokio::test]
    async fn timed_background_reader_preserves_the_untimed_client_api() {
        let (mut client, server) = client_with_ticker_frames().await;
        client
            .start_reader_v2(WsReaderConfig {
                buffer_size: 2,
                mode: WsReaderMode::Owned,
            })
            .await
            .expect("start reader");
        let timed = client.next_event_v2_timed().await.expect("timed event");
        let untimed = client.next_event_v2().await.expect("untimed event");
        assert_eq!(event_sequence(timed.event), 1);
        assert!(timed.available_at <= Instant::now());
        assert_eq!(event_sequence(untimed), 2);
        server.await.expect("server");
    }

    #[tokio::test]
    async fn direct_parse_error_reconnects_before_next_valid_event() {
        let listener = TcpListener::bind("127.0.0.1:0").await.expect("bind");
        let addr = listener.local_addr().expect("addr");
        let server = tokio::spawn(async move {
            let (stream, _) = listener.accept().await.expect("first accept");
            let mut first = accept_async(stream).await.expect("first ws");
            first
                .send(Message::Text(
                    r#"{"type":"ticker","sid":1,"seq":1,"msg":{"market_ticker":"X"}}"#.to_owned(),
                ))
                .await
                .expect("send malformed known message");
            first.close(None).await.expect("close first socket");

            let (stream, _) = listener.accept().await.expect("reconnect accept");
            let mut second = accept_async(stream).await.expect("reconnect ws");
            second
                .send(Message::Text(ticker_frame("A", "1", 2)))
                .await
                .expect("send valid message");
        });
        let mut client = KalshiWsClient::connect_authenticated(
            test_env(addr),
            load_test_auth(),
            WsReconnectConfig {
                max_retries: Some(2),
                base_delay: Duration::from_millis(1),
                max_delay: Duration::from_millis(1),
                jitter: 0.0,
                resubscribe: false,
                ..Default::default()
            },
        )
        .await
        .expect("connect");
        assert!(matches!(
            client.next_event_v2().await.expect("reconnect event"),
            WsEvent::Reconnected { .. }
        ));
        match client.next_event_v2().await.expect("valid event") {
            WsEvent::Message(message) => assert_eq!(message.sequence(), Some(2)),
            other => panic!("expected valid message, got {other:?}"),
        }
        server.await.expect("server");
    }
    #[tokio::test]
    async fn start_reader_rejects_zero_ping_interval() {
        let listener = TcpListener::bind("127.0.0.1:0").await.expect("bind");
        let addr = listener.local_addr().expect("addr");
        let (release_server, server_released) = tokio::sync::oneshot::channel();
        let server = tokio::spawn(async move {
            let (stream, _) = listener.accept().await.expect("accept");
            let _ws = accept_async(stream).await.expect("accept ws");
            let _ = server_released.await;
        });
        let mut client = KalshiWsClient::connect_authenticated(
            test_env(addr),
            load_test_auth(),
            WsReconnectConfig {
                ping_interval: Some(Duration::ZERO),
                ..Default::default()
            },
        )
        .await
        .expect("connect");
        let error = client
            .start_reader_v2(WsReaderConfig::default())
            .await
            .expect_err("zero ping interval must be rejected");
        assert!(matches!(
            error,
            KalshiError::InvalidParams(message)
                if message == "ping_interval must be greater than zero"
        ));
        client.config.ping_interval = Some(Duration::from_secs(1));
        client.config.pong_timeout = Duration::ZERO;
        let error = client
            .start_reader_v2(WsReaderConfig::default())
            .await
            .expect_err("zero pong timeout must be rejected");
        assert!(matches!(
            error,
            KalshiError::InvalidParams(message)
                if message == "pong_timeout must be greater than zero when ping_interval is set"
        ));
        release_server.send(()).expect("release server");
        server.await.expect("server");
    }
}
