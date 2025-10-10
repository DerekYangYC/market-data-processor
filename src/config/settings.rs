use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;


#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApiConfig {
    pub api_key: String,
    pub api_secret: String,
    pub testnet: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RestEndpoints {
    pub base_url: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RestConfig {
    pub mainnet: RestEndpoints,
    pub testnet: RestEndpoints,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WebSocketEndpoints {
    pub linear: String,
    pub spot: String,
    pub inverse: String,
    pub option: String,
    pub private: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WebSocketConfig {
    pub mainnet: WebSocketEndpoints,
    pub testnet: WebSocketEndpoints,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TradingConfig {
    pub default_symbol: String,
    pub default_depth: u32,
    pub ping_interval_seconds: u64,
    pub stats_interval_seconds: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Settings {
    pub api: ApiConfig,
    pub websocket: WebSocketConfig,
    pub rest: RestConfig,
    pub trading: TradingConfig,
}

impl Settings {
    pub fn from_file<P: AsRef<Path>>(path: P) -> Result<Self> {
        let content = fs::read_to_string(path)
            .context("Failed to read configuration file")?;

        let settings: Settings = serde_json::from_str(&content)
            .context("Failed to parse configuration file")?;

        Ok(settings)
    }

    pub fn get_websocket_url(&self, market_type: &str) -> Result<String> {
        let endpoints = if self.api.testnet {
            &self.websocket.testnet
        } else {
            &self.websocket.mainnet
        };

        let url = match market_type.to_lowercase().as_str() {
            "linear" => &endpoints.linear,
            "spot" => &endpoints.spot,
            "inverse" => &endpoints.inverse,
            "option" => &endpoints.option,
            "private" => &endpoints.private,
            _ => return Err(anyhow::anyhow!("Unknown market type: {}", market_type)),
        };

        Ok(url.clone())
    }

    pub fn get_rest_url(&self) -> String {
        if self.api.testnet {
            self.rest.testnet.base_url.clone()
        } else {
            self.rest.mainnet.base_url.clone()
        }
    }

    pub fn validate(&self) -> Result<()> {
        if self.api.api_key.is_empty() {
            return Err(anyhow::anyhow!("API key cannot be empty"));
        }

        if self.api.api_secret.is_empty() {
            return Err(anyhow::anyhow!("API secret cannot be empty"));
        }

        if self.trading.default_symbol.is_empty() {
            return Err(anyhow::anyhow!("Default symbol cannot be empty"));
        }

        if self.trading.default_depth == 0 {
            return Err(anyhow::anyhow!("Default depth must be greater than 0"));
        }

        Ok(())
    }
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            api: ApiConfig {
                api_key: String::new(),
                api_secret: String::new(),
                testnet: true,
            },
            websocket: WebSocketConfig {
                mainnet: WebSocketEndpoints {
                    linear: "wss://stream.bybit.com/v5/public/linear".to_string(),
                    spot: "wss://stream.bybit.com/v5/public/spot".to_string(),
                    inverse: "wss://stream.bybit.com/v5/public/inverse".to_string(),
                    option: "wss://stream.bybit.com/v5/public/option".to_string(),
                    private: "wss://stream.bybit.com/v5/private".to_string(),
                },
                testnet: WebSocketEndpoints {
                    linear: "wss://stream-testnet.bybit.com/v5/public/linear".to_string(),
                    spot: "wss://stream-testnet.bybit.com/v5/public/spot".to_string(),
                    inverse: "wss://stream-testnet.bybit.com/v5/public/inverse".to_string(),
                    option: "wss://stream-testnet.bybit.com/v5/public/option".to_string(),
                    private: "wss://stream-testnet.bybit.com/v5/private".to_string(),
                },
            },
            rest: RestConfig {
                mainnet: RestEndpoints {
                    base_url: "https://api.bybit.com".to_string(),
                },
                testnet: RestEndpoints {
                    base_url: "https://api-testnet.bybit.com".to_string(),
                },
            },
            trading: TradingConfig {
                default_symbol: "BTCUSDT".to_string(),
                default_depth: 50,
                ping_interval_seconds: 20,
                stats_interval_seconds: 5,
            },
        }
    }
}