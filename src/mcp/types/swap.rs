use serde::{Deserialize, Serialize};
use rust_decimal::Decimal;

/// 代币交换的请求参数
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SwapTokensRequest {
    /// 输入代币地址 (from_token)
    pub from_token: String,
    /// 输出代币地址 (to_token)
    pub to_token: String,
    /// 输入数量
    pub amount: Decimal,
    /// 滑点容忍度 (百分比，例如 0.5 表示 0.5%)
    pub slippage_tolerance: Decimal,
    /// 钱包地址
    pub wallet_address: String,
}

/// 代币交换的响应数据
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SwapTokensResponse {
    /// 预期输出数量
    pub estimated_output: Decimal,
    /// 最小输出数量（考虑滑点）
    pub minimum_output: Decimal,
    /// 预估 Gas 费用
    pub estimated_gas: u64,
    /// Gas 价格 (wei)
    pub gas_price: u64,
    /// 交易是否可执行
    pub executable: bool,
    /// 使用的交易所协议 (V2 或 V3)
    pub protocol: String,
    /// 错误信息（如果有）
    pub error: Option<String>,
}