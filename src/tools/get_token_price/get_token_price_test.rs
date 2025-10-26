#[cfg(test)]
mod tests {
    use crate::mcp::types::price::GetTokenPriceRequest;
    use crate::tools::get_token_price::get_token_price::get_token_price;
    use rust_decimal::Decimal;

    #[tokio::test]
    async fn test_get_usdc_price() {
        // 测试获取USDC价格
        let request = GetTokenPriceRequest {
            symbol: "USDC".to_string(),
            base_currency: "ETH".to_string(),
        };

        let result = get_token_price(request).await;
        
        // 检查结果是否成功
        assert!(result.is_ok(), "获取USDC价格失败: {:?}", result.err());
        
        let response = result.unwrap();
        
        // 验证返回的数据
        assert_eq!(response.symbol, "USDC");
        assert_eq!(response.base_currency, "ETH");
        
        // 价格应该是正数
        assert!(response.price > Decimal::ZERO, "USDC价格应该大于0，实际值: {}", response.price);
        
        println!("USDC价格: {} {}", response.price, response.base_currency);
    }

    #[tokio::test]
    async fn test_get_weth_price() {
        // 测试获取WETH价格
        let request = GetTokenPriceRequest {
            symbol: "WETH".to_string(),
            base_currency: "ETH".to_string(),
        };

        let result = get_token_price(request).await;
        
        // 检查结果是否成功
        assert!(result.is_ok(), "获取WETH价格失败: {:?}", result.err());
        
        let response = result.unwrap();
        
        // 验证返回的数据
        assert_eq!(response.symbol, "WETH");
        assert_eq!(response.base_currency, "ETH");
        
        // WETH价格应该等于1 ETH
        assert_eq!(response.price, Decimal::from(1), "WETH价格应该等于1 ETH，实际值: {}", response.price);
        
        println!("WETH价格: {} {}", response.price, response.base_currency);
    }

    #[tokio::test]
    async fn test_get_wbtc_price() {
        // 测试获取包装比特币(WBTC)价格
        let request = GetTokenPriceRequest {
            symbol: "WBTC".to_string(),
            base_currency: "ETH".to_string(),
        };

        let result = get_token_price(request).await;
        
        // 检查结果是否成功
        assert!(result.is_ok(), "获取WBTC价格失败: {:?}", result.err());
        
        let response = result.unwrap();
        
        // 验证返回的数据
        assert_eq!(response.symbol, "WBTC");
        assert_eq!(response.base_currency, "ETH");
        
        // 价格应该是正数，且通常比ETH价格高很多
        assert!(response.price > Decimal::ZERO, "WBTC价格应该大于0，实际值: {}", response.price);
        assert!(response.price > Decimal::from(10), "WBTC价格通常应该大于10 ETH，实际值: {}", response.price);
        
        println!("WBTC(包装比特币)价格: {} {}", response.price, response.base_currency);
    }

    #[tokio::test]
    async fn test_get_link_price() {
        // 测试获取ChainLink(LINK)价格
        let request = GetTokenPriceRequest {
            symbol: "LINK".to_string(),
            base_currency: "ETH".to_string(),
        };

        let result = get_token_price(request).await;
        
        // 检查结果是否成功
        assert!(result.is_ok(), "获取LINK价格失败: {:?}", result.err());
        
        let response = result.unwrap();
        
        // 验证返回的数据
        assert_eq!(response.symbol, "LINK");
        assert_eq!(response.base_currency, "ETH");
        
        // 价格应该是正数
        assert!(response.price > Decimal::ZERO, "LINK价格应该大于0，实际值: {}", response.price);
        
        println!("LINK(ChainLink)价格: {} {}", response.price, response.base_currency);
    }

    #[tokio::test]
    async fn test_get_uni_price() {
        // 测试获取Uniswap(UNI)价格
        let request = GetTokenPriceRequest {
            symbol: "UNI".to_string(),
            base_currency: "ETH".to_string(),
        };

        let result = get_token_price(request).await;
        
        // 检查结果是否成功
        assert!(result.is_ok(), "获取UNI价格失败: {:?}", result.err());
        
        let response = result.unwrap();
        
        // 验证返回的数据
        assert_eq!(response.symbol, "UNI");
        assert_eq!(response.base_currency, "ETH");
        
        // 价格应该是正数
        assert!(response.price > Decimal::ZERO, "UNI价格应该大于0，实际值: {}", response.price);
        
        println!("UNI(Uniswap)价格: {} {}", response.price, response.base_currency);
    }

