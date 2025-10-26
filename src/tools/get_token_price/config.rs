/// 以太坊网络配置
pub struct EthereumConfig {
    pub rpc_url: &'static str,
    pub weth_address: &'static str,
    pub factory_address: &'static str,
}

impl EthereumConfig {
    /// 以太坊主网配置
    pub const MAINNET: Self = Self {
        rpc_url: "https://eth.llamarpc.com",
        weth_address: "0xC02aaA39b223FE8D0A0e5C4F27eAD9083C756Cc2",
        factory_address: "0x5C69bEe701ef814a2B6a3EDD4B1652CB9cc5aA6f",
    };
}