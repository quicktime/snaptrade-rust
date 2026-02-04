use snaptrade::SnapTradeClient;

#[tokio::main]
async fn main() {
    let client = SnapTradeClient::new(
        std::env::var("SNAPTRADE_CLIENT_ID").unwrap(),
        std::env::var("SNAPTRADE_SECRET_KEY").unwrap(),
    );
    
    println!("🗑️  Deleting orphaned user...");
    match client.delete_user("hitthebid-e2e-test").await {
        Ok(_) => println!("✅ Deleted hitthebid-e2e-test from SnapTrade"),
        Err(e) => println!("⚠️  {}", e),
    }
}
