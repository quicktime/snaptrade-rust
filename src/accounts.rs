// Account-related helpers and extensions
// Main functionality is in client.rs

use crate::models::Account;

impl Account {
    /// Check if this is a margin account
    pub fn is_margin(&self) -> bool {
        self.name
            .as_ref()
            .map(|n| n.to_lowercase().contains("margin"))
            .unwrap_or(false)
    }

    /// Get display name (name or number as fallback)
    pub fn display_name(&self) -> String {
        self.name
            .clone()
            .or_else(|| self.number.clone())
            .unwrap_or_else(|| self.id.clone())
    }
}
