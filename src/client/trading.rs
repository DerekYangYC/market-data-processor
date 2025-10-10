use crate::config::Settings;
use crate::models::*;
use crate::utils::{generate_rest_signature, get_timestamp_ms};
use anyhow::{Context, Result};
use reqwest::Client;
use tracing::info;

pub struct BybitTradingClient {
    client: Client,
    settings: Settings,
}

impl BybitTradingClient {
    pub fn new(settings: Settings) -> Self {
        Self {
            client: Client::new(),
            settings,
        }
    }

    /// Generate authentication headers for REST API
    fn generate_auth_headers(
        &self,
        params: &str,
    ) -> Result<(String, String, String)> {
        let timestamp = get_timestamp_ms();
        let signature = generate_rest_signature(
            &self.settings.api.api_secret,
            timestamp,
            params,
        )?;

        Ok((
            self.settings.api.api_key.clone(),
            timestamp.to_string(),
            signature,
        ))
    }

    /// Create a new order
    pub async fn create_order(
        &self,
        category: Category,
        symbol: String,
        side: OrderSide,
        order_type: OrderType,
        qty: String,
        price: Option<String>,
        time_in_force: Option<TimeInForce>,
        order_link_id: Option<String>,
    ) -> Result<CreateOrderResponse> {
        let request = CreateOrderRequest {
            category,
            symbol,
            side,
            order_type,
            qty,
            price,
            time_in_force,
            order_link_id,
        };

        let params = serde_json::to_string(&request)?;
        let (api_key, timestamp, signature) = self.generate_auth_headers(&params)?;

        let url = format!("{}/v5/order/create", self.settings.get_rest_url());

        info!("Creating order: {:?}", request);

        let response = self
            .client
            .post(&url)
            .header("X-BAPI-API-KEY", api_key)
            .header("X-BAPI-TIMESTAMP", timestamp)
            .header("X-BAPI-SIGN", signature)
            .header("Content-Type", "application/json")
            .json(&request)
            .send()
            .await
            .context("Failed to send create order request")?;

        let result: CreateOrderResponse = response
            .json()
            .await
            .context("Failed to parse create order response")?;

        if result.ret_code != 0 {
            return Err(anyhow::anyhow!(
                "Create order failed: {} (code: {})",
                result.ret_msg,
                result.ret_code
            ));
        }

        info!("Order created successfully: {}", result.result.order_id);
        Ok(result)
    }

    /// Cancel an existing order
    pub async fn cancel_order(
        &self,
        category: Category,
        symbol: String,
        order_id: Option<String>,
        order_link_id: Option<String>,
    ) -> Result<CancelOrderResponse> {
        if order_id.is_none() && order_link_id.is_none() {
            return Err(anyhow::anyhow!(
                "Either order_id or order_link_id must be provided"
            ));
        }

        let request = CancelOrderRequest {
            category,
            symbol,
            order_id,
            order_link_id,
        };

        let params = serde_json::to_string(&request)?;
        let (api_key, timestamp, signature) = self.generate_auth_headers(&params)?;

        let url = format!("{}/v5/order/cancel", self.settings.get_rest_url());

        info!("Canceling order: {:?}", request);

        let response = self
            .client
            .post(&url)
            .header("X-BAPI-API-KEY", api_key)
            .header("X-BAPI-TIMESTAMP", timestamp)
            .header("X-BAPI-SIGN", signature)
            .header("Content-Type", "application/json")
            .json(&request)
            .send()
            .await
            .context("Failed to send cancel order request")?;

        let result: CancelOrderResponse = response
            .json()
            .await
            .context("Failed to parse cancel order response")?;

        if result.ret_code != 0 {
            return Err(anyhow::anyhow!(
                "Cancel order failed: {} (code: {})",
                result.ret_msg,
                result.ret_code
            ));
        }

        info!("Order canceled successfully: {}", result.result.order_id);
        Ok(result)
    }

