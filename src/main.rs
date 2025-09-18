use anyhow::{Context, Result};
use std::env;
use tracing::{error, info};
use market_data_processor::{BybitOrderBookClient, Settings};

#[tokio::main]
async fn main() -> Result<()> {
    // Initialize tracing
    tracing_subscriber::fmt()
        .with_max_level(tracing::Level::INFO)
        .init();

    // Load configuration
    let config_path = env::args()
        .nth(1)
        .unwrap_or_else(|| "config.json".to_string());

    let settings = Settings::from_file(&config_path)
        .context("Failed to load configuration")?;

    // Validate configuration
    settings.validate()
        .context("Configuration validation failed")?;

    info!("Loaded configuration from {}", config_path);
    info!("Using testnet: {}", settings.api.testnet);

    // Create orderbook client
    let client = BybitOrderBookClient::new(
        settings.clone(),
        settings.trading.default_symbol.clone(),
        settings.trading.default_depth,
        "spot".to_string(),
    );

    // Start stats logger
    client.start_stats_logger().await;

    // Connect and start receiving data
    if let Err(e) = client.connect_and_subscribe().await {
        error!("Connection error: {}", e);
    }

    Ok(())
}