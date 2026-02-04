//! SnapTrade webhook handling and verification

use hmac::{Hmac, Mac};
use serde::{Deserialize, Serialize};
use sha2::Sha256;

type HmacSha256 = Hmac<Sha256>;

/// Webhook payload from SnapTrade
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WebhookPayload {
    #[serde(rename = "event")]
    pub event_type: String,
    #[serde(rename = "userId")]
    pub user_id: String,
    pub payload: serde_json::Value,
}

/// Verify webhook signature using HMAC-SHA256
/// 
/// Returns true if the signature is valid.
pub fn verify_webhook_signature(body: &str, signature: &str, consumer_key: &str) -> bool {
    let mut mac = match HmacSha256::new_from_slice(consumer_key.as_bytes()) {
        Ok(m) => m,
        Err(_) => return false,
    };
    mac.update(body.as_bytes());
    let expected = hex::encode(mac.finalize().into_bytes());

    // Use constant-time comparison to prevent timing attacks
    constant_time_eq(&expected, signature)
}

/// Constant-time string comparison to prevent timing attacks
fn constant_time_eq(a: &str, b: &str) -> bool {
    if a.len() != b.len() {
        return false;
    }

    let a_bytes = a.as_bytes();
    let b_bytes = b.as_bytes();
    let mut result = 0u8;
    for (x, y) in a_bytes.iter().zip(b_bytes.iter()) {
        result |= x ^ y;
    }
    result == 0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_verify_webhook_signature() {
        let body = r#"{"event":"ACCOUNT_TRANSACTIONS_UPDATED","userId":"test"}"#;
        let consumer_key = "test_key";

        // Generate signature
        let mut mac = HmacSha256::new_from_slice(consumer_key.as_bytes()).unwrap();
        mac.update(body.as_bytes());
        let signature = hex::encode(mac.finalize().into_bytes());

        assert!(verify_webhook_signature(body, &signature, consumer_key));
        assert!(!verify_webhook_signature(body, "wrong_signature", consumer_key));
    }

    #[test]
    fn test_constant_time_eq() {
        assert!(constant_time_eq("hello", "hello"));
        assert!(!constant_time_eq("hello", "world"));
        assert!(!constant_time_eq("hello", "hell"));
    }
}
