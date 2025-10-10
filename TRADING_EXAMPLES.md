# Bybit Trading Client Usage Examples

This document shows how to use the new `BybitTradingClient` for trading operations.

## Creating a Trading Client

```rust
use market_data_processor::{Settings, BybitTradingClient};
use market_data_processor::models::{Category, OrderSide, OrderType, TimeInForce};

// Load settings from config file
let settings = Settings::from_file("config.json")?;

// Create trading client
let trading_client = BybitTradingClient::new(settings);
```

## Creating Orders

### Spot Market Order
```rust
let response = trading_client.create_order(
    Category::Spot,
    "BTCUSDT".to_string(),
    OrderSide::Buy,
    OrderType::Market,
    "0.001".to_string(),  // quantity
    None,  // no price for market order
    None,  // no time in force for market order
    None,  // optional order_link_id
).await?;

println!("Order created: {}", response.result.order_id);
```

### Spot Limit Order
```rust
let response = trading_client.create_order(
    Category::Spot,
    "BTCUSDT".to_string(),
    OrderSide::Buy,
    OrderType::Limit,
    "0.001".to_string(),  // quantity
    Some("40000".to_string()),  // price
    Some(TimeInForce::GTC),  // Good Till Cancel
    Some("my-order-001".to_string()),  // custom order link id
).await?;

println!("Order created: {}", response.result.order_id);
```

### Perpetual (Linear) Market Order
```rust
let response = trading_client.create_order(
    Category::Linear,
    "BTCUSDT".to_string(),
    OrderSide::Buy,
    OrderType::Market,
    "0.01".to_string(),  // quantity
    None,
    None,
    None,
).await?;

println!("Perpetual order created: {}", response.result.order_id);
```

### Perpetual (Linear) Limit Order
```rust
let response = trading_client.create_order(
    Category::Linear,
    "BTCUSDT".to_string(),
    OrderSide::Sell,
    OrderType::Limit,
    "0.01".to_string(),  // quantity
    Some("45000".to_string()),  // price
    Some(TimeInForce::GTC),
    None,
).await?;

println!("Perpetual limit order created: {}", response.result.order_id);
```

## Canceling Orders

### Cancel by Order ID
```rust
let response = trading_client.cancel_order(
    Category::Spot,
    "BTCUSDT".to_string(),
    Some("order-id-123".to_string()),
    None,
).await?;

println!("Order canceled: {}", response.result.order_id);
```

### Cancel by Order Link ID
```rust
let response = trading_client.cancel_order(
    Category::Linear,
    "BTCUSDT".to_string(),
    None,
    Some("my-order-001".to_string()),
).await?;

println!("Order canceled: {}", response.result.order_link_id);
```

## Getting Order Information

### Get Order by ID
```rust
let response = trading_client.get_order(
    Category::Spot,
    "BTCUSDT".to_string(),
    Some("order-id-123".to_string()),
    None,
).await?;

for order in response.result.list {
    println!("Order: {} - Status: {}", order.order_id, order.order_status);
}
```

### Get Order by Link ID
```rust
let response = trading_client.get_order(
    Category::Linear,
    "BTCUSDT".to_string(),
    None,
    Some("my-order-001".to_string()),
).await?;

for order in response.result.list {
    println!("Order: {} - Status: {}", order.order_id, order.order_status);
}
```

## Getting Position Information

### Get All Positions for Linear Perpetual
```rust
let response = trading_client.get_position(
    Category::Linear,
    None,  // Get all positions
).await?;

for position in response.result.list {
    println!("Position: {} - Size: {} - PnL: {}", 
        position.symbol, position.size, position.unrealised_pnl);
}
```

### Get Specific Position
```rust
let response = trading_client.get_position(
    Category::Linear,
    Some("BTCUSDT".to_string()),
).await?;

for position in response.result.list {
    println!("Symbol: {}", position.symbol);
    println!("Side: {}", position.side);
    println!("Size: {}", position.size);
    println!("Entry Price: {}", position.entry_price);
    println!("Unrealised PnL: {}", position.unrealised_pnl);
    println!("Leverage: {}", position.leverage);
}
```

### Note on Positions for Spot
Positions are only available for perpetual contracts (Linear and Inverse categories). Attempting to get positions for Spot will result in an error:

```rust
// This will return an error
let result = trading_client.get_position(
    Category::Spot,
    Some("BTCUSDT".to_string()),
).await;

assert!(result.is_err());
// Error: "Positions are not available for spot trading"
```

## Using Orderbook with Trading Client

You can combine the orderbook client with the trading client:

```rust
use market_data_processor::{Settings, BybitOrderBookClient, BybitTradingClient};
use std::sync::Arc;

// Load settings
let settings = Settings::from_file("config.json")?;

// Create orderbook client for market data
let orderbook_client = BybitOrderBookClient::new(
    settings.clone(),
    "BTCUSDT".to_string(),
    50,
    "spot".to_string(),
);

// Create trading client for trading operations
let trading_client = BybitTradingClient::new(settings);

// Get access to orderbook data
let orderbook = orderbook_client.get_orderbook();

// Read orderbook and make trading decisions
let book = orderbook.read().await;
if let Some((best_bid, _)) = book.get_best_bid() {
    if let Some((best_ask, _)) = book.get_best_ask() {
        println!("Spread: {}", best_ask - best_bid);
        
        // Place order based on orderbook data
        // ... your trading logic here ...
    }
}
```

## Configuration

Make sure your `config.json` includes the API credentials:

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