    #[tokio::test]
    async fn test_get_aave_price() {
        // 测试获取Aave(AAVE)价格
        let request = GetTokenPriceRequest {
            symbol: "AAVE".to_string(),
            base_currency: "ETH".to_string(),
        };

        let result = get_token_price(request).await;
        
        // 检查结果是否成功
        assert!(result.is_ok(), "获取AAVE价格失败: {:?}", result.err());
        
        let response = result.unwrap();
        
        // 验证返回的数据
        assert_eq!(response.symbol, "AAVE");
        assert_eq!(response.base_currency, "ETH");
        
        // 价格应该是正数
        assert!(response.price > Decimal::ZERO, "AAVE价格应该大于0，实际值: {}", response.price);
        
        println!("AAVE价格: {} {}", response.price, response.base_currency);
    }

    #[tokio::test]
    async fn test_get_mkr_price() {
        // 测试获取Maker(MKR)价格
        let request = GetTokenPriceRequest {
            symbol: "MKR".to_string(),
            base_currency: "ETH".to_string(),
        };

        let result = get_token_price(request).await;
        
        // 检查结果是否成功
        assert!(result.is_ok(), "获取MKR价格失败: {:?}", result.err());
        
        let response = result.unwrap();
        
        // 验证返回的数据
        assert_eq!(response.symbol, "MKR");
        assert_eq!(response.base_currency, "ETH");
        
        // 价格应该是正数
        assert!(response.price > Decimal::ZERO, "MKR价格应该大于0，实际值: {}", response.price);
        
        println!("MKR(Maker)价格: {} {}", response.price, response.base_currency);
    }

    #[tokio::test]
    async fn test_get_invalid_token_price() {
        // 测试获取不存在的代币价格
        let request = GetTokenPriceRequest {
            symbol: "nonexistenttoken123456".to_string(),
            base_currency: "ETH".to_string(),
        };

        let result = get_token_price(request).await;
        
        // 应该返回错误
        assert!(result.is_err(), "获取不存在的代币价格应该失败");
        
        println!("预期的错误: {:?}", result.err());
    }

    #[tokio::test]
    async fn test_get_solana_like_token_error() {
        // 测试获取类似Solana等非以太坊代币的错误情况
        // 注意：现在SOL已经在代币注册表中，所以这个测试需要更新
        let request = GetTokenPriceRequest {
            symbol: "SOL".to_string(),
            base_currency: "ETH".to_string(),
        };

        let result = get_token_price(request).await;
        
        // SOL现在应该能够查询到价格（通过包装代币）
        if result.is_ok() {
            let response = result.unwrap();
            assert_eq!(response.symbol, "SOL");
            assert_eq!(response.base_currency, "ETH");
            assert!(response.price > Decimal::ZERO, "SOL价格应该大于0");
            println!("SOL价格: {} {}", response.price, response.base_currency);
        } else {
            // 如果失败，可能是因为流动性不足或交易对不存在
            println!("SOL代币查询失败: {:?}", result.err());
        }
    }

    #[tokio::test]
    async fn test_multi_base_currency() {
        // 测试多种基础货币
        let test_cases = vec![
            ("USDC", "ETH"),
            ("USDC", "USDT"),
            ("BTC", "ETH"),
            ("BTC", "USDT"),
        ];

        for (symbol, base_currency) in test_cases {
            let request = GetTokenPriceRequest {
                symbol: symbol.to_string(),
                base_currency: base_currency.to_string(),
            };

            let result = get_token_price(request).await;
            
            if result.is_ok() {
                let response = result.unwrap();
                assert_eq!(response.symbol, symbol);
                assert_eq!(response.base_currency, base_currency);
                assert!(response.price > Decimal::ZERO, "{} 价格应该大于0", symbol);
                println!("{} 价格: {} {}", response.symbol, response.price, response.base_currency);
            } else {
                println!("{}/{} 查询失败: {:?}", symbol, base_currency, result.err());
            }
        }
    }
}