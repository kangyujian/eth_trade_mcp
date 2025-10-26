/// 合约ABI管理器
pub struct ContractABIs;

impl ContractABIs {
    /// Uniswap V2 Pair合约ABI
    /// 
    /// 包含获取储备量、代币地址等必要方法
    pub const PAIR: &'static str = r#"[
        {
            "constant": true,
            "inputs": [],
            "name": "getReserves",
            "outputs": [
                {"name": "_reserve0", "type": "uint112"},
                {"name": "_reserve1", "type": "uint112"},
                {"name": "_blockTimestampLast", "type": "uint32"}
            ],
            "type": "function"
        },
        {
            "constant": true,
            "inputs": [],
            "name": "token0",
            "outputs": [{"name": "", "type": "address"}],
            "type": "function"
        },
        {
            "constant": true,
            "inputs": [],
            "name": "token1",
            "outputs": [{"name": "", "type": "address"}],
            "type": "function"
        }
    ]"#;

    /// ERC20代币ABI
    /// 
    /// 包含获取代币精度和符号的方法
    pub const ERC20: &'static str = r#"[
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

    /// Uniswap V2 Factory合约ABI
    /// 
    /// 包含获取交易对地址的方法
    pub const FACTORY: &'static str = r#"[
        {
            "constant": true,
            "inputs": [
                {"name": "tokenA", "type": "address"},
                {"name": "tokenB", "type": "address"}
            ],
            "name": "getPair",
            "outputs": [{"name": "pair", "type": "address"}],
            "type": "function"
        }
    ]"#;
}