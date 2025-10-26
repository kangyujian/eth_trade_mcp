use eth_trade_mcp::HttpServer;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("Starting MCP HTTP Server...");
    
    // 创建HTTP服务器实例
    let server = HttpServer::new();
    
    // 启动HTTP服务器，监听3000端口
    server.start(3000).await?;
    
    Ok(())
}