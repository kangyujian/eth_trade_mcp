use async_trait::async_trait;
use crate::mcp::interface::interface::McpService;
use crate::mcp::types::common::{McpRequest, McpResponse};
use crate::mcp::types::balance::GetBalanceRequest;
use crate::mcp::types::price::GetTokenPriceRequest;
use crate::mcp::types::swap::SwapTokensRequest;
use crate::tools::get_balance::get_balance::get_balance;
use crate::tools::get_token_price::get_token_price::get_token_price;
use crate::tools::swap::swap_tokens::swap_tokens;

/// MCP服务器实现
#[derive(Clone)]
pub struct McpServer {
    // 这里可以添加服务器状态字段
}

impl McpServer {
    /// 创建新的MCP服务器实例
    pub fn new() -> Self {
        Self {}
    }
}

#[async_trait]
impl McpService for McpServer {
    /// 处理MCP请求
    async fn mcp_handle(&self, request: McpRequest) -> McpResponse {
        match request.tool.as_str() {
            "get_balance" => {
                // 解析请求参数
                match serde_json::from_value::<GetBalanceRequest>(request.params) {
                    Ok(balance_request) => {
                        // 调用实际的 get_balance 函数
                        match get_balance(balance_request).await {
                            Ok(balance_response) => {
                                McpResponse {
                                    id: request.id,
                                    success: true,
                                    data: Some(serde_json::to_value(balance_response).unwrap_or_default()),
                                    error: None,
                                }
                            }
                            Err(e) => {
                                McpResponse {
                                    id: request.id,
                                    success: false,
                                    data: None,
                                    error: Some(format!("Get balance error: {}", e)),
                                }
                            }
                        }
                    }
                    Err(e) => {
                        McpResponse {
                            id: request.id,
                            success: false,
                            data: None,
                            error: Some(format!("Invalid balance request parameters: {}", e)),
                        }
                    }
                }
            }
            "get_token_price" => {
                // 解析请求参数
                match serde_json::from_value::<GetTokenPriceRequest>(request.params) {
                    Ok(price_request) => {
                        // 调用实际的 get_token_price 函数
                        match get_token_price(price_request).await {
                            Ok(price_response) => {
                                McpResponse {
                                    id: request.id,
                                    success: true,
                                    data: Some(serde_json::to_value(price_response).unwrap_or_default()),
                                    error: None,
                                }
                            }
                            Err(e) => {
                                McpResponse {
                                    id: request.id,
                                    success: false,
                                    data: None,
                                    error: Some(format!("Get token price error: {}", e)),
                                }
                            }
                        }
                    }
                    Err(e) => {
                        McpResponse {
                            id: request.id,
                            success: false,
                            data: None,
                            error: Some(format!("Invalid price request parameters: {}", e)),
                        }
                    }
                }
            }
            "swap_tokens" => {
                // 添加调试日志
                println!("Received swap_tokens request with params: {}", request.params);
                
                // 解析请求参数
                match serde_json::from_value::<SwapTokensRequest>(request.params) {
                    Ok(swap_request) => {
                        println!("Successfully parsed swap request: {:?}", swap_request);
                        
                        // 调用实际的 swap_tokens 函数
                        match swap_tokens(swap_request).await {
                            Ok(swap_response) => {
                                println!("swap_tokens succeeded: {:?}", swap_response);
                                McpResponse {
                                    id: request.id,
                                    success: true,
                                    data: Some(serde_json::to_value(swap_response).unwrap_or_default()),
                                    error: None,
                                }
                            }
                            Err(e) => {
                                println!("swap_tokens failed: {}", e);
                                McpResponse {
                                    id: request.id,
                                    success: false,
                                    data: None,
                                    error: Some(format!("Swap tokens error: {}", e)),
                                }
                            }
                        }
                    }
                    Err(e) => {
                        println!("Failed to parse swap request: {}", e);
                        McpResponse {
                            id: request.id,
                            success: false,
                            data: None,
                            error: Some(format!("Invalid swap request parameters: {}", e)),
                        }
                    }
                }
            }
            _ => {
                // 未知工具
                McpResponse {
                    id: request.id,
                    success: false,
                    data: None,
                    error: Some(format!("Unknown tool: {}", request.tool)),
                }
            }
        }
    }
}