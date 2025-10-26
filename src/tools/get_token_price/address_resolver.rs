use anyhow::{anyhow, Result};
use ethers::prelude::Address;
use crate::tools::get_token_price::token_registry::TokenRegistry;

/// 代币地址解析器
pub struct TokenAddressResolver {
    registry: TokenRegistry,
}

impl TokenAddressResolver {
    /// 创建新的地址解析器实例
    pub fn new() -> Self {
        Self {
            registry: TokenRegistry::new(),
        }
    }
    
    /// 解析代币标识符为地址
    /// 
    /// # 参数
    /// * `identifier` - 代币符号或地址
    /// 
    /// # 返回
    /// * `Result<Address>` - 解析后的代币地址
    /// 
    /// # 功能说明
    /// - 支持直接地址格式（0x开头，42字符长度）
    /// - 支持代币符号查找（如USDC、USDT等）
    /// - 自动转换大小写进行匹配
    pub fn resolve_token_address(&self, identifier: &str) -> Result<Address> {
        // 如果是地址格式，直接解析
        if identifier.starts_with("0x") && identifier.len() == 42 {
            return identifier.parse::<Address>()
                .map_err(|_| anyhow!("无效的代币地址格式: {}", identifier));
        }
        
        // 从注册表查找
        if let Some(token) = self.registry.find_token(identifier) {
            return token.address.parse::<Address>()
                .map_err(|_| anyhow!("注册表中的地址格式错误: {}", token.address));
        }
        
        Err(anyhow!("不支持的代币标识符: {}。请使用代币符号(如USDC)或完整地址", identifier))
    }
}