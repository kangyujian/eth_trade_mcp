use serde::{Deserialize, Serialize};
use rust_decimal::Decimal;

/// 获取余额的请求参数
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GetBalanceRequest {
    /// 钱包地址
    pub address: String,
    /// 可选的代币合约地址，如果为空则查询ETH余额
    pub token_address: Option<String>,
}

/// 获取余额的响应数据
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GetBalanceResponse {
    /// 钱包地址
    pub address: String,
    /// 代币合约地址，ETH为None
    pub token_address: Option<String>,
    /// 代币符号
    pub symbol: String,
    /// 余额
    pub balance: Decimal,
    /// 代币精度
    pub decimals: u8,
}