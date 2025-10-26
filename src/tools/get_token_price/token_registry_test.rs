use crate::tools::get_token_price::token_registry::*;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_token_registry_creation() {
        let registry = TokenRegistry::new();
        
        // 验证代币总数
        assert!(registry.token_count() > 0, "代币注册表应该包含代币");
        println!("代币总数: {}", registry.token_count());
    }

    #[test]
    fn test_find_token_by_symbol() {
        let registry = TokenRegistry::new();
        
        // 测试按符号查找
        let usdc = registry.find_token("USDC");
        assert!(usdc.is_some(), "应该能找到USDC代币");
        
        let usdc_info = usdc.unwrap();
        assert_eq!(usdc_info.symbol, "USDC");
        assert_eq!(usdc_info.category, TokenCategory::Stablecoin);
        
        println!("USDC代币信息: {:?}", usdc_info);
    }

    #[test]
    fn test_find_token_by_address() {
        let registry = TokenRegistry::new();
        
        // 测试按地址查找
        let weth = registry.find_token("0xC02aaA39b223FE8D0A0e5C4F27eAD9083C756Cc2");
        assert!(weth.is_some(), "应该能通过地址找到WETH代币");
        
        let weth_info = weth.unwrap();
        assert_eq!(weth_info.symbol, "WETH");
        assert_eq!(weth_info.category, TokenCategory::Wrapped);
        
        println!("WETH代币信息: {:?}", weth_info);
    }

    #[test]
    fn test_get_tokens_by_category() {
        let registry = TokenRegistry::new();
        
        // 测试获取稳定币
        let stablecoins = registry.get_tokens_by_category(&TokenCategory::Stablecoin);
        assert!(stablecoins.is_some(), "应该有稳定币类别");
        
        let stablecoin_list = stablecoins.unwrap();
        assert!(stablecoin_list.len() >= 3, "应该至少有3个稳定币");
        
        println!("稳定币数量: {}", stablecoin_list.len());
        for token in stablecoin_list {
            println!("  - {}: {}", token.symbol, token.name);
        }
        
        // 测试获取DeFi代币
        let defi_tokens = registry.get_tokens_by_category(&TokenCategory::DeFi);
        assert!(defi_tokens.is_some(), "应该有DeFi代币类别");
        
        let defi_list = defi_tokens.unwrap();
        println!("DeFi代币数量: {}", defi_list.len());
        for token in defi_list {
            println!("  - {}: {}", token.symbol, token.name);
        }
    }

    #[test]
    fn test_get_all_symbols() {
        let registry = TokenRegistry::new();
        
        let symbols = registry.get_all_symbols();
        assert!(!symbols.is_empty(), "应该有代币符号列表");
        
        println!("所有支持的代币符号:");
        for symbol in &symbols {
            println!("  - {}", symbol);
        }
        
        // 验证包含预期的代币
        assert!(symbols.contains(&"USDC".to_string()), "应该包含USDC");
        assert!(symbols.contains(&"WETH".to_string()), "应该包含WETH");
        assert!(symbols.contains(&"WBTC".to_string()), "应该包含WBTC");
    }

    #[test]
    fn test_is_supported() {
        let registry = TokenRegistry::new();
        
        // 测试支持的代币
        assert!(registry.is_supported("USDC"), "应该支持USDC");
        assert!(registry.is_supported("usdc"), "应该支持小写的usdc");
        assert!(registry.is_supported("0xA0b86991c6218b36c1d19D4a2e9Eb0cE3606eB48"), "应该支持USDC地址");
        
        // 测试不支持的代币
        assert!(!registry.is_supported("SOL"), "不应该支持SOL");
        assert!(!registry.is_supported("INVALID"), "不应该支持无效代币");
        
        println!("USDC支持状态: {}", registry.is_supported("USDC"));
        println!("SOL支持状态: {}", registry.is_supported("SOL"));
    }

    #[test]
    fn test_case_insensitive_search() {
        let registry = TokenRegistry::new();
        
        // 测试大小写不敏感
        let usdc_upper = registry.find_token("USDC");
        let usdc_lower = registry.find_token("usdc");
        let usdc_mixed = registry.find_token("UsDc");
        
        assert!(usdc_upper.is_some(), "大写USDC应该能找到");
        assert!(usdc_lower.is_some(), "小写usdc应该能找到");
        assert!(usdc_mixed.is_some(), "混合大小写UsDc应该能找到");
        
        // 验证找到的是同一个代币
        assert_eq!(usdc_upper.unwrap().address, usdc_lower.unwrap().address);
        assert_eq!(usdc_upper.unwrap().address, usdc_mixed.unwrap().address);
        
        println!("大小写不敏感测试通过");
    }
}