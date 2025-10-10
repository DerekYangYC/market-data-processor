use crate::config::Settings;
use crate::models::*;
use crate::utils::{generate_expires, generate_signature};
use anyhow::{Result};
use futures_util::{SinkExt, StreamExt};
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::RwLock;
use tokio::time;
use tokio_tungstenite::{connect_async, tungstenite::Message};
use tracing::{error, info, warn};
use url::Url;

pub struct BybitOrderBookClient {
    orderbook: Arc<RwLock<OrderBook>>,
    settings: Settings,
    symbol: String,
    depth: u32,
    market_type: String,
}

impl BybitOrderBookClient {
    pub fn new(settings: Settings, symbol: String, depth: u32, market_type: String) -> Self {
        Self {
            orderbook: Arc::new(RwLock::new(OrderBook::new(symbol.clone()))),
            settings,
            symbol,
            depth,
            market_type,
        }
    }

    /// Get a reference to the orderbook for external use
    pub fn get_orderbook(&self) -> Arc<RwLock<OrderBook>> {
        Arc::clone(&self.orderbook)
    }

    pub async fn connect_and_subscribe(&self) -> Result<()> {
        let ws_url = self.settings.get_websocket_url(&self.market_type)?;
        let url = Url::parse(&ws_url)?;
        info!("Connecting to {}", url);

        let (ws_stream, _) = connect_async(&ws_url).await?;
        let (mut write, mut read) = ws_stream.split();

        // Authenticate if using private endpoints
        if self.market_type == "private" {
            self.authenticate(&mut write).await?;
        }

        // Subscribe to orderbook
        let subscribe_msg = SubscribeMessage {
            op: "subscribe".to_string(),
            args: vec![format!("orderbook.{}.{}", self.depth, self.symbol)],
            req_id: Some("sub_orderbook".to_string()),
        };

        let subscribe_json = serde_json::to_string(&subscribe_msg)?;
        write.send(Message::Text(subscribe_json.into())).await?;
        info!("Sent subscription for orderbook.{}.{}", self.depth, self.symbol);

        // Handle incoming messages
        let orderbook = Arc::clone(&self.orderbook);
        while let Some(msg) = read.next().await {
            match msg {
                Ok(Message::Text(text)) => {
                    if let Err(e) = self.handle_message(&text, &orderbook).await {
                        error!("Error handling message: {}", e);
                    }
                }
                Ok(Message::Close(_)) => {
                    info!("WebSocket connection closed");
                    break;
                }
                Err(e) => {
                    error!("WebSocket error: {}", e);
                    break;
                }
                _ => {}
            }
        }

        Ok(())
    }

    async fn authenticate(&self, write: &mut futures_util::stream::SplitSink<tokio_tungstenite::WebSocketStream<tokio_tungstenite::MaybeTlsStream<tokio::net::TcpStream>>, Message>) -> Result<()> {
        let expires = generate_expires();
        let signature = generate_signature(&self.settings.api.api_secret, expires)?;

        let auth_msg = AuthMessage {
            op: "auth".to_string(),
            args: vec![
                self.settings.api.api_key.clone(),
                expires.to_string(),
                signature,
            ],
            req_id: Some("auth".to_string()),
        };

        let auth_json = serde_json::to_string(&auth_msg)?;
        write.send(Message::Text(auth_json.into())).await?;
        info!("Sent authentication message");

        Ok(())
    }

    async fn handle_message(
        &self,
        text: &str,
        orderbook: &Arc<RwLock<OrderBook>>,
    ) -> Result<()> {
        // Try to parse as authentication response
        if let Ok(auth_resp) = serde_json::from_str::<AuthResponse>(text) {
            if auth_resp.success {
                info!("Successfully authenticated");
            } else {
                warn!("Authentication failed: {}", auth_resp.ret_msg);
            }
            return Ok(());
        }

        // Try to parse as subscription response
        if let Ok(sub_resp) = serde_json::from_str::<SubscriptionResponse>(text) {
            if sub_resp.success {
                info!("Successfully subscribed to {}", sub_resp.op);
            } else {
                warn!("Subscription failed: {}", sub_resp.ret_msg);
            }
            return Ok(());
        }

        // Try to parse as pong response
        if let Ok(pong_resp) = serde_json::from_str::<PongResponse>(text) {
            if pong_resp.op == "pong" {
                // Successfully received pong
                return Ok(());
            }
        }

        // Try to parse as orderbook message
        if let Ok(orderbook_msg) = serde_json::from_str::<OrderBookMessage>(text) {
            let mut book = orderbook.write().await;

            match orderbook_msg.msg_type.as_str() {
                "snapshot" => {
                    info!("Received orderbook snapshot for {}", orderbook_msg.data.s);
                    book.apply_snapshot(&orderbook_msg.data);
                    book.last_update_ts = orderbook_msg.ts;
                }
                "delta" => {
                    book.apply_delta(&orderbook_msg.data);
                    book.last_update_ts = orderbook_msg.ts;

                    // Log best bid/ask after delta update
                    if let (Some((bid_price, bid_size)), Some((ask_price, ask_size))) =
                        (book.get_best_bid(), book.get_best_ask()) {
                        info!(
                            "Updated {}: Best Bid: {}@{}, Best Ask: {}@{}, Spread: {:?}",
                            book.symbol,
                            bid_price,
                            bid_size,
                            ask_price,
                            ask_size,
                            book.get_spread()
                        );
                    }
                }
                _ => {
                    warn!("Unknown message type: {}", orderbook_msg.msg_type);
                }
            }
            return Ok(());
        }

        warn!("Could not parse message: {}", text);
        Ok(())
    }

    pub async fn start_stats_logger(&self) {
        let orderbook = Arc::clone(&self.orderbook);
        let stats_interval = Duration::from_secs(self.settings.trading.stats_interval_seconds);

        tokio::spawn(async move {
            let mut interval = time::interval(stats_interval);
            loop {
                interval.tick().await;
                let book = orderbook.read().await;

                if let (Some((bid_price, bid_size)), Some((ask_price, ask_size))) =
                    (book.get_best_bid(), book.get_best_ask()) {
                    info!(
                        "OrderBook Stats - Symbol: {}, Bids: {}, Asks: {}, Best: {}@{} / {}@{}, Spread: {:?}",
                        book.symbol,
                        book.bids.len(),
                        book.asks.len(),
                        bid_price,
                        bid_size,
                        ask_price,
                        ask_size,
                        book.get_spread()
                    );
                }
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_get_orderbook() {
        let settings = Settings::default();
        let client = BybitOrderBookClient::new(
            settings,
            "BTCUSDT".to_string(),
            50,
            "spot".to_string(),
        );

        let orderbook = client.get_orderbook();
        let book = orderbook.read().await;
        assert_eq!(book.symbol, "BTCUSDT");
    }
}