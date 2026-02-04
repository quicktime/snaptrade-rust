// Trading helpers and builders
// Main functionality is in client.rs

use crate::models::{OrderAction, OrderRequest, OrderType, TimeInForce};

/// Builder for creating order requests
pub struct OrderBuilder {
    account_id: String,
    action: OrderAction,
    symbol_id: String,
    units: f64,
    order_type: OrderType,
    time_in_force: TimeInForce,
    price: Option<f64>,
    stop: Option<f64>,
}

impl OrderBuilder {
    /// Start building a buy order
    pub fn buy(account_id: impl Into<String>, symbol_id: impl Into<String>, units: f64) -> Self {
        Self {
            account_id: account_id.into(),
            action: OrderAction::Buy,
            symbol_id: symbol_id.into(),
            units,
            order_type: OrderType::Market,
            time_in_force: TimeInForce::Day,
            price: None,
            stop: None,
        }
    }

    /// Start building a sell order
    pub fn sell(account_id: impl Into<String>, symbol_id: impl Into<String>, units: f64) -> Self {
        Self {
            account_id: account_id.into(),
            action: OrderAction::Sell,
            symbol_id: symbol_id.into(),
            units,
            order_type: OrderType::Market,
            time_in_force: TimeInForce::Day,
            price: None,
            stop: None,
        }
    }

    /// Set as limit order
    pub fn limit(mut self, price: f64) -> Self {
        self.order_type = OrderType::Limit;
        self.price = Some(price);
        self
    }

    /// Set as stop order
    pub fn stop(mut self, stop_price: f64) -> Self {
        self.order_type = OrderType::Stop;
        self.stop = Some(stop_price);
        self
    }

    /// Set as stop-limit order
    pub fn stop_limit(mut self, stop_price: f64, limit_price: f64) -> Self {
        self.order_type = OrderType::StopLimit;
        self.stop = Some(stop_price);
        self.price = Some(limit_price);
        self
    }

    /// Set time in force to GTC
    pub fn good_til_canceled(mut self) -> Self {
        self.time_in_force = TimeInForce::GoodTilCanceled;
        self
    }

    /// Build the order request
    pub fn build(self) -> OrderRequest {
        OrderRequest {
            account_id: self.account_id,
            action: self.action,
            universal_symbol_id: self.symbol_id,
            order_type: self.order_type,
            time_in_force: self.time_in_force,
            price: self.price,
            stop: self.stop,
            units: self.units,
        }
    }
}
