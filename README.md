# Market Data Processor

A high-performance Rust application for processing market data from Bybit exchange. This project provides both real-time orderbook data streaming via WebSocket and trading capabilities through REST API.

## Features

### 1. Real-time Orderbook Client (`BybitOrderBookClient`)
- WebSocket-based real-time orderbook updates
- Support for multiple market types (Spot, Linear, Inverse, Option)
- Automatic snapshot and delta updates handling
- Best bid/ask tracking with spread calculation
- Depth-based orderbook queries
- Thread-safe orderbook access via `Arc<RwLock<OrderBook>>`

### 2. Trading Client (`BybitTradingClient`)
- REST API-based trading operations
- Create orders (Market and Limit) for Spot and Perpetual markets
- Cancel orders by order ID or custom link ID
- Query order status and details
- Get position information for Perpetual contracts
- HMAC-SHA256 authentication
- Support for both mainnet and testnet

## Quick Start

### Installation

Add to your `Cargo.toml`:
```toml
[dependencies]
market-data-processor = "0.1.0"
```

Or clone and build:
```bash
git clone https://github.com/DerekYangYC/market-data-processor.git
cd market-data-processor
cargo build --release
```

### Configuration

Create a `config.json` file with your Bybit API credentials:

```json
{
  "api": {
    "api_key": "your-api-key",
    "api_secret": "your-api-secret",
    "testnet": true
  },
  "websocket": {
    "mainnet": {
      "linear": "wss://stream.bybit.com/v5/public/linear",
      "spot": "wss://stream.bybit.com/v5/public/spot",
      "inverse": "wss://stream.bybit.com/v5/public/inverse",
      "option": "wss://stream.bybit.com/v5/public/option",
      "private": "wss://stream.bybit.com/v5/private"
    },
    "testnet": {
      "linear": "wss://stream-testnet.bybit.com/v5/public/linear",
      "spot": "wss://stream-testnet.bybit.com/v5/public/spot",
      "inverse": "wss://stream-testnet.bybit.com/v5/public/inverse",
      "option": "wss://stream-testnet.bybit.com/v5/public/option",
      "private": "wss://stream-testnet.bybit.com/v5/private"
    }
  },
  "rest": {
    "mainnet": {
      "base_url": "https://api.bybit.com"
    },
    "testnet": {
      "base_url": "https://api-testnet.bybit.com"
    }
  },
  "trading": {
    "default_symbol": "BTCUSDT",
    "default_depth": 50,
    "ping_interval_seconds": 20,
    "stats_interval_seconds": 5
  }
}
```

### Basic Usage

#### Streaming Orderbook Data

```rust
use market_data_processor::{Settings, BybitOrderBookClient};
use anyhow::Result;

#[tokio::main]
async fn main() -> Result<()> {
    let settings = Settings::from_file("config.json")?;
    
    let client = BybitOrderBookClient::new(
        settings,
        "BTCUSDT".to_string(),
        50,
        "spot".to_string(),
    );
    
    // Start stats logger
    client.start_stats_logger().await;
    
    // Connect and subscribe
    client.connect_and_subscribe().await?;
    
    Ok(())
}
```

#### Accessing Orderbook Data

```rust
use market_data_processor::BybitOrderBookClient;

let orderbook_client = BybitOrderBookClient::new(/*...*/);
let orderbook = orderbook_client.get_orderbook();

// Read orderbook data
let book = orderbook.read().await;
if let Some((price, size)) = book.get_best_bid() {
    println!("Best Bid: {} @ {}", price, size);
}
if let Some((price, size)) = book.get_best_ask() {
    println!("Best Ask: {} @ {}", price, size);
}
println!("Spread: {:?}", book.get_spread());
```

#### Trading Operations

