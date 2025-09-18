use anyhow::Result;
use hmac::{Hmac, KeyInit, Mac};
use sha2::Sha256;
use std::time::{SystemTime, UNIX_EPOCH};

type HmacSha256 = Hmac<Sha256>;

pub fn generate_signature(api_secret: &str, expires: u64) -> Result<String> {
    let message = format!("GET/realtime{}", expires);

    let mut mac = HmacSha256::new_from_slice(api_secret.as_bytes())?;
    mac.update(message.as_bytes());

    let result = mac.finalize();
    Ok(hex::encode(result.into_bytes()))
}

pub fn generate_expires() -> u64 {
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("Time went backwards");

    (now.as_millis() + 1000) as u64 // Add 1 second
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_generate_signature() {
        let api_secret = "test_secret";
        let expires = 1234567890000u64;

        let signature = generate_signature(api_secret, expires).unwrap();
        assert!(!signature.is_empty());
        assert_eq!(signature.len(), 64); // SHA256 hex string length
    }

    #[test]
    fn test_generate_expires() {
        let expires = generate_expires();
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_millis() as u64;

        assert!(expires > now);
        assert!(expires <= now + 2000); // Should be within 2 seconds
    }
}