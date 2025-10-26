use eth_trade_mcp::mcp::types::swap::SwapTokensRequest;
use eth_trade_mcp::tools::swap::swap_tokens::swap_tokens;
use rust_decimal::Decimal;
use std::str::FromStr;

#[tokio::main]
async fn main() {
    println!("Testing full swap_tokens flow:");
    
    // 创建测试请求
    let request = SwapTokensRequest {
        from_token: "ETH".to_string(),
        to_token: "USDC".to_string(),
        amount: Decimal::from_str("0.1").unwrap(),
        slippage_tolerance: Decimal::from_str("0.5").unwrap(),
        wallet_address: "0xd8dA6BF26964aF9D7eEd9e03E53415D37aA96045".to_string(),
    };
    
    println!("Request:");
    println!("  from_token: {}", request.from_token);
    println!("  to_token: {}", request.to_token);
    println!("  amount: {}", request.amount);
    println!("  slippage_tolerance: {}", request.slippage_tolerance);
    println!("  wallet_address: {}", request.wallet_address);
    
    println!("\nCalling swap_tokens...");
    
    match swap_tokens(request).await {
        Ok(response) => {
            println!("✅ swap_tokens successful:");
            println!("  estimated_output: {}", response.estimated_output);
            println!("  minimum_output: {}", response.minimum_output);
            println!("  estimated_gas: {}", response.estimated_gas);
            println!("  gas_price: {}", response.gas_price);
            println!("  executable: {}", response.executable);
            println!("  protocol: {}", response.protocol);
            if let Some(error) = response.error {
                println!("  error: {}", error);
            }
        },
        Err(e) => {
            println!("❌ swap_tokens failed: {}", e);
            println!("Error details: {:?}", e);
        }
    }
}