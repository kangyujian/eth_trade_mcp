use crate::mcp::types::balance::{GetBalanceRequest, GetBalanceResponse};
use anyhow::Result;
use ethers::prelude::*;
use rust_decimal::Decimal;
use std::str::FromStr;
use std::sync::Arc;

/// ERC20代币的ABI
const ERC20_ABI: &str = r#"[
    {
        "constant": true,
        "inputs": [{"name": "_owner", "type": "address"}],
        "name": "balanceOf",
        "outputs": [{"name": "balance", "type": "uint256"}],
        "type": "function"
    },
    {
        "constant": true,
        "inputs": [],
        "name": "decimals",
        "outputs": [{"name": "", "type": "uint8"}],
        "type": "function"
    },
    {
        "constant": true,
        "inputs": [],
        "name": "symbol",
        "outputs": [{"name": "", "type": "string"}],
        "type": "function"
    }
]"#;

/// 获取ETH或ERC20代币余额
///
/// # 参数
/// * `request` - 获取余额的请求参数
///
/// # 返回
/// * `Result<GetBalanceResponse>` - 获取余额的响应数据
pub async fn get_balance(request: GetBalanceRequest) -> Result<GetBalanceResponse> {
    // 连接到以太坊节点
    let provider = Provider::<Http>::try_from("https://eth.llamarpc.com")?;
    let client = Arc::new(provider);

    // 解析钱包地址
    let wallet_address = request.address.parse::<Address>()?;

    // 根据是否提供代币地址，查询ETH或ERC20代币余额
    match request.token_address {
        // 查询ETH余额
        None => {
            let balance = client.get_balance(wallet_address, None).await?;
            let balance_decimal = Decimal::from_str(&balance.to_string())?;
            let decimals = 18u8; // ETH的精度固定为18
            let scaled_balance = balance_decimal / Decimal::from(10u64.pow(decimals as u32));

            Ok(GetBalanceResponse {
                address: request.address,
                token_address: None,
                symbol: "ETH".to_string(),
                balance: scaled_balance,
                decimals,
            })
        }
        // 查询ERC20代币余额
        Some(token_address) => {
            let token_address = token_address.parse::<Address>()?;
            
            // 创建合约实例
            let contract = Contract::new(token_address, serde_json::from_str::<ethers::abi::Abi>(ERC20_ABI)?, client);
            
            // 查询代币精度
            let decimals: u8 = contract.method("decimals", ())?.call().await?;
            
            // 查询代币符号
            let symbol: String = contract.method("symbol", ())?.call().await?;
            
            // 查询代币余额
            let balance: U256 = contract
                .method("balanceOf", wallet_address)?
                .call()
                .await?;
            
            let balance_decimal = Decimal::from_str(&balance.to_string())?;
            let scaled_balance = balance_decimal / Decimal::from(10u64.pow(decimals as u32));

            Ok(GetBalanceResponse {
                address: request.address,
                token_address: Some(token_address.to_string()),
                symbol,
                balance: scaled_balance,
                decimals,
            })
        }
    }
}