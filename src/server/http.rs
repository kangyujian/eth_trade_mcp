use axum::{
    extract::Json,
    http::StatusCode,
    response::Json as ResponseJson,
    routing::post,
    Router,
};
use tower_http::cors::CorsLayer;
use crate::mcp::interface::interface::McpService;
use crate::mcp::types::common::{McpRequest, McpResponse};
use crate::server::McpServer;

/// HTTP服务器结构体
pub struct HttpServer {
    mcp_server: McpServer,
}

impl HttpServer {
    /// 创建新的HTTP服务器实例
    pub fn new() -> Self {
        Self {
            mcp_server: McpServer::new(),
        }
    }

    /// 创建Axum路由器
    pub fn create_router(&self) -> Router {
        Router::new()
            .route("/mcp", post(handle_mcp_request))
            .layer(CorsLayer::permissive())
            .with_state(self.mcp_server.clone())
    }

    /// 启动HTTP服务器
    pub async fn start(&self, port: u16) -> Result<(), Box<dyn std::error::Error>> {
        let app = self.create_router();
        let listener = tokio::net::TcpListener::bind(format!("0.0.0.0:{}", port)).await?;
        
        println!("HTTP Server is running on http://0.0.0.0:{}", port);
        
        axum::serve(listener, app).await?;
        
        Ok(())
    }
}

/// 处理MCP请求的HTTP端点
async fn handle_mcp_request(
    axum::extract::State(server): axum::extract::State<McpServer>,
    Json(request): Json<McpRequest>,
) -> Result<ResponseJson<McpResponse>, StatusCode> {
    let response = server.mcp_handle(request).await;
    Ok(ResponseJson(response))
}