use serde::{Deserialize, Serialize};
use rust_decimal::Decimal;

/// 获取代币价格的请求参数
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GetTokenPriceRequest {
    /// 代币符号
    pub symbol: String,
    /// 基础货币（可选，默认为"ETH"）
    #[serde(default = "default_base_currency")]
    pub base_currency: String,
}

/// 默认基础货币为ETH
fn default_base_currency() -> String {
    "ETH".to_string()
}

/// 获取代币价格的响应数据
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GetTokenPriceResponse {
    /// 代币符号
    pub symbol: String,
    /// 价格（相对于基础货币）
    pub price: Decimal,
    /// 基础货币
    pub base_currency: String,
}