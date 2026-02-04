use serde::{Deserialize, Serialize};

// ─────────────────────────────────────────────────────────────
// API Status
// ─────────────────────────────────────────────────────────────

#[derive(Debug, Deserialize)]
pub struct Status {
    pub version: Option<i32>,
    pub timestamp: Option<String>,
    pub online: Option<bool>,
}

// ─────────────────────────────────────────────────────────────
// Authentication
// ─────────────────────────────────────────────────────────────

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UserRegistration {
    pub user_id: String,
    pub user_secret: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DeleteUserResponse {
    pub status: Option<String>,
    pub user_id: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct LoginRedirect {
    #[serde(alias = "redirectUri", alias = "redirectURI", alias = "redirect_uri")]
    pub redirect_uri: String,
}

// ─────────────────────────────────────────────────────────────
// Accounts
// ─────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Account {
    pub id: String,
    pub brokerage_authorization: Option<String>,
    pub name: Option<String>,
    pub number: Option<String>,
    pub institution_name: Option<String>,
    pub sync_status: Option<SyncStatus>,
    pub meta: Option<AccountMeta>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SyncStatus {
    pub holdings: Option<HoldingsSync>,
    pub transactions: Option<TransactionsSync>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HoldingsSync {
    pub last_successful_sync: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TransactionsSync {
    pub last_successful_sync: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Balance {
    pub currency: Option<Currency>,
    pub cash: Option<f64>,
    pub buying_power: Option<f64>,
}

#[derive(Debug, Deserialize)]
pub struct Currency {
    pub id: Option<String>,
    pub code: Option<String>,
    pub name: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Position {
    pub symbol: Option<PositionSymbol>,
    pub units: Option<f64>,
    pub price: Option<f64>,
    pub open_pnl: Option<f64>,
    pub average_purchase_price: Option<f64>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PositionSymbol {
    pub id: Option<String>,
    pub symbol: Option<String>,
    pub raw_symbol: Option<String>,
    pub description: Option<String>,
}

// ─────────────────────────────────────────────────────────────
// Orders
// ─────────────────────────────────────────────────────────────

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Order {
    pub brokerage_order_id: Option<String>,
    pub status: Option<String>,
    pub symbol: Option<String>,
    pub universal_symbol: Option<UniversalSymbol>,
    pub action: Option<String>,
    pub total_quantity: Option<f64>,
    pub open_quantity: Option<f64>,
    pub canceled_quantity: Option<f64>,
    pub filled_quantity: Option<f64>,
    pub execution_price: Option<f64>,
    pub limit_price: Option<f64>,
    pub stop_price: Option<f64>,
    pub order_type: Option<String>,
    pub time_in_force: Option<String>,
    pub time_placed: Option<String>,
    pub time_updated: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UniversalSymbol {
    pub id: Option<String>,
    pub symbol: Option<String>,
    pub description: Option<String>,
    pub currency: Option<Currency>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OrderRequest {
    pub account_id: String,
    pub action: OrderAction,
    pub universal_symbol_id: String,
    pub order_type: OrderType,
    pub time_in_force: TimeInForce,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub price: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stop: Option<f64>,
    pub units: f64,
}

#[derive(Debug, Serialize, Clone, Copy)]
#[serde(rename_all = "UPPERCASE")]
pub enum OrderAction {
    Buy,
    Sell,
}

#[derive(Debug, Serialize, Clone, Copy)]
pub enum OrderType {
    Market,
    Limit,
    StopLimit,
    Stop,
}

#[derive(Debug, Serialize, Clone, Copy)]
pub enum TimeInForce {
    Day,
    #[serde(rename = "GTC")]
    GoodTilCanceled,
    #[serde(rename = "FOK")]
    FillOrKill,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OrderImpact {
    pub trade: Option<TradeDetails>,
    pub trade_impacts: Option<Vec<TradeImpact>>,
    pub combined_remaining_balance: Option<Balance>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TradeDetails {
    pub id: Option<String>,
    pub account: Option<String>,
    pub symbol: Option<UniversalSymbol>,
    pub action: Option<String>,
    pub units: Option<f64>,
    pub price: Option<f64>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TradeImpact {
    pub account: Option<String>,
    pub currency: Option<String>,
    pub remaining_cash: Option<f64>,
    pub estimated_commission: Option<f64>,
    pub forex_fees: Option<f64>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OrderResponse {
    pub brokerage_order_id: Option<String>,
    pub status: Option<String>,
    pub symbol: Option<String>,
    pub action: Option<String>,
    pub units: Option<f64>,
    pub price: Option<f64>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CancelOrderResponse {
    pub order_id: Option<String>,
    pub status: Option<String>,
}

// ─────────────────────────────────────────────────────────────
// Quotes
// ─────────────────────────────────────────────────────────────

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Quote {
    pub symbol: Option<UniversalSymbol>,
    pub bid_price: Option<f64>,
    pub ask_price: Option<f64>,
    pub last_trade_price: Option<f64>,
    pub bid_size: Option<f64>,
    pub ask_size: Option<f64>,
}

// ─────────────────────────────────────────────────────────────
// Reference Data
// ─────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Brokerage {
    pub id: String,
    pub slug: Option<String>,
    pub name: String,
    pub display_name: Option<String>,
    pub url: Option<String>,
    pub description: Option<String>,
    pub logo: Option<String>,
    pub allows_trading: Option<bool>,
    pub allows_fractional_units: Option<bool>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Symbol {
    pub id: Option<String>,
    pub symbol: Option<String>,
    pub raw_symbol: Option<String>,
    pub description: Option<String>,
    pub currency: Option<Currency>,
    pub exchange: Option<Exchange>,
}

#[derive(Debug, Deserialize)]
pub struct Exchange {
    pub id: Option<String>,
    pub code: Option<String>,
    pub name: Option<String>,
}

// ─────────────────────────────────────────────────────────────
// Connections (Brokerage Authorizations)
// ─────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BrokerageAuthorization {
    pub id: String,
    pub created_date: Option<String>,
    pub brokerage: Option<BrokerageInfo>,
    pub name: Option<String>,
    #[serde(rename = "type")]
    pub auth_type: Option<String>,
    pub disabled: Option<bool>,
    pub disabled_date: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BrokerageInfo {
    pub id: Option<String>,
    pub name: Option<String>,
    pub slug: Option<String>,
    pub logo: Option<String>,
    pub display_name: Option<String>,
}

// ─────────────────────────────────────────────────────────────
// Transactions / Activities
// ─────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Transaction {
    pub id: Option<String>,
    pub account: Option<TransactionAccount>,
    pub symbol: Option<TransactionSymbol>,
    pub description: Option<String>,
    #[serde(rename = "type")]
    pub transaction_type: Option<String>,
    pub option_type: Option<String>,
    pub amount: Option<f64>,
    pub units: Option<f64>,
    pub price: Option<f64>,
    pub currency: Option<TransactionCurrency>,
    pub fee: Option<f64>,
    pub settlement_date: Option<String>,
    pub trade_date: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TransactionAccount {
    pub id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TransactionSymbol {
    pub symbol: Option<String>,
    pub raw_symbol: Option<String>,
    pub underlying_symbol: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TransactionCurrency {
    pub code: Option<String>,
}

// ─────────────────────────────────────────────────────────────
// Account metadata extension
// ─────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AccountMeta {
    #[serde(rename = "type")]
    pub account_type: Option<String>,
    pub status: Option<String>,
}