```rust
use market_data_processor::{Settings, BybitTradingClient};
use market_data_processor::models::{Category, OrderSide, OrderType, TimeInForce};

#[tokio::main]
async fn main() -> Result<()> {
    let settings = Settings::from_file("config.json")?;
    let trading_client = BybitTradingClient::new(settings);
    
    // Create a spot limit order
    let response = trading_client.create_order(
        Category::Spot,
        "BTCUSDT".to_string(),
        OrderSide::Buy,
        OrderType::Limit,
        "0.001".to_string(),
        Some("40000".to_string()),
        Some(TimeInForce::GTC),
        None,
    ).await?;
    
    println!("Order created: {}", response.result.order_id);
    
    // Get order status
    let order_info = trading_client.get_order(
        Category::Spot,
        "BTCUSDT".to_string(),
        Some(response.result.order_id.clone()),
        None,
    ).await?;
    
    // Cancel the order
    trading_client.cancel_order(
        Category::Spot,
        "BTCUSDT".to_string(),
        Some(response.result.order_id),
        None,
    ).await?;
    
    Ok(())
}
```

For more examples, see [TRADING_EXAMPLES.md](TRADING_EXAMPLES.md).

## API Reference

### BybitOrderBookClient

- `new(settings, symbol, depth, market_type)` - Create a new orderbook client
- `get_orderbook()` - Get reference to the orderbook for external access
- `connect_and_subscribe()` - Connect to WebSocket and subscribe to orderbook updates
- `start_stats_logger()` - Start periodic orderbook statistics logging

### BybitTradingClient

- `new(settings)` - Create a new trading client
- `create_order(category, symbol, side, order_type, qty, price, time_in_force, order_link_id)` - Create a new order
- `cancel_order(category, symbol, order_id, order_link_id)` - Cancel an existing order
- `get_order(category, symbol, order_id, order_link_id)` - Get order information
- `get_position(category, symbol)` - Get position information (perpetual only)

### OrderBook

- `get_best_bid()` - Get best bid price and size
- `get_best_ask()` - Get best ask price and size
- `get_spread()` - Get bid-ask spread
- `get_bids(depth)` - Get top N bids
- `get_asks(depth)` - Get top N asks
- `get_total_bid_volume(depth)` - Get total bid volume
- `get_total_ask_volume(depth)` - Get total ask volume

## Testing

Run the test suite:

```bash
cargo test
```

Run with output:
```bash
cargo test -- --nocapture
```

## Building

Development build:
```bash
cargo build
```

Release build (optimized):
```bash
cargo build --release
```

## Project Structure

```
market-data-processor/
├── src/
│   ├── client/
│   │   ├── mod.rs
│   │   ├── websocket.rs      # WebSocket orderbook client
│   │   └── trading.rs        # REST API trading client
│   ├── config/
│   │   ├── mod.rs
│   │   └── settings.rs       # Configuration management
│   ├── models/
│   │   ├── mod.rs
│   │   ├── message.rs        # WebSocket message structures
│   │   ├── orderbook.rs      # Orderbook data structure
│   │   ├── price_level.rs    # Price level utilities
│   │   └── trading.rs        # Trading request/response models
│   ├── utils/
│   │   ├── mod.rs
│   │   ├── auth.rs           # WebSocket authentication
│   │   └── rest_auth.rs      # REST API authentication
│   ├── lib.rs
│   └── main.rs
├── config/
│   └── config.json.example
├── Cargo.toml
├── TRADING_EXAMPLES.md
└── README.md
```

## Dependencies

Key dependencies:
- `tokio` - Async runtime
- `tokio-tungstenite` - WebSocket client
- `reqwest` - HTTP client
- `serde` / `serde_json` - Serialization
- `rust_decimal` - Precise decimal arithmetic
- `hmac` / `sha2` - Authentication
- `tracing` - Logging

## Performance Considerations

- The orderbook is protected by `Arc<RwLock<>>` for thread-safe concurrent access
- Uses `BTreeMap` for efficient price-level ordering
- Minimal allocations during delta updates
- Async/await for non-blocking I/O

## License

[Add your license here]

## Contributing

Contributions are welcome! Please feel free to submit a Pull Request.

## Disclaimer

This software is for educational purposes only. Use at your own risk. Trading cryptocurrencies carries significant risk.
