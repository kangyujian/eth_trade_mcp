use eth_trade_mcp::mcp::types::swap::SwapTokensRequest;
use eth_trade_mcp::tools::get_token_price::address_resolver::TokenAddressResolver;
use rust_decimal::Decimal;
use std::str::FromStr;
use ethers::prelude::Address;
use anyhow::{anyhow, Result};

const WETH_ADDRESS: &str = "0xC02aaA39b223FE8D0A0e5C4F27eAD9083C756Cc2";

/// 标准化代币地址，将 ETH 转换为 WETH，支持代币符号解析
fn normalize_token_addresses(request: &SwapTokensRequest) -> Result<(Address, Address)> {
    let resolver = TokenAddressResolver::new();
    
    println!("Normalizing addresses for request:");
    println!("  from_token: {}", request.from_token);
    println!("  to_token: {}", request.to_token);
    
    // 解析from_token地址
    let from_address = if request.from_token.to_lowercase() == "eth" {
        println!("  from_token is ETH, converting to WETH");
        WETH_ADDRESS.parse::<Address>()?
    } else if request.from_token.starts_with("0x") && request.from_token.len() == 42 {
        println!("  from_token is address format, parsing directly");
        request.from_token.parse::<Address>()?
    } else {
        println!("  from_token is symbol, using resolver");
        resolver.resolve_token_address(&request.from_token)?
    };

    // 解析to_token地址
    let to_address = if request.to_token.to_lowercase() == "eth" {
        println!("  to_token is ETH, converting to WETH");
        WETH_ADDRESS.parse::<Address>()?
    } else if request.to_token.starts_with("0x") && request.to_token.len() == 42 {
        println!("  to_token is address format, parsing directly");
        request.to_token.parse::<Address>()?
    } else {
        println!("  to_token is symbol, using resolver");
        resolver.resolve_token_address(&request.to_token)?
    };

    println!("  Normalized addresses:");
    println!("    from_address: {:?}", from_address);
    println!("    to_address: {:?}", to_address);

    Ok((from_address, to_address))
}

fn main() {
    println!("Testing normalize_token_addresses function:");
    
    // 创建测试请求
    let request = SwapTokensRequest {
        from_token: "ETH".to_string(),
        to_token: "USDC".to_string(),
        amount: Decimal::from_str("0.1").unwrap(),
        slippage_tolerance: Decimal::from_str("0.5").unwrap(),
        wallet_address: "0xd8dA6BF26964aF9D7eEd9e03E53415D37aA96045".to_string(),
    };
    
    match normalize_token_addresses(&request) {
        Ok((from_addr, to_addr)) => {
            println!("✅ Address normalization successful:");
            println!("  From: {} -> {:?}", request.from_token, from_addr);
            println!("  To: {} -> {:?}", request.to_token, to_addr);
        },
        Err(e) => {
            println!("❌ Address normalization failed: {}", e);
        }
    }
}