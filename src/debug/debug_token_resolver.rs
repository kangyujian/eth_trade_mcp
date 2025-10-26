use eth_trade_mcp::tools::get_token_price::address_resolver::TokenAddressResolver;

fn main() {
    let resolver = TokenAddressResolver::new();
    
    println!("Testing token resolution:");
    
    // 测试USDC
    match resolver.resolve_token_address("USDC") {
        Ok(address) => println!("USDC resolved to: {:?}", address),
        Err(e) => println!("USDC resolution failed: {}", e),
    }
    
    // 测试ETH
    match resolver.resolve_token_address("ETH") {
        Ok(address) => println!("ETH resolved to: {:?}", address),
        Err(e) => println!("ETH resolution failed: {}", e),
    }
    
    // 测试小写usdc
    match resolver.resolve_token_address("usdc") {
        Ok(address) => println!("usdc resolved to: {:?}", address),
        Err(e) => println!("usdc resolution failed: {}", e),
    }
}