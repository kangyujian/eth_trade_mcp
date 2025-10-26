use crate::mcp::types::swap::{SwapTokensRequest, SwapTokensResponse};
use crate::tools::get_token_price::address_resolver::TokenAddressResolver;
use anyhow::{anyhow, Result};
use ethers::prelude::*;
use rust_decimal::Decimal;
use std::str::FromStr;
use std::sync::Arc;
use super::constants::{UNISWAP_V2_ROUTER, UNISWAP_V2_ROUTER_ABI};
use super::utils::{
    get_token_amount_in_wei, get_token_decimals,
    wei_to_decimal, decimal_to_wei, calculate_minimum_output,
};
use super::gas_estimation::estimate_swap_gas;
use super::constants::WETH_ADDRESS;

/// 标准化代币地址，将 ETH 转换为 WETH，支持代币符号解析
///
/// # 参数
/// * `request` - 交换请求
///
/// # 返回
/// * `Result<(Address, Address)>` - 标准化后的代币地址对
fn normalize_token_addresses(request: &SwapTokensRequest) -> Result<(Address, Address)> {
    let resolver = TokenAddressResolver::new();
    
    // 解析from_token地址
    let from_address = if request.from_token.to_lowercase() == "eth" {
        WETH_ADDRESS.parse::<Address>()?
    } else if request.from_token.starts_with("0x") && request.from_token.len() == 42 {
        // 如果是地址格式，直接解析
        request.from_token.parse::<Address>()?
    } else {
        // 使用代币符号解析器
        resolver.resolve_token_address(&request.from_token)?
    };

    // 解析to_token地址
    let to_address = if request.to_token.to_lowercase() == "eth" {
        WETH_ADDRESS.parse::<Address>()?
    } else if request.to_token.starts_with("0x") && request.to_token.len() == 42 {
        // 如果是地址格式，直接解析
        request.to_token.parse::<Address>()?
    } else {
        // 使用代币符号解析器
        resolver.resolve_token_address(&request.to_token)?
    };

    Ok((from_address, to_address))
}

/// 执行代币交换模拟
///
/// # 参数
/// * `request` - 交换请求参数
///
/// # 返回
/// * `Result<SwapTokensResponse>` - 交换模拟结果
pub async fn swap_tokens(request: SwapTokensRequest) -> Result<SwapTokensResponse> {
    // 初始化以太坊客户端和合约
    let (client, router_contract) = initialize_ethereum_client().await?;
    
    // 解析钱包地址
    let wallet_address = request.wallet_address.parse::<Address>()?;

    // 处理代币地址标准化
    let (from_token_address, to_token_address) = normalize_token_addresses(&request)?;

    // 构建交换路径
    let path = vec![from_token_address, to_token_address];

    // 获取输入金额的 wei 表示
    let (amount_in_wei, _from_decimals) = get_token_amount_in_wei(
        &client,
        &from_token_address,
        &request.amount,
    ).await?;

    // 获取预期输出金额
    let estimated_output_wei = get_estimated_output(&router_contract, amount_in_wei, &path).await?;

    // 获取输出代币精度并转换为可读格式
    let to_decimals = get_token_decimals(&client, &to_token_address).await?;
    let estimated_output = wei_to_decimal(estimated_output_wei, to_decimals)?;

    // 计算最小输出金额（考虑滑点）
    let minimum_output = calculate_minimum_output(&estimated_output, &request.slippage_tolerance);
    let minimum_output_wei = decimal_to_wei(&minimum_output, to_decimals)?;

    // 估算 Gas 费用
    let gas_estimate = estimate_swap_gas(
        &client,
        &router_contract,
        &request,
        &path,
        amount_in_wei,
        minimum_output_wei,
        wallet_address,
    ).await?;

    // 获取当前 Gas 价格
    let gas_price = get_current_gas_price(&client).await?;

    Ok(SwapTokensResponse {
        estimated_output,
        minimum_output,
        estimated_gas: gas_estimate,
        gas_price,
        executable: true,
        protocol: "V2".to_string(),
        error: None,
    })
}

/// 初始化以太坊客户端和路由器合约
///
/// # 返回
/// * `Result<(Arc<Provider<Http>>, Contract<Provider<Http>>)>` - 客户端和合约实例
async fn initialize_ethereum_client() -> Result<(Arc<Provider<Http>>, Contract<Provider<Http>>)> {
    let provider = Provider::<Http>::try_from("https://eth.llamarpc.com")?;
    let client = Arc::new(provider);

    let router_address = UNISWAP_V2_ROUTER.parse::<Address>()?;
    let router_contract = Contract::new(
        router_address,
        serde_json::from_str::<ethers::abi::Abi>(UNISWAP_V2_ROUTER_ABI)?,
        client.clone(),
    );

    Ok((client, router_contract))
}

/// 获取预期输出金额
///
/// # 参数
/// * `router_contract` - 路由器合约实例
/// * `amount_in` - 输入金额 (wei)
/// * `path` - 交换路径
///
/// # 返回
/// * `Result<U256>` - 预期输出金额 (wei)
async fn get_estimated_output(
    router_contract: &Contract<Provider<Http>>,
    amount_in: U256,
    path: &[Address],
) -> Result<U256> {
    let amounts_out: Vec<U256> = router_contract
        .method::<_, Vec<U256>>("getAmountsOut", (amount_in, path.to_vec()))?
        .call()
        .await
        .map_err(|e| anyhow!("Failed to get amounts out: {}", e))?;

    if amounts_out.len() < 2 {
        return Err(anyhow!("Invalid swap path"));
    }

    Ok(amounts_out[1])
}

/// 获取当前 Gas 价格
///
/// # 参数
/// * `client` - 以太坊客户端
///
/// # 返回
/// * `Result<u64>` - Gas 价格
async fn get_current_gas_price(client: &Arc<Provider<Http>>) -> Result<u64> {
    let gas_price = client
        .get_gas_price()
        .await
        .unwrap_or(U256::from(20_000_000_000u64)); // 默认 20 Gwei
    
    Ok(gas_price.as_u64())
}