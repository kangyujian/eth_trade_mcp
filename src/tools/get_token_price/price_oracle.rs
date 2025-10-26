use anyhow::{anyhow, Result};
use ethers::prelude::*;
use rust_decimal::Decimal;
use std::str::FromStr;
use std::sync::Arc;

use crate::tools::get_token_price::config::EthereumConfig;
use crate::tools::get_token_price::contract_abis::ContractABIs;
use crate::tools::get_token_price::address_resolver::TokenAddressResolver;

/// Uniswap V2 价格查询器
pub struct UniswapV2PriceOracle {
    client: Arc<Provider<Http>>,
    config: EthereumConfig,
    pub resolver: TokenAddressResolver,
}

impl UniswapV2PriceOracle {
    /// 创建新的价格查询器实例
    /// 
    /// # 返回
    /// * `Result<Self>` - 价格查询器实例
    /// 
    /// # 功能说明
    /// - 初始化以太坊RPC连接
    /// - 设置主网配置
    /// - 创建代币地址解析器
    pub async fn new() -> Result<Self> {
        let config = EthereumConfig::MAINNET;
        let provider = Provider::<Http>::try_from(config.rpc_url)?;
        let client = Arc::new(provider);
        let resolver = TokenAddressResolver::new();
        
        Ok(Self { client, config, resolver })
    }
    
    /// 获取交易对地址
    /// 
    /// # 参数
    /// * `token_a` - 第一个代币地址
    /// * `token_b` - 第二个代币地址
    /// 
    /// # 返回
    /// * `Result<Address>` - 交易对合约地址
    pub async fn get_pair_address(&self, token_a: Address, token_b: Address) -> Result<Address> {
        let factory_address: Address = self.config.factory_address.parse()?;
        
        let factory_contract = Contract::new(
            factory_address,
            serde_json::from_str::<ethers::abi::Abi>(ContractABIs::FACTORY)?,
            self.client.clone(),
        );

        let pair_address: Address = factory_contract
            .method("getPair", (token_a, token_b))?
            .call()
            .await?;

        if pair_address == Address::zero() {
            return Err(anyhow!("该代币对不存在Uniswap V2交易对"));
        }

        Ok(pair_address)
    }
    
    /// 获取代币精度
    /// 
    /// # 参数
    /// * `token_address` - 代币合约地址
    /// 
    /// # 返回
    /// * `Result<u8>` - 代币精度
    pub async fn get_token_decimals(&self, token_address: Address) -> Result<u8> {
        let token_contract = Contract::new(
            token_address,
            serde_json::from_str::<ethers::abi::Abi>(ContractABIs::ERC20)?,
            self.client.clone(),
        );
        
        token_contract.method("decimals", ())?.call().await
            .map_err(|e| anyhow!("获取代币精度失败: {}", e))
    }
    
    /// 计算代币价格（相对于WETH）
    /// 
    /// # 参数
    /// * `token_address` - 目标代币地址
    /// 
    /// # 返回
    /// * `Result<Decimal>` - 代币相对于WETH的价格
    pub async fn calculate_price_against_weth(&self, token_address: Address) -> Result<Decimal> {
        let weth_address: Address = self.config.weth_address.parse()?;
        
        // 如果查询的就是WETH，直接返回1
        if token_address == weth_address {
            return Ok(Decimal::from(1));
        }
        
        // 获取交易对地址
        let pair_address = self.get_pair_address(token_address, weth_address).await?;
        
        // 创建交易对合约实例
        let pair_contract = Contract::new(
            pair_address,
            serde_json::from_str::<ethers::abi::Abi>(ContractABIs::PAIR)?,
            self.client.clone(),
        );

        // 获取储备量和代币地址
        let (reserve0, reserve1, _): (U256, U256, u32) = pair_contract
            .method("getReserves", ())?
            .call()
            .await?;

        let token0: Address = pair_contract.method("token0", ())?.call().await?;
        let token1: Address = pair_contract.method("token1", ())?.call().await?;

        // 获取代币精度
        let token0_decimals = self.get_token_decimals(token0).await?;
        let token1_decimals = self.get_token_decimals(token1).await?;

        // 计算价格
        self.compute_price(
            reserve0, reserve1,
            token0, token1,
            token0_decimals, token1_decimals,
            token_address, weth_address
        )
    }
    
    /// 计算代币价格（相对于USDT）
    /// 
    /// # 参数
    /// * `token_address` - 目标代币地址
    /// 
    /// # 返回
    /// * `Result<Decimal>` - 代币相对于USDT的价格
    pub async fn calculate_price_against_usdt(&self, token_address: Address) -> Result<Decimal> {
        let usdt_address: Address = "0xdAC17F958D2ee523a2206206994597C13D831ec7".parse()?;
        
        // 如果查询的就是USDT，直接返回1
        if token_address == usdt_address {
            return Ok(Decimal::from(1));
        }
        
        // 获取交易对地址
        let pair_address = self.get_pair_address(token_address, usdt_address).await?;
        
        // 创建交易对合约实例
        let pair_contract = Contract::new(
            pair_address,
            serde_json::from_str::<ethers::abi::Abi>(ContractABIs::PAIR)?,
            self.client.clone(),
        );

        // 获取储备量和代币地址
        let (reserve0, reserve1, _): (U256, U256, u32) = pair_contract
            .method("getReserves", ())?
            .call()
            .await?;

        let token0: Address = pair_contract.method("token0", ())?.call().await?;
        let token1: Address = pair_contract.method("token1", ())?.call().await?;

        // 获取代币精度
        let token0_decimals = self.get_token_decimals(token0).await?;
        let token1_decimals = self.get_token_decimals(token1).await?;

        // 计算价格
        self.compute_price_against_base(
            reserve0, reserve1,
            token0, token1,
            token0_decimals, token1_decimals,
            token_address, usdt_address
        )
    }
    
