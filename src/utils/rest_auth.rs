use anyhow::Result;
use hmac::{Hmac, KeyInit, Mac};
use sha2::Sha256;
use std::time::{SystemTime, UNIX_EPOCH};

type HmacSha256 = Hmac<Sha256>;

pub fn generate_rest_signature(
    api_secret: &str,
    timestamp: u64,
    params: &str,
) -> Result<String> {
    let message = format!("{}{}{}", timestamp, api_secret, params);

    let mut mac = HmacSha256::new_from_slice(api_secret.as_bytes())?;
    mac.update(message.as_bytes());

    let result = mac.finalize();
    Ok(hex::encode(result.into_bytes()))
}

pub fn get_timestamp_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("Time went backwards")
        .as_millis() as u64
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_generate_rest_signature() {
        let api_secret = "test_secret";
        let timestamp = 1234567890000u64;
        let params = "category=spot&symbol=BTCUSDT";

        let signature = generate_rest_signature(api_secret, timestamp, params).unwrap();
        assert!(!signature.is_empty());
        assert_eq!(signature.len(), 64); // SHA256 hex string length
    }

    #[test]
    fn test_get_timestamp_ms() {
        let timestamp = get_timestamp_ms();
        assert!(timestamp > 0);
    }
}
