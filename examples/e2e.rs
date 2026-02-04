use postgrest::Postgrest;
use serde::{Deserialize, Serialize};
use snaptrade::SnapTradeClient;

const TEST_USER_ID: &str = "hitthebid-e2e-test";

#[derive(Debug, Serialize, Deserialize)]
struct SnapTradeUser {
    id: Option<String>,  // UUID in Supabase
    user_id: Option<String>,  // Supabase auth user ID
    snaptrade_user_id: String,
    snaptrade_user_secret_encrypted: String,
    created_at: Option<String>,
    updated_at: Option<String>,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Initialize clients
    let supabase_url = std::env::var("SUPABASE_URL").expect("SUPABASE_URL not set");
    let supabase_key = std::env::var("SUPABASE_ANON_KEY").expect("SUPABASE_ANON_KEY not set");
    
    let db = Postgrest::new(format!("{}rest/v1", supabase_url))
        .insert_header("apikey", &supabase_key)
        .insert_header("Authorization", format!("Bearer {}", supabase_key));

    let snaptrade = SnapTradeClient::new(
        std::env::var("SNAPTRADE_CLIENT_ID").expect("SNAPTRADE_CLIENT_ID not set"),
        std::env::var("SNAPTRADE_SECRET_KEY").expect("SNAPTRADE_SECRET_KEY not set"),
    );

    println!("🔗 Checking SnapTrade API...");
    let status = snaptrade.status().await?;
    println!("✅ SnapTrade online: v{}", status.version.unwrap_or(0));

    // Try to get existing user from Supabase
    println!("\n📦 Checking Supabase for existing user...");
    let resp = db
        .from("snaptrade_users")
        .select("*")
        .eq("snaptrade_user_id", TEST_USER_ID)
        .execute()
        .await?;
    
    let body = resp.text().await?;
    let users: Vec<SnapTradeUser> = serde_json::from_str(&body).unwrap_or_default();
    
    let user = if let Some(existing) = users.into_iter().next() {
        println!("✅ Found existing user: {}", existing.snaptrade_user_id);
        existing
    } else {
        println!("📝 Registering new user with SnapTrade...");
        let reg = snaptrade.register_user(TEST_USER_ID).await?;
        
        println!("💾 Saving to Supabase...");
        let insert_body = serde_json::json!({
            "user_id": TEST_USER_ID,  // Using snaptrade user_id as placeholder for auth user
            "snaptrade_user_id": reg.user_id,
            "snaptrade_user_secret_encrypted": reg.user_secret,
        });
        
        let ins_resp = db
            .from("snaptrade_users")
            .insert(insert_body.to_string())
            .execute()
            .await?;
        
        let ins_text = ins_resp.text().await?;
        if ins_text.contains("error") || ins_text.contains("code") {
            println!("   ⚠️ Insert issue: {}", ins_text);
        } else {
            println!("   ✅ Saved to Supabase");
        }
        
        SnapTradeUser {
            id: None,
            user_id: None,
            snaptrade_user_id: reg.user_id,
            snaptrade_user_secret_encrypted: reg.user_secret,
            created_at: None,
            updated_at: None,
        }
    };

    // Check for brokerage connections
    println!("\n🔐 Checking brokerage connections...");
    let connections = snaptrade
        .list_connections(&user.snaptrade_user_id, &user.snaptrade_user_secret_encrypted)
        .await?;

    if connections.is_empty() {
        println!("⚠️  No brokerage connections found.");
        println!("\n🔗 Get a login link to connect a brokerage:");
        let link = snaptrade
            .login_user(&user.snaptrade_user_id, &user.snaptrade_user_secret_encrypted, None)
            .await?;
        println!("   {}", link.redirect_uri);
    } else {
        println!("✅ Found {} connection(s)", connections.len());
        
        for conn in &connections {
            println!("   - {} ({})", 
                conn.brokerage.as_ref().and_then(|b| b.name.as_deref()).unwrap_or("?"),
&conn.id
            );
        }
        
        // List accounts
        println!("\n📊 Fetching accounts...");
        let accounts = snaptrade
            .list_accounts(&user.snaptrade_user_id, &user.snaptrade_user_secret_encrypted)
            .await?;
        
        for account in &accounts {
            println!("\n   Account: {} ({})", 
                account.name.as_deref().unwrap_or("?"),
                account.number.as_deref().unwrap_or("?"));
            
            let id = &account.id;
            
            // Get positions
            match snaptrade
                .get_positions(&user.snaptrade_user_id, &user.snaptrade_user_secret_encrypted, id)
                .await 
            {
                Ok(positions) => {
                    if positions.is_empty() {
                        println!("      No positions");
                    } else {
                        println!("      Positions ({}):", positions.len());
                        for pos in positions.iter().take(10) {
                            let symbol = pos.symbol.as_ref()
                                .and_then(|s| s.symbol.as_ref())
                                .map(|s| s.as_str())
                                .unwrap_or("?");
                            let units = pos.units.unwrap_or(0.0);
                            let price = pos.price.unwrap_or(0.0);
                            println!("         {} × {} @ ${:.2}", symbol, units, price);
                        }
                    }
                }
                Err(e) => println!("      Positions error: {}", e),
            }
            
            // Get balances
            match snaptrade
                .get_balances(&user.snaptrade_user_id, &user.snaptrade_user_secret_encrypted, id)
                .await
            {
                Ok(balances) => {
                    if !balances.is_empty() {
                        println!("      Balances:");
                        for bal in &balances {
                            let currency = bal.currency.as_ref()
                                .and_then(|c| c.code.as_ref())
                                .map(|c| c.as_str())
                                .unwrap_or("?");
                            let cash = bal.cash.unwrap_or(0.0);
                            println!("         {} {:.2}", currency, cash);
                        }
                    }
                }
                Err(e) => println!("      Balances error: {}", e),
            }
        }
    }

    println!("\n🎉 E2E test complete!");
    Ok(())
}
