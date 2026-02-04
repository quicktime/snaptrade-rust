# snaptrade

Lightweight Rust client for the [SnapTrade API](https://snaptrade.com/).

## Usage

```rust
use snaptrade::{SnapTradeClient, trading::OrderBuilder};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Initialize client
    let client = SnapTradeClient::new("your_client_id", "your_consumer_key");

    // Check API status
    let status = client.status().await?;
    println!("API online: {:?}", status.online);

    // Register a user
    let user = client.register_user("user123").await?;
    println!("User secret: {}", user.user_secret);

    // Get login URL for user to connect brokerage
    let login = client.login_user(&user.user_id, &user.user_secret, None).await?;
    println!("Redirect user to: {}", login.redirect_uri);

    // List accounts (after user connects brokerage)
    let accounts = client.list_accounts(&user.user_id, &user.user_secret).await?;
    for account in &accounts {
        println!("Account: {}", account.display_name());
    }

    // Get positions
    if let Some(account) = accounts.first() {
        let positions = client.get_positions(
            &user.user_id, 
            &user.user_secret, 
            &account.id
        ).await?;
        
        for pos in positions {
            println!("{:?}: {} units", pos.symbol, pos.units.unwrap_or(0.0));
        }
    }

    // Place a limit order
    let order = OrderBuilder::buy("account_id", "symbol_id", 10.0)
        .limit(150.00)
        .good_til_canceled()
        .build();

    let impact = client.preview_order(&user.user_id, &user.user_secret, &order).await?;
    println!("Estimated commission: {:?}", impact.trade_impacts);

    Ok(())
}
```

## Supported Endpoints

| Category | Endpoints |
|----------|-----------|
| **Auth** | `register_user`, `delete_user`, `login_user` |
| **Accounts** | `list_accounts`, `get_balances`, `get_positions`, `get_orders` |
| **Trading** | `preview_order`, `place_order`, `cancel_order`, `get_quote` |
| **Reference** | `list_brokerages`, `search_symbols` |

## License

MIT
