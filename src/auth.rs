use base64::Engine;
use hmac::{Hmac, Mac};
use serde::Serialize;
use sha2::Sha256;

type HmacSha256 = Hmac<Sha256>;

/// Signature payload structure as per SnapTrade API docs
#[derive(Serialize)]
struct SignaturePayload<'a, T: Serialize> {
    content: &'a T,
    path: &'a str,
    query: &'a str,
}

/// Generate HMAC-SHA256 signature for SnapTrade API authentication
/// 
/// The signature is computed over a JSON object containing:
/// - content: the request body (or empty object if none)
/// - path: the API path (e.g., "/api/v1/snapTrade/registerUser")
/// - query: the query string (e.g., "clientId=XXX&timestamp=123")
pub fn sign_request<T: Serialize>(
    consumer_key: &str,
    path: &str,
    query: &str,
    content: &T,
) -> String {
    let payload = SignaturePayload {
        content,
        path,
        query,
    };
    
    let sig_content = serde_json::to_string(&payload)
        .expect("Failed to serialize signature payload");
    
    let mut mac = HmacSha256::new_from_slice(consumer_key.as_bytes())
        .expect("HMAC can accept any key length");
    mac.update(sig_content.as_bytes());
    
    let result = mac.finalize();
    base64::engine::general_purpose::STANDARD.encode(result.into_bytes())
}

/// Sign a request with no body (uses null for content, not empty object)
pub fn sign_request_no_body(
    consumer_key: &str,
    path: &str,
    query: &str,
) -> String {
    sign_request(consumer_key, path, query, &serde_json::Value::Null)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sign_request() {
        // Test case from SnapTrade docs
        let sig = sign_request(
            "test_key",
            "/api/v1/snapTrade/registerUser",
            "clientId=TEST&timestamp=1234567890",
            &serde_json::json!({ "userId": "test" }),
        );
        assert!(!sig.is_empty());
    }
}
