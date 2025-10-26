use thiserror::Error;

/// 以太坊交易MCP服务的错误类型定义
#[derive(Error, Debug)]
pub enum EthTradeError {
    /// 以太坊RPC调用错误
    #[error("Ethereum RPC error: {0}")]
    EthereumRpc(String),
    
    /// MCP协议错误
    #[error("MCP protocol error: {0}")]
    McpProtocol(String),
    
    /// 配置错误
    #[error("Configuration error: {0}")]
    Config(String),
}