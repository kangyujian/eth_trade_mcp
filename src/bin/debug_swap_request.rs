use eth_trade_mcp::mcp::types::swap::SwapTokensRequest;
use rust_decimal::Decimal;
use std::str::FromStr;

fn main() {
    println!("Testing SwapTokensRequest JSON parsing:");
    
    // 模拟测试脚本发送的JSON数据
    let json_data = r#"{
        "from_token": "ETH",
        "to_token": "USDC",
        "amount": 0.1,
        "slippage_tolerance": 0.5,
        "wallet_address": "0xd8dA6BF26964aF9D7eEd9e03E53415D37aA96045"
    }"#;
    
    println!("JSON data: {}", json_data);
    
    // 尝试解析JSON
    match serde_json::from_str::<SwapTokensRequest>(json_data) {
        Ok(request) => {
            println!("✅ JSON parsing successful:");
            println!("  from_token: {}", request.from_token);
            println!("  to_token: {}", request.to_token);
            println!("  amount: {}", request.amount);
            println!("  slippage_tolerance: {}", request.slippage_tolerance);
            println!("  wallet_address: {}", request.wallet_address);
        },
        Err(e) => {
            println!("❌ JSON parsing failed: {}", e);
        }
    }
    
    // 测试手动创建请求
    println!("\nTesting manual request creation:");
    let request = SwapTokensRequest {
        from_token: "ETH".to_string(),
        to_token: "USDC".to_string(),
        amount: Decimal::from_str("0.1").unwrap(),
        slippage_tolerance: Decimal::from_str("0.5").unwrap(),
        wallet_address: "0xd8dA6BF26964aF9D7eEd9e03E53415D37aA96045".to_string(),
    };
    
    println!("✅ Manual request created successfully:");
    println!("  from_token: {}", request.from_token);
    println!("  to_token: {}", request.to_token);
    println!("  amount: {}", request.amount);
    println!("  slippage_tolerance: {}", request.slippage_tolerance);
    println!("  wallet_address: {}", request.wallet_address);
}