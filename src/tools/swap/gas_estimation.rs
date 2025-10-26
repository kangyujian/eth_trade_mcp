use crate::mcp::types::swap::SwapTokensRequest;
use anyhow::Result;
use ethers::prelude::*;
use std::sync::Arc;

use super::utils::generate_deadline;

/// 默认 Gas 限制值
const DEFAULT_GAS_LIMITS: GasLimits = GasLimits {
    eth_to_token: 200_000,
    token_to_eth: 200_000,
    token_to_token: 250_000,
};

/// Gas 限制配置
pub struct GasLimits {
    pub eth_to_token: u64,
    pub token_to_eth: u64,
    pub token_to_token: u64,
}

/// 估算交换操作的 Gas 费用
///
/// # 参数
/// * `client` - 以太坊客户端
/// * `router_contract` - 路由器合约实例
/// * `request` - 交换请求
/// * `path` - 交换路径
/// * `amount_in` - 输入金额 (wei)
/// * `amount_out_min` - 最小输出金额 (wei)
/// * `wallet_address` - 钱包地址
///
/// # 返回
/// * `Result<u64>` - 估算的 Gas 数量
pub async fn estimate_swap_gas(
    _client: &Arc<Provider<Http>>,
    router_contract: &Contract<Provider<Http>>,
    request: &SwapTokensRequest,
    path: &[Address],
    amount_in: U256,
    amount_out_min: U256,
    wallet_address: Address,
) -> Result<u64> {
    let deadline = generate_deadline(20)?; // 20分钟截止时间

    let gas_estimate = match determine_swap_type(request) {
        SwapType::EthToToken => {
            estimate_eth_to_token_gas(
                router_contract,
                amount_in,
                amount_out_min,
                path,
                wallet_address,
                deadline,
            ).await
        }
        SwapType::TokenToEth => {
            estimate_token_to_eth_gas(
                router_contract,
                amount_in,
                amount_out_min,
                path,
                wallet_address,
                deadline,
            ).await
        }
        SwapType::TokenToToken => {
            estimate_token_to_token_gas(
                router_contract,
                amount_in,
                amount_out_min,
                path,
                wallet_address,
                deadline,
            ).await
        }
    };

    Ok(gas_estimate.as_u64())
}

/// 交换类型枚举
enum SwapType {
    EthToToken,
    TokenToEth,
    TokenToToken,
}

/// 确定交换类型
///
/// # 参数
/// * `request` - 交换请求
///
/// # 返回
/// * `SwapType` - 交换类型
fn determine_swap_type(request: &SwapTokensRequest) -> SwapType {
    let from_is_eth = request.from_token.to_lowercase() == "eth";
    let to_is_eth = request.to_token.to_lowercase() == "eth";

    match (from_is_eth, to_is_eth) {
        (true, false) => SwapType::EthToToken,
        (false, true) => SwapType::TokenToEth,
        _ => SwapType::TokenToToken,
    }
}

/// 估算 ETH 到代币的 Gas
///
/// # 参数
/// * `router_contract` - 路由器合约
/// * `amount_in` - 输入金额
/// * `amount_out_min` - 最小输出金额
/// * `path` - 交换路径
/// * `wallet_address` - 钱包地址
/// * `deadline` - 截止时间
///
/// # 返回
/// * `U256` - Gas 估算值
async fn estimate_eth_to_token_gas(
    router_contract: &Contract<Provider<Http>>,
    amount_in: U256,
    amount_out_min: U256,
    path: &[Address],
    wallet_address: Address,
    deadline: U256,
) -> U256 {
    let call = router_contract
        .method::<_, Vec<U256>>(
            "swapExactETHForTokens",
            (amount_out_min, path.to_vec(), wallet_address, deadline),
        )
        .unwrap()
        .value(amount_in);

    call.estimate_gas()
        .await
        .unwrap_or(U256::from(DEFAULT_GAS_LIMITS.eth_to_token))
}

