use reqwest::{Client, Method};
use serde::{de::DeserializeOwned, Serialize};
use std::time::{SystemTime, UNIX_EPOCH};

use crate::auth::{sign_request, sign_request_no_body};
use crate::error::{Result, SnapTradeError};
use crate::models::{
    Account, Balance, Brokerage, BrokerageAuthorization, CancelOrderResponse, 
    DeleteUserResponse, LoginRedirect, Order, OrderImpact, OrderRequest, 
    OrderResponse, Position, Quote, Status, Symbol, Transaction, UserRegistration,
};

const BASE_URL: &str = "https://api.snaptrade.com/api/v1";

/// SnapTrade API client
#[derive(Clone)]
pub struct SnapTradeClient {
    http: Client,
    client_id: String,
    consumer_key: String,
}

impl SnapTradeClient {
    /// Create a new SnapTrade client
    pub fn new(client_id: impl Into<String>, consumer_key: impl Into<String>) -> Self {
        Self {
            http: Client::new(),
            client_id: client_id.into(),
            consumer_key: consumer_key.into(),
        }
    }

    /// Get current Unix timestamp
    fn timestamp() -> i64 {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("Time went backwards")
            .as_secs() as i64
    }

    /// Build an authenticated request
    fn request(&self, method: Method, path: &str) -> AuthenticatedRequest<'_> {
        AuthenticatedRequest {
            client: self,
            method,
            path: path.to_string(),
            query: Vec::new(),
            body: None,
        }
    }

    /// GET request
    pub fn get(&self, path: &str) -> AuthenticatedRequest<'_> {
        self.request(Method::GET, path)
    }

    /// POST request
    pub fn post(&self, path: &str) -> AuthenticatedRequest<'_> {
        self.request(Method::POST, path)
    }

    /// DELETE request
    pub fn delete(&self, path: &str) -> AuthenticatedRequest<'_> {
        self.request(Method::DELETE, path)
    }

    // ─────────────────────────────────────────────────────────────
    // Authentication endpoints
    // ─────────────────────────────────────────────────────────────

    /// Check API status
    pub async fn status(&self) -> Result<Status> {
        self.get("/").send().await
    }

    /// Register a new user
    pub async fn register_user(&self, user_id: &str) -> Result<UserRegistration> {
        self.post("/snapTrade/registerUser")
            .json(&serde_json::json!({ "userId": user_id }))
            .send()
            .await
    }

    /// Delete a user
    pub async fn delete_user(&self, user_id: &str) -> Result<DeleteUserResponse> {
        self.delete("/snapTrade/deleteUser")
            .query("userId", user_id)
            .send()
            .await
    }

    /// Get a login redirect URI for a user to connect their brokerage
    pub async fn login_user(
        &self,
        user_id: &str,
        user_secret: &str,
        broker: Option<&str>,
    ) -> Result<LoginRedirect> {
        let mut req = self
            .post("/snapTrade/login")
            .query("userId", user_id)
            .query("userSecret", user_secret);
        
        if let Some(b) = broker {
            req = req.json(&serde_json::json!({ "broker": b }));
        }
        
        req.send().await
    }

    // ─────────────────────────────────────────────────────────────
    // Account endpoints
    // ─────────────────────────────────────────────────────────────

    /// List all accounts for a user
    pub async fn list_accounts(
        &self,
        user_id: &str,
        user_secret: &str,
    ) -> Result<Vec<Account>> {
        self.get("/accounts")
            .query("userId", user_id)
            .query("userSecret", user_secret)
            .send()
            .await
    }

    /// Get account balances
    pub async fn get_balances(
        &self,
        user_id: &str,
        user_secret: &str,
        account_id: &str,
    ) -> Result<Vec<Balance>> {
        self.get(&format!("/accounts/{}/balances", account_id))
            .query("userId", user_id)
            .query("userSecret", user_secret)
            .send()
            .await
    }

    /// Get account positions
    pub async fn get_positions(
        &self,
        user_id: &str,
        user_secret: &str,
        account_id: &str,
    ) -> Result<Vec<Position>> {
        self.get(&format!("/accounts/{}/positions", account_id))
            .query("userId", user_id)
            .query("userSecret", user_secret)
            .send()
            .await
    }

    /// Get account orders
    pub async fn get_orders(
        &self,
        user_id: &str,
        user_secret: &str,
        account_id: &str,
    ) -> Result<Vec<Order>> {
        self.get(&format!("/accounts/{}/orders", account_id))
            .query("userId", user_id)
            .query("userSecret", user_secret)
            .send()
            .await
    }

    // ─────────────────────────────────────────────────────────────
    // Trading endpoints
    // ─────────────────────────────────────────────────────────────

    /// Get quote for a symbol
    pub async fn get_quote(
        &self,
        user_id: &str,
        user_secret: &str,
        account_id: &str,
        symbols: &[&str],
    ) -> Result<Vec<Quote>> {
        self.get(&format!("/accounts/{}/quotes", account_id))
            .query("userId", user_id)
            .query("userSecret", user_secret)
            .query("symbols", &symbols.join(","))
            .send()
            .await
    }

    /// Preview an order (get impact without executing)
    pub async fn preview_order(
        &self,
        user_id: &str,
        user_secret: &str,
        order: &OrderRequest,
    ) -> Result<OrderImpact> {
        self.post("/trade/impact")
            .query("userId", user_id)
            .query("userSecret", user_secret)
            .json(order)
            .send()
            .await
    }

    /// Place an order
    pub async fn place_order(
        &self,
        user_id: &str,
        user_secret: &str,
        trade_id: &str,
    ) -> Result<OrderResponse> {
        self.post(&format!("/trade/{}", trade_id))
            .query("userId", user_id)
            .query("userSecret", user_secret)
            .send()
            .await
    }

    /// Cancel an order
    pub async fn cancel_order(
        &self,
        user_id: &str,
        user_secret: &str,
        account_id: &str,
        order_id: &str,
    ) -> Result<CancelOrderResponse> {
        self.post(&format!("/accounts/{}/orders/cancel", account_id))
            .query("userId", user_id)
            .query("userSecret", user_secret)
            .json(&serde_json::json!({ "brokerage_order_id": order_id }))
            .send()
            .await
    }

    // ─────────────────────────────────────────────────────────────
    // Reference data endpoints
    // ─────────────────────────────────────────────────────────────

    /// List supported brokerages
    pub async fn list_brokerages(&self) -> Result<Vec<Brokerage>> {
        self.get("/brokerages").send().await
    }

    /// Search for symbols
    pub async fn search_symbols(
        &self,
        user_id: &str,
        user_secret: &str,
        account_id: &str,
        query: &str,
    ) -> Result<Vec<Symbol>> {
        self.post(&format!("/accounts/{}/symbols", account_id))
            .query("userId", user_id)
            .query("userSecret", user_secret)
            .json(&serde_json::json!({ "substring": query }))
            .send()
            .await
    }

    // ─────────────────────────────────────────────────────────────
    // Connection (Authorization) endpoints
    // ─────────────────────────────────────────────────────────────

    /// List all brokerage connections (authorizations) for a user
    pub async fn list_connections(
        &self,
        user_id: &str,
        user_secret: &str,
    ) -> Result<Vec<BrokerageAuthorization>> {
        self.get("/authorizations")
            .query("userId", user_id)
            .query("userSecret", user_secret)
            .send()
            .await
    }

    /// Get a specific brokerage connection by ID
    pub async fn get_connection(
        &self,
        user_id: &str,
        user_secret: &str,
        authorization_id: &str,
    ) -> Result<BrokerageAuthorization> {
        self.get(&format!("/authorizations/{}", authorization_id))
            .query("userId", user_id)
            .query("userSecret", user_secret)
            .send()
            .await
    }

    /// Delete a brokerage connection
    pub async fn delete_connection(
        &self,
        user_id: &str,
        user_secret: &str,
        authorization_id: &str,
    ) -> Result<()> {
        let _: serde_json::Value = self
            .delete(&format!("/authorizations/{}", authorization_id))
            .query("userId", user_id)
            .query("userSecret", user_secret)
            .send()
            .await?;
        Ok(())
    }

    /// Refresh a brokerage connection (trigger re-sync)
    pub async fn refresh_connection(
        &self,
        user_id: &str,
        user_secret: &str,
        authorization_id: &str,
    ) -> Result<BrokerageAuthorization> {
        self.post(&format!("/authorizations/{}/refresh", authorization_id))
            .query("userId", user_id)
            .query("userSecret", user_secret)
            .send()
            .await
    }

    /// Get login link URL for connecting a brokerage
    /// This is an alternative to login_user that supports more options
    pub async fn get_login_link(
        &self,
        user_id: &str,
        user_secret: &str,
        broker_id: Option<&str>,
        redirect_uri: Option<&str>,
    ) -> Result<String> {
        let mut body = serde_json::json!({
            "userId": user_id,
            "userSecret": user_secret,
            "immediateRedirect": true,
        });

        if let Some(broker) = broker_id {
            body["broker"] = serde_json::Value::String(broker.to_string());
        }
        if let Some(redirect) = redirect_uri {
            body["customRedirect"] = serde_json::Value::String(redirect.to_string());
        }

        let response: LoginRedirect = self
            .post("/snapTrade/login")
            .query("userId", user_id)
            .query("userSecret", user_secret)
            .json(&body)
            .send()
            .await?;

        Ok(response.redirect_uri)
    }

    // ─────────────────────────────────────────────────────────────
    // Transaction / Activity endpoints
    // ─────────────────────────────────────────────────────────────

    /// Get transactions/activities for a user
    pub async fn get_transactions(
        &self,
        user_id: &str,
        user_secret: &str,
        start_date: Option<&str>,
        end_date: Option<&str>,
        account_ids: Option<&[String]>,
    ) -> Result<Vec<Transaction>> {
        let mut req = self
            .get("/activities")
            .query("userId", user_id)
            .query("userSecret", user_secret);

        if let Some(start) = start_date {
            req = req.query("startDate", start);
        }
        if let Some(end) = end_date {
            req = req.query("endDate", end);
        }
        if let Some(accounts) = account_ids {
            req = req.query("accounts", &accounts.join(","));
        }

        req.send().await
    }
}

