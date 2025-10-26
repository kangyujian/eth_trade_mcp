use async_trait::async_trait;
use crate::mcp::types::common::{McpRequest, McpResponse};

/// MCP服务接口trait
/// 定义处理MCP请求的核心接口，输入McpRequest，输出McpResponse
#[async_trait]
pub trait McpService {
    /// 处理MCP请求
    /// 
    /// # 参数
    /// * `request` - MCP请求，包含工具名称和参数
    /// 
    /// # 返回值
    /// * `McpResponse` - MCP响应，包含处理结果或错误信息
    async fn mcp_handle(&self, request: McpRequest) -> McpResponse;
}