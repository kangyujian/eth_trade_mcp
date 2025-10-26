use crate::mcp::types::swap::SwapTokensRequest;
use anyhow::{anyhow, Result};
use ethers::prelude::*;
use rust_decimal::Decimal;
use std::str::FromStr;
use std::sync::Arc;

use super::constants::{WETH_ADDRESS, ERC20_ABI};

/// 标准化代币地址，将 ETH 转换为 WETH
///
/// # 参数
/// * `request` - 交换请求
///
/// # 返回
/// * `Result<(Address, Address)>` - 标准化后的代币地址对
pub fn normalize_token_addresses(request: &SwapTokensRequest) -> Result<(Address, Address)> {
    let from_address = if request.from_token.to_lowercase() == "eth" {
        WETH_ADDRESS.parse::<Address>()?
    } else {
        request.from_token.parse::<Address>()?
    };

    let to_address = if request.to_token.to_lowercase() == "eth" {
        WETH_ADDRESS.parse::<Address>()?
    } else {
        request.to_token.parse::<Address>()?
    };

    Ok((from_address, to_address))
}

/// 获取代币金额的 wei 表示
///
/// # 参数
/// * `client` - 以太坊客户端
/// * `token_address` - 代币地址
/// * `amount` - 代币数量
///
/// # 返回
/// * `Result<(U256, u8)>` - wei 金额和代币精度
pub async fn get_token_amount_in_wei(
    client: &Arc<Provider<Http>>,
    token_address: &Address,
    amount: &Decimal,
) -> Result<(U256, u8)> {
    let decimals = get_token_decimals(client, token_address).await?;
    let amount_wei = decimal_to_wei(amount, decimals)?;
    Ok((amount_wei, decimals))
}

/// 获取代币精度
///
/// # 参数
/// * `client` - 以太坊客户端
/// * `token_address` - 代币地址
///
/// # 返回
/// * `Result<u8>` - 代币精度
pub async fn get_token_decimals(
    client: &Arc<Provider<Http>>,
    token_address: &Address,
) -> Result<u8> {
    // 如果是 WETH，直接返回 18
    if *token_address == WETH_ADDRESS.parse::<Address>()? {
        return Ok(18);
    }

    let contract = Contract::new(
        *token_address,
        serde_json::from_str::<ethers::abi::Abi>(ERC20_ABI)?,
        client.clone(),
    );

    let decimals: u8 = contract
        .method("decimals", ())?
        .call()
        .await
        .map_err(|e| anyhow!("Failed to get token decimals: {}", e))?;

    Ok(decimals)
}

/// 将 Decimal 转换为 wei (U256)
///
/// # 参数
/// * `amount` - Decimal 金额
/// * `decimals` - 代币精度
///
/// # 返回
/// * `Result<U256>` - wei 金额
pub fn decimal_to_wei(amount: &Decimal, decimals: u8) -> Result<U256> {
    let multiplier = Decimal::from(10u64.pow(decimals as u32));
    let wei_amount = amount * multiplier;
    let wei_str = wei_amount.to_string();
    
    // 移除小数点（如果有）
    let wei_str = if wei_str.contains('.') {
        wei_str.split('.').next().unwrap()
    } else {
        &wei_str
    };
    
    U256::from_str(wei_str).map_err(|e| anyhow!("Failed to convert to wei: {}", e))
}

/// 将 wei (U256) 转换为 Decimal
///
/// # 参数
/// * `wei_amount` - wei 金额
/// * `decimals` - 代币精度
///
/// # 返回
/// * `Result<Decimal>` - Decimal 金额
pub fn wei_to_decimal(wei_amount: U256, decimals: u8) -> Result<Decimal> {
    let wei_decimal = Decimal::from_str(&wei_amount.to_string())?;
    // 使用字符串构造大数，避免u64溢出
    let divisor_str = format!("1{}", "0".repeat(decimals as usize));
    let divisor = Decimal::from_str(&divisor_str)?;
    Ok(wei_decimal / divisor)
}

/// 计算最小输出金额（考虑滑点）
///
/// # 参数
/// * `estimated_output` - 预期输出金额
/// * `slippage_tolerance` - 滑点容忍度（百分比）
///
/// # 返回
/// * `Decimal` - 最小输出金额
pub fn calculate_minimum_output(estimated_output: &Decimal, slippage_tolerance: &Decimal) -> Decimal {
    let slippage_multiplier = Decimal::from(100) - slippage_tolerance;
    estimated_output * slippage_multiplier / Decimal::from(100)
}

/// 生成交易截止时间
///
/// # 参数
/// * `minutes_from_now` - 从现在开始的分钟数
///
/// # 返回
/// * `Result<U256>` - 截止时间戳
pub fn generate_deadline(minutes_from_now: u64) -> Result<U256> {
    let deadline = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)?
        .as_secs() + (minutes_from_now * 60);
    Ok(U256::from(deadline))
}

#[cfg(test)]
mod tests {
    use super::*;
    use rust_decimal::Decimal;

    #[test]
    fn test_decimal_to_wei() {
        let amount = Decimal::from_str("1.5").unwrap();
        let decimals = 18;
        let result = decimal_to_wei(&amount, decimals).unwrap();
        let expected = U256::from_str("1500000000000000000").unwrap();
        assert_eq!(result, expected);
    }

    #[test]
    fn test_wei_to_decimal() {
        // 使用U256::from_dec_str来正确解析十进制字符串
        let wei_amount = U256::from_dec_str("1500000000000000000").unwrap();
        let decimals = 18;
        
        let result = wei_to_decimal(wei_amount, decimals).unwrap();
        let expected = Decimal::from_str("1.5").unwrap();
        
        assert_eq!(result, expected);
    }

    #[test]
    fn test_calculate_minimum_output() {
        let estimated_output = Decimal::from_str("100").unwrap();
        let slippage_tolerance = Decimal::from_str("5").unwrap(); // 5%
        let result = calculate_minimum_output(&estimated_output, &slippage_tolerance);
        let expected = Decimal::from_str("95").unwrap();
        assert_eq!(result, expected);
    }

    #[test]
    fn test_generate_deadline() {
        let result = generate_deadline(20);
        assert!(result.is_ok());
        let deadline = result.unwrap();
        let current_time = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs();
        assert!(deadline.as_u64() > current_time);
        assert!(deadline.as_u64() <= current_time + 1200); // 20 minutes
    }
}