/// 估算代币到 ETH 的 Gas
///
/// # 参数
/// * `router_contract` - 路由器合约
/// * `amount_in` - 输入金额
/// * `amount_out_min` - 最小输出金额
/// * `path` - 交换路径
/// * `wallet_address` - 钱包地址
/// * `deadline` - 截止时间
///
/// # 返回
/// * `U256` - Gas 估算值
async fn estimate_token_to_eth_gas(
    router_contract: &Contract<Provider<Http>>,
    amount_in: U256,
    amount_out_min: U256,
    path: &[Address],
    wallet_address: Address,
    deadline: U256,
) -> U256 {
    let call = router_contract
        .method::<_, Vec<U256>>(
            "swapExactTokensForETH",
            (amount_in, amount_out_min, path.to_vec(), wallet_address, deadline),
        )
        .unwrap();

    call.estimate_gas()
        .await
        .unwrap_or(U256::from(DEFAULT_GAS_LIMITS.token_to_eth))
}

/// 估算代币到代币的 Gas
///
/// # 参数
/// * `router_contract` - 路由器合约
/// * `amount_in` - 输入金额
/// * `amount_out_min` - 最小输出金额
/// * `path` - 交换路径
/// * `wallet_address` - 钱包地址
/// * `deadline` - 截止时间
///
/// # 返回
/// * `U256` - Gas 估算值
async fn estimate_token_to_token_gas(
    router_contract: &Contract<Provider<Http>>,
    amount_in: U256,
    amount_out_min: U256,
    path: &[Address],
    wallet_address: Address,
    deadline: U256,
) -> U256 {
    let call = router_contract
        .method::<_, Vec<U256>>(
            "swapExactTokensForTokens",
            (amount_in, amount_out_min, path.to_vec(), wallet_address, deadline),
        )
        .unwrap();

    call.estimate_gas()
        .await
        .unwrap_or(U256::from(DEFAULT_GAS_LIMITS.token_to_token))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mcp::types::swap::SwapTokensRequest;
    use rust_decimal::Decimal;

    #[test]
    fn test_determine_swap_type_eth_to_token() {
        let request = SwapTokensRequest {
            from_token: "ETH".to_string(),
            to_token: "0xA0b86a33E6441e6e80D0c4C0c5c8c8c8c8c8c8c8".to_string(),
            amount: Decimal::from(1),
            slippage_tolerance: Decimal::from(5),
            wallet_address: "0x1234567890123456789012345678901234567890".to_string(),
        };

        match determine_swap_type(&request) {
            SwapType::EthToToken => assert!(true),
            _ => assert!(false, "Expected EthToToken"),
        }
    }

    #[test]
    fn test_determine_swap_type_token_to_eth() {
        let request = SwapTokensRequest {
            from_token: "0xA0b86a33E6441e6e80D0c4C0c5c8c8c8c8c8c8c8".to_string(),
            to_token: "eth".to_string(),
            amount: Decimal::from(1),
            slippage_tolerance: Decimal::from(5),
            wallet_address: "0x1234567890123456789012345678901234567890".to_string(),
        };

        match determine_swap_type(&request) {
            SwapType::TokenToEth => assert!(true),
            _ => assert!(false, "Expected TokenToEth"),
        }
    }

    #[test]
    fn test_determine_swap_type_token_to_token() {
        let request = SwapTokensRequest {
            from_token: "0xA0b86a33E6441e6e80D0c4C0c5c8c8c8c8c8c8c8".to_string(),
            to_token: "0xB0b86a33E6441e6e80D0c4C0c5c8c8c8c8c8c8c8".to_string(),
            amount: Decimal::from(1),
            slippage_tolerance: Decimal::from(5),
            wallet_address: "0x1234567890123456789012345678901234567890".to_string(),
        };

        match determine_swap_type(&request) {
            SwapType::TokenToToken => assert!(true),
            _ => assert!(false, "Expected TokenToToken"),
        }
    }
}