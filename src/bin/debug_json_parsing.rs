use eth_trade_mcp::mcp::types::swap::SwapTokensRequest;
use serde_json::Value;

fn main() {
    println!("Testing JSON parsing like the server does:");
    
    // 模拟测试脚本发送的JSON数据（作为serde_json::Value）
    let json_value = serde_json::json!({
        "from_token": "ETH",
        "to_token": "USDC",
        "amount": 0.1,
        "slippage_tolerance": 0.5,
        "wallet_address": "0xd8dA6BF26964aF9D7eEd9e03E53415D37aA96045"
    });
    
    println!("JSON Value: {}", json_value);
    
    // 尝试像服务器一样解析
    match serde_json::from_value::<SwapTokensRequest>(json_value) {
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
    
    // 测试另一种可能的JSON格式
    println!("\nTesting with string values:");
    let json_value2 = serde_json::json!({
        "from_token": "ETH",
        "to_token": "USDC", 
        "amount": "0.1",
        "slippage_tolerance": "0.5",
        "wallet_address": "0xd8dA6BF26964aF9D7eEd9e03E53415D37aA96045"
    });
    
    println!("JSON Value 2: {}", json_value2);
    
    match serde_json::from_value::<SwapTokensRequest>(json_value2) {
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
}