/// Builder for authenticated requests
pub struct AuthenticatedRequest<'a> {
    client: &'a SnapTradeClient,
    method: Method,
    path: String,
    query: Vec<(String, String)>,
    body: Option<serde_json::Value>,
}

impl<'a> AuthenticatedRequest<'a> {
    /// Add a query parameter
    pub fn query(mut self, key: &str, value: &str) -> Self {
        self.query.push((key.to_string(), value.to_string()));
        self
    }

    /// Set JSON body
    pub fn json<T: Serialize>(mut self, body: &T) -> Self {
        self.body = Some(serde_json::to_value(body).expect("Failed to serialize body"));
        self
    }

    /// Send the request
    pub async fn send<T: DeserializeOwned>(self) -> Result<T> {
        let timestamp = SnapTradeClient::timestamp();
        
        // Build query string
        let mut query_pairs = self.query.clone();
        query_pairs.push(("clientId".to_string(), self.client.client_id.clone()));
        query_pairs.push(("timestamp".to_string(), timestamp.to_string()));
        
        let query_string: String = query_pairs
            .iter()
            .map(|(k, v)| format!("{}={}", k, v))
            .collect::<Vec<_>>()
            .join("&");
        
        // Full path for signature (includes /api/v1 prefix)
        let full_path = format!("/api/v1{}", self.path);
        
        // Generate signature - include body in signature if present
        let signature = match &self.body {
            Some(body) => sign_request(
                &self.client.consumer_key,
                &full_path,
                &query_string,
                body,
            ),
            None => sign_request_no_body(
                &self.client.consumer_key,
                &full_path,
                &query_string,
            ),
        };
        
        // Build URL
        let url = format!("{}{}?{}", BASE_URL, self.path, query_string);
        
        // Build request
        let mut req = self.client.http.request(self.method, &url)
            .header("Signature", &signature);
        
        if let Some(body) = &self.body {
            req = req.json(body);
        }
        
        // Send and handle response
        let response = req.send().await?;
        let status = response.status().as_u16();
        
        if status >= 400 {
            let text = response.text().await.unwrap_or_default();
            return Err(SnapTradeError::Api {
                status,
                message: text,
            });
        }
        
        let data = response.json().await?;
        Ok(data)
    }
}
