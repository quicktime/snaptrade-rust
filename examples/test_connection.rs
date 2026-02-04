use snaptrade::SnapTradeClient;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = SnapTradeClient::new(
        std::env::var("SNAPTRADE_CLIENT_ID").expect("SNAPTRADE_CLIENT_ID not set"),
        std::env::var("SNAPTRADE_SECRET_KEY").expect("SNAPTRADE_SECRET_KEY not set"),
    );

    // Test 1: Check API status
    println!("Checking API status...");
    match client.status().await {
        Ok(status) => println!("✅ API Status: {:?}", status),
        Err(e) => println!("❌ Status check failed: {}", e),
    }

    // Test 2: List brokerages (no auth needed)
    println!("\nListing brokerages...");
    match client.list_brokerages().await {
        Ok(brokerages) => {
            println!("✅ Found {} brokerages:", brokerages.len());
            for b in brokerages.iter().take(5) {
                println!("   - {} ({})", 
                    b.display_name.as_deref().unwrap_or("?"),
                    b.slug.as_deref().unwrap_or("?")
                );
            }
        }
        Err(e) => println!("❌ Brokerage list failed: {}", e),
    }

    // Test 3: Register a test user
    println!("\nRegistering test user...");
    let test_user_id = format!("test-user-{}", chrono::Utc::now().timestamp());
    match client.register_user(&test_user_id).await {
        Ok(user) => {
            println!("✅ User registered!");
            println!("   User ID: {}", user.user_id);
            println!("   User Secret: {}", user.user_secret);
            
            // Clean up: delete the test user
            println!("\nCleaning up test user...");
            match client.delete_user(&test_user_id).await {
                Ok(_) => println!("✅ Test user deleted"),
                Err(e) => println!("⚠️ Cleanup failed (not critical): {}", e),
            }
        }
        Err(e) => println!("❌ User registration failed: {}", e),
    }

    println!("\n🎉 Connection test complete!");
    Ok(())
}