    /// Get order information
    pub async fn get_order(
        &self,
        category: Category,
        symbol: String,
        order_id: Option<String>,
        order_link_id: Option<String>,
    ) -> Result<GetOrderResponse> {
        if order_id.is_none() && order_link_id.is_none() {
            return Err(anyhow::anyhow!(
                "Either order_id or order_link_id must be provided"
            ));
        }

        let mut params_vec = vec![
            format!("category={}", serde_json::to_string(&category)?),
            format!("symbol={}", symbol),
        ];

        if let Some(oid) = &order_id {
            params_vec.push(format!("orderId={}", oid));
        }
        if let Some(olid) = &order_link_id {
            params_vec.push(format!("orderLinkId={}", olid));
        }

        let params = params_vec.join("&");
        let (api_key, timestamp, signature) = self.generate_auth_headers(&params)?;

        let url = format!("{}/v5/order/realtime?{}", self.settings.get_rest_url(), params);

        info!("Getting order info for symbol: {}", symbol);

        let response = self
            .client
            .get(&url)
            .header("X-BAPI-API-KEY", api_key)
            .header("X-BAPI-TIMESTAMP", timestamp)
            .header("X-BAPI-SIGN", signature)
            .send()
            .await
            .context("Failed to send get order request")?;

        let result: GetOrderResponse = response
            .json()
            .await
            .context("Failed to parse get order response")?;

        if result.ret_code != 0 {
            return Err(anyhow::anyhow!(
                "Get order failed: {} (code: {})",
                result.ret_msg,
                result.ret_code
            ));
        }

        Ok(result)
    }

    /// Get position information (only for perpetual contracts)
    pub async fn get_position(
        &self,
        category: Category,
        symbol: Option<String>,
    ) -> Result<GetPositionResponse> {
        // Positions are only available for perpetual contracts
        match category {
            Category::Spot => {
                return Err(anyhow::anyhow!(
                    "Positions are not available for spot trading"
                ));
            }
            _ => {}
        }

        let mut params_vec = vec![
            format!("category={}", serde_json::to_string(&category)?),
        ];

        if let Some(sym) = &symbol {
            params_vec.push(format!("symbol={}", sym));
        }

        let params = params_vec.join("&");
        let (api_key, timestamp, signature) = self.generate_auth_headers(&params)?;

        let url = format!("{}/v5/position/list?{}", self.settings.get_rest_url(), params);

        info!("Getting position info");

        let response = self
            .client
            .get(&url)
            .header("X-BAPI-API-KEY", api_key)
            .header("X-BAPI-TIMESTAMP", timestamp)
            .header("X-BAPI-SIGN", signature)
            .send()
            .await
            .context("Failed to send get position request")?;

        let result: GetPositionResponse = response
            .json()
            .await
            .context("Failed to parse get position response")?;

        if result.ret_code != 0 {
            return Err(anyhow::anyhow!(
                "Get position failed: {} (code: {})",
                result.ret_msg,
                result.ret_code
            ));
        }

        Ok(result)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn create_test_settings() -> Settings {
        let mut settings = Settings::default();
        settings.api.api_key = "test_api_key".to_string();
        settings.api.api_secret = "test_api_secret".to_string();
        settings
    }

    #[test]
    fn test_new_trading_client() {
        let settings = create_test_settings();
        let client = BybitTradingClient::new(settings.clone());
        assert_eq!(client.settings.api.api_key, "test_api_key");
    }

    #[test]
    fn test_generate_auth_headers() {
        let settings = create_test_settings();
        let client = BybitTradingClient::new(settings);
        
        let params = "test_params";
        let result = client.generate_auth_headers(params);
        
        assert!(result.is_ok());
        let (api_key, timestamp, signature) = result.unwrap();
        assert_eq!(api_key, "test_api_key");
        assert!(!timestamp.is_empty());
        assert!(!signature.is_empty());
        assert_eq!(signature.len(), 64); // SHA256 hex string length
    }

    #[tokio::test]
    async fn test_cancel_order_validation() {
        let settings = create_test_settings();
        let client = BybitTradingClient::new(settings);
        
        // Should fail when neither order_id nor order_link_id is provided
        let result = client.cancel_order(
            Category::Spot,
            "BTCUSDT".to_string(),
            None,
            None,
        ).await;
        
        assert!(result.is_err());
        assert!(result.unwrap_err().to_string().contains("Either order_id or order_link_id must be provided"));
    }

    #[tokio::test]
    async fn test_get_order_validation() {
        let settings = create_test_settings();
        let client = BybitTradingClient::new(settings);
        
        // Should fail when neither order_id nor order_link_id is provided
        let result = client.get_order(
            Category::Spot,
            "BTCUSDT".to_string(),
            None,
            None,
        ).await;
        
        assert!(result.is_err());
        assert!(result.unwrap_err().to_string().contains("Either order_id or order_link_id must be provided"));
    }

    #[tokio::test]
    async fn test_get_position_spot_validation() {
        let settings = create_test_settings();
        let client = BybitTradingClient::new(settings);
        
        // Should fail for spot category
        let result = client.get_position(
            Category::Spot,
            Some("BTCUSDT".to_string()),
        ).await;
        
        assert!(result.is_err());
        assert!(result.unwrap_err().to_string().contains("Positions are not available for spot trading"));
    }
}
