use crate::mcp::types::price::{GetTokenPriceRequest, GetTokenPriceResponse};
use anyhow::Result;

use crate::tools::get_token_price::price_oracle::UniswapV2PriceOracle;

/// 获取代币价格（从Uniswap V2池获取）
///
/// # 参数
/// * `request` - 获取代币价格的请求参数，支持代币符号或地址，以及基础货币
///
/// # 返回
/// * `Result<GetTokenPriceResponse>` - 代币价格响应，价格相对于指定的基础货币
///
/// # 功能说明
/// - 支持使用代币符号（如"USDC"）或完整地址作为输入
/// - 支持多种基础货币：ETH、USDT、USDC等
/// - 自动从Uniswap V2 Factory合约获取交易对地址
/// - 计算代币相对于指定基础货币的价格
/// - 支持的代币包括：BTC、ETH、SOL、DOGE、USDC、USDT、DAI等
pub async fn get_token_price(request: GetTokenPriceRequest) -> Result<GetTokenPriceResponse> {
    // 创建价格查询器
    let oracle = UniswapV2PriceOracle::new().await?;
    
    // 解析代币地址
    let token_address = oracle.resolver.resolve_token_address(&request.symbol)?;
    
    // 根据基础货币计算价格
    let price = oracle.calculate_price_against_base(token_address, &request.base_currency).await?;
    
    Ok(GetTokenPriceResponse {
        symbol: request.symbol,
        price,
        base_currency: request.base_currency,
    })
}