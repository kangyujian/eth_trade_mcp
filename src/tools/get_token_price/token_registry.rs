use std::collections::HashMap;

/// 代币类别枚举
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum TokenCategory {
    Stablecoin,  // 稳定币
    Wrapped,     // 包装代币
    DeFi,        // DeFi协议代币
    Exchange,    // 交易所代币
    Governance,  // 治理代币
    Layer1,      // 一层区块链代币
    Meme,        // 模因币
}

/// 代币信息结构体
#[derive(Debug, Clone)]
pub struct TokenInfo {
    pub address: &'static str,
    pub symbol: &'static str,
    pub name: &'static str,
    pub category: TokenCategory,
}

impl TokenInfo {
    /// 创建新的代币信息实例
    /// 
    /// # 参数
    /// * `address` - 代币合约地址
    /// * `symbol` - 代币符号
    /// * `name` - 代币名称
    /// * `category` - 代币类别
    pub const fn new(
        address: &'static str, 
        symbol: &'static str, 
        name: &'static str,
        category: TokenCategory
    ) -> Self {
        Self { address, symbol, name, category }
    }
}

/// 常用代币注册表
pub struct TokenRegistry {
    tokens: HashMap<String, TokenInfo>,
    tokens_by_category: HashMap<TokenCategory, Vec<TokenInfo>>,
}

impl TokenRegistry {
    /// 创建包含常用代币的注册表
    pub fn new() -> Self {
        let tokens_data = Self::get_predefined_tokens();
        let mut tokens = HashMap::new();
        let mut tokens_by_category: HashMap<TokenCategory, Vec<TokenInfo>> = HashMap::new();
        
        // 注册所有代币
        for token in tokens_data {
            // 按符号和地址注册
            tokens.insert(token.symbol.to_uppercase(), token.clone());
            tokens.insert(token.address.to_lowercase(), token.clone());
            
            // 按类别分组
            tokens_by_category
                .entry(token.category.clone())
                .or_insert_with(Vec::new)
                .push(token);
        }
        
        Self { tokens, tokens_by_category }
    }
    
    /// 获取预定义的代币列表
    /// 
    /// # 返回
    /// * `Vec<TokenInfo>` - 预定义的代币信息列表
    fn get_predefined_tokens() -> Vec<TokenInfo> {
        vec![
            // 稳定币类别
            TokenInfo::new(
                "0xA0b86991c6218b36c1d19D4a2e9Eb0cE3606eB48", 
                "USDC", 
                "USD Coin",
                TokenCategory::Stablecoin
            ),
            TokenInfo::new(
                "0xdAC17F958D2ee523a2206206994597C13D831ec7", 
                "USDT", 
                "Tether USD",
                TokenCategory::Stablecoin
            ),
            TokenInfo::new(
                "0x6B175474E89094C44Da98b954EedeAC495271d0F", 
                "DAI", 
                "Dai Stablecoin",
                TokenCategory::Stablecoin
            ),
            
            // 包装代币类别
            TokenInfo::new(
                "0xC02aaA39b223FE8D0A0e5C4F27eAD9083C756Cc2", 
                "WETH", 
                "Wrapped Ether",
                TokenCategory::Wrapped
            ),
            TokenInfo::new(
                "0x2260FAC5E5542a773Aa44fBCfeDf7C193bc2C599", 
                "WBTC", 
                "Wrapped BTC",
                TokenCategory::Wrapped
            ),
            
            // 一层区块链代币
            TokenInfo::new(
                "0x0000000000000000000000000000000000000000", 
                "ETH", 
                "Ethereum",
                TokenCategory::Layer1
            ),
            TokenInfo::new(
                "0x0000000000000000000000000000000000000001", 
                "BTC", 
                "Bitcoin",
                TokenCategory::Layer1
            ),
            
            // 模因币类别
            TokenInfo::new(
                "0x8aa9381b2544b48c26f3b850f6e07e2c5161eb3e", 
                "DOGE", 
                "Dogecoin",
                TokenCategory::Meme
            ),
            
            // DeFi协议代币
            TokenInfo::new(
                "0x514910771AF9Ca656af840dff83E8264EcF986CA", 
                "LINK", 
                "ChainLink Token",
                TokenCategory::DeFi
            ),
            TokenInfo::new(
                "0x7Fc66500c84A76Ad7e9c93437bFc5Ac33E2DDaE9", 
                "AAVE", 
                "Aave Token",
                TokenCategory::DeFi
            ),
            TokenInfo::new(
                "0xc00e94Cb662C3520282E6f5717214004A7f26888", 
                "COMP", 
                "Compound",
                TokenCategory::DeFi
            ),
            
            // 交易所代币
            TokenInfo::new(
                "0x1f9840a85d5aF5bf1D1762F925BDADdC4201F984", 
                "UNI", 
                "Uniswap",
                TokenCategory::Exchange
            ),
            
            // 治理代币
            TokenInfo::new(
                "0x9f8F72aA9304c8B593d555F12eF6589cC3A579A2", 
                "MKR", 
                "Maker",
                TokenCategory::Governance
            ),
        ]
    }
    
    /// 根据符号或地址查找代币
    /// 
    /// # 参数
    /// * `identifier` - 代币符号或地址
    /// 
    /// # 返回
    /// * `Option<&TokenInfo>` - 找到的代币信息，如果未找到则返回None
    pub fn find_token(&self, identifier: &str) -> Option<&TokenInfo> {
        // 先尝试按符号查找
        if let Some(token) = self.tokens.get(&identifier.to_uppercase()) {
            return Some(token);
        }
        
        // 再尝试按地址查找
        self.tokens.get(&identifier.to_lowercase())
    }
    
    /// 获取指定类别的所有代币
    /// 
    /// # 参数
    /// * `category` - 代币类别
    /// 
    /// # 返回
    /// * `Option<&Vec<TokenInfo>>` - 该类别的代币列表
    pub fn get_tokens_by_category(&self, category: &TokenCategory) -> Option<&Vec<TokenInfo>> {
        self.tokens_by_category.get(category)
    }
    
    /// 获取所有支持的代币符号
    /// 
    /// # 返回
    /// * `Vec<String>` - 所有代币符号的列表
    pub fn get_all_symbols(&self) -> Vec<String> {
        self.tokens_by_category
            .values()
            .flatten()
            .map(|token| token.symbol.to_string())
            .collect()
    }
    
    /// 检查是否支持指定的代币
    /// 
    /// # 参数
    /// * `identifier` - 代币符号或地址
    /// 
    /// # 返回
    /// * `bool` - 是否支持该代币
    pub fn is_supported(&self, identifier: &str) -> bool {
        self.find_token(identifier).is_some()
    }
    
    /// 获取代币总数
    /// 
    /// # 返回
    /// * `usize` - 支持的代币总数
    pub fn token_count(&self) -> usize {
        self.tokens_by_category.values().map(|v| v.len()).sum()
    }
}