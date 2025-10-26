use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// MCP工具的基础请求结构
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct McpRequest {
    /// 请求ID
    pub id: Uuid,
    /// 工具名称
    pub tool: String,
    /// 请求参数
    pub params: serde_json::Value,
}

/// MCP工具的基础响应结构
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct McpResponse {
    /// 请求ID
    pub id: Uuid,
    /// 是否成功
    pub success: bool,
    /// 响应数据
    pub data: Option<serde_json::Value>,
    /// 错误信息
    pub error: Option<String>,
}