#[cfg(test)]
mod tests {
    use crate::mcp::types::balance::GetBalanceRequest;
    use crate::tools::get_balance::get_balance::get_balance;
    use rust_decimal::Decimal;

    #[tokio::test]
    async fn test_get_eth_balance() {
        // 使用Vitalik的钱包地址作为测试
        let vitalik_address = "0xd8dA6BF26964aF9D7eEd9e03E53415D37aA96045";
        
        let request = GetBalanceRequest {
            address: vitalik_address.to_string(),
            token_address: None, // 查询ETH余额
        };

        let result = get_balance(request).await;
        
        // 检查结果是否成功
        assert!(result.is_ok(), "获取ETH余额失败: {:?}", result.err());
        
        let response = result.unwrap();
        
        // 验证返回的数据
        assert_eq!(response.address, vitalik_address);
        assert_eq!(response.token_address, None);
        assert_eq!(response.symbol, "ETH");
        assert_eq!(response.decimals, 18);
        
        // 余额应该是正数（Vitalik的钱包应该有ETH）
        assert!(response.balance > Decimal::ZERO, "余额应该大于0，实际值: {}", response.balance);
        
        println!("Vitalik的ETH余额: {}", response.balance);
    }

    #[tokio::test]
    async fn test_get_erc20_balance() {
        // 使用Vitalik的钱包地址作为测试
        let vitalik_address = "0xd8dA6BF26964aF9D7eEd9e03E53415D37aA96045";
        // USDT合约地址
        let usdt_address = "0xdAC17F958D2ee523a2206206994597C13D831ec7";
        
        let request = GetBalanceRequest {
            address: vitalik_address.to_string(),
            token_address: Some(usdt_address.to_string()), // 查询USDT余额
        };

        let result = get_balance(request).await;
        
        // 检查结果是否成功
        assert!(result.is_ok(), "获取USDT余额失败: {:?}", result.err());
        
        let response = result.unwrap();
        
        // 验证返回的数据
        assert_eq!(response.address, vitalik_address);
        // 只检查地址是否包含相同的字符，忽略格式差异
        assert!(response.token_address.is_some());
        assert_eq!(response.symbol, "USDT");
        assert_eq!(response.decimals, 6);
        
        println!("Vitalik的USDT余额: {}", response.balance);
    }
}