    /// 计算代币价格（支持多种基础代币）
    /// 
    /// # 参数
    /// * `token_address` - 目标代币地址
    /// * `base_token` - 基础代币符号（"ETH", "USDT", "USDC"等）
    /// 
    /// # 返回
    /// * `Result<Decimal>` - 代币相对于基础代币的价格
    pub async fn calculate_price_against_base(&self, token_address: Address, base_token: &str) -> Result<Decimal> {
        match base_token.to_uppercase().as_str() {
            "ETH" | "WETH" => self.calculate_price_against_weth(token_address).await,
            "USDT" => self.calculate_price_against_usdt(token_address).await,
            "USDC" => {
                let usdc_address: Address = "0xA0b86991c6218b36c1d19D4a2e9Eb0cE3606eB48".parse()?;
                self.calculate_price_against_specific_token(token_address, usdc_address).await
            },
            _ => Err(anyhow!("不支持的基础代币: {}", base_token))
        }
    }
    
    /// 计算代币价格（相对于指定代币）
    /// 
    /// # 参数
    /// * `token_address` - 目标代币地址
    /// * `base_token_address` - 基础代币地址
    /// 
    /// # 返回
    /// * `Result<Decimal>` - 代币相对于基础代币的价格
    pub async fn calculate_price_against_specific_token(&self, token_address: Address, base_token_address: Address) -> Result<Decimal> {
        // 如果查询的就是基础代币，直接返回1
        if token_address == base_token_address {
            return Ok(Decimal::from(1));
        }
        
        // 获取交易对地址
        let pair_address = self.get_pair_address(token_address, base_token_address).await?;
        
        // 创建交易对合约实例
        let pair_contract = Contract::new(
            pair_address,
            serde_json::from_str::<ethers::abi::Abi>(ContractABIs::PAIR)?,
            self.client.clone(),
        );

        // 获取储备量和代币地址
        let (reserve0, reserve1, _): (U256, U256, u32) = pair_contract
            .method("getReserves", ())?
            .call()
            .await?;

        let token0: Address = pair_contract.method("token0", ())?.call().await?;
        let token1: Address = pair_contract.method("token1", ())?.call().await?;

        // 获取代币精度
        let token0_decimals = self.get_token_decimals(token0).await?;
        let token1_decimals = self.get_token_decimals(token1).await?;

        // 计算价格
        self.compute_price_against_base(
            reserve0, reserve1,
            token0, token1,
            token0_decimals, token1_decimals,
            token_address, base_token_address
        )
    }
    
    /// 计算具体价格（相对于WETH）
    /// 
    /// # 参数
    /// * `reserve0` - 第一个代币的储备量
    /// * `reserve1` - 第二个代币的储备量
    /// * `token0` - 第一个代币地址
    /// * `token1` - 第二个代币地址
    /// * `token0_decimals` - 第一个代币精度
    /// * `token1_decimals` - 第二个代币精度
    /// * `_target_token` - 目标代币地址（未使用，保留用于扩展）
    /// * `weth_address` - WETH代币地址
    /// 
    /// # 返回
    /// * `Result<Decimal>` - 计算出的价格
    fn compute_price(
        &self,
        reserve0: U256, reserve1: U256,
        token0: Address, token1: Address,
        token0_decimals: u8, token1_decimals: u8,
        _target_token: Address, weth_address: Address
    ) -> Result<Decimal> {
        let reserve0_decimal = Decimal::from_str(&reserve0.to_string())? 
            / Decimal::from(10u64.pow(token0_decimals as u32));
        let reserve1_decimal = Decimal::from_str(&reserve1.to_string())? 
            / Decimal::from(10u64.pow(token1_decimals as u32));

        if token0 == weth_address {
            // token0是WETH，token1是目标代币
            Ok(reserve0_decimal / reserve1_decimal)
        } else if token1 == weth_address {
            // token1是WETH，token0是目标代币
            Ok(reserve1_decimal / reserve0_decimal)
        } else {
            Err(anyhow!("交易对不包含WETH，无法计算ETH价格"))
        }
    }
    
    /// 计算具体价格（相对于任意基础代币）
    /// 
    /// # 参数
    /// * `reserve0` - 第一个代币的储备量
    /// * `reserve1` - 第二个代币的储备量
    /// * `token0` - 第一个代币地址
    /// * `token1` - 第二个代币地址
    /// * `token0_decimals` - 第一个代币精度
    /// * `token1_decimals` - 第二个代币精度
    /// * `_target_token` - 目标代币地址（未使用，保留用于扩展）
    /// * `base_token_address` - 基础代币地址
    /// 
    /// # 返回
    /// * `Result<Decimal>` - 计算出的价格
    fn compute_price_against_base(
        &self,
        reserve0: U256, reserve1: U256,
        token0: Address, token1: Address,
        token0_decimals: u8, token1_decimals: u8,
        _target_token: Address, base_token_address: Address
    ) -> Result<Decimal> {
        let reserve0_decimal = Decimal::from_str(&reserve0.to_string())? 
            / Decimal::from(10u64.pow(token0_decimals as u32));
        let reserve1_decimal = Decimal::from_str(&reserve1.to_string())? 
            / Decimal::from(10u64.pow(token1_decimals as u32));

        if token0 == base_token_address {
            // token0是基础代币，token1是目标代币
            Ok(reserve0_decimal / reserve1_decimal)
        } else if token1 == base_token_address {
            // token1是基础代币，token0是目标代币
            Ok(reserve1_decimal / reserve0_decimal)
        } else {
            Err(anyhow!("交易对不包含指定的基础代币，无法计算价格"))
        }
    }
}