# Ethereum Trading MCP Server 项目结构

## 1. 项目概览

**项目名称**: Ethereum Trading MCP Server  
**开发语言**: Rust  
**核心目标**: 实现三个 MCP 工具，满足原始需求约束

## 2. 简化的目录结构

```
eth_trade_mcp/
├── Cargo.toml                  # 项目依赖配置
├── README.md                   # 项目说明文档
├── .env.example                # 环境变量示例
├── doc/                        # 项目文档
│   ├── project.md              # 原始需求文档
│   ├── technical_specification.md
│   ├── development_plan.md
│   └── project_structure.md
├── src/                        # 源代码目录
│   ├── main.rs                 # 程序入口点
│   ├── lib.rs                  # 库入口
│   ├── config.rs               # 配置管理
│   ├── error.rs                # 错误定义
│   ├── wallet.rs               # 钱包管理
│   ├── mcp/                    # MCP 协议相关
│   │   ├── mod.rs
│   │   ├── server.rs           # MCP 服务器实现
│   │   └── tools.rs            # 三个工具实现
│   └── ethereum/               # 以太坊相关
│       ├── mod.rs
│       └── client.rs           # 以太坊客户端
└── tests/                      # 测试目录
    ├── integration_tests.rs    # 集成测试
    └── unit_tests.rs           # 单元测试
```

## 3. 核心模块说明

### 3.1 主要文件

#### `src/main.rs`
- 程序入口点
- 初始化配置和日志
- 启动 MCP 服务器
- 处理命令行参数

#### `src/lib.rs`
- 库入口文件
- 导出公共模块和类型
- 定义项目的公共接口

#### `src/config.rs`
- 环境变量管理
- 配置结构体定义
- 配置验证逻辑

```rust
pub struct Config {
    pub ethereum_rpc_url: String,
    pub private_key: String,
    pub coingecko_api_key: Option<String>,
}
```

#### `src/error.rs`
- 统一错误类型定义
- 错误转换实现
- 错误消息格式化

```rust
#[derive(Debug, thiserror::Error)]
pub enum EthTradeError {
    #[error("Ethereum RPC error: {0}")]
    EthereumRpc(String),
    #[error("MCP protocol error: {0}")]
    McpProtocol(String),
    #[error("Configuration error: {0}")]
    Config(String),
}
```

#### `src/wallet.rs`
- 私钥管理
- 钱包地址获取
- 基础安全检查

```rust
pub struct Wallet {
    private_key: String,
    address: Address,
}
```

### 3.2 MCP 模块 (`src/mcp/`)

#### `src/mcp/server.rs`
- JSON-RPC 2.0 协议实现
- MCP 消息处理
- 工具注册和调用
- 请求路由

#### `src/mcp/tools.rs`
- `get_balance` 工具实现
- `get_token_price` 工具实现
- `swap_tokens` 工具实现
- 工具参数验证

### 3.3 以太坊模块 (`src/ethereum/`)

#### `src/ethereum/client.rs`
- ethers-rs 客户端封装
- RPC 连接管理
- 合约交互接口
- Uniswap 集成

## 4. 依赖配置 (Cargo.toml)

```toml
[package]
name = "eth_trade_mcp"
version = "0.1.0"
edition = "2021"

[dependencies]
# 异步运行时
tokio = { version = "1.0", features = ["full"] }

# 以太坊客户端
ethers = { version = "2.0", features = ["rustls"] }

# 精确数值计算
rust_decimal = "1.32"

# JSON 处理
serde = { version = "1.0", features = ["derive"] }
serde_json = "1.0"

# 日志
tracing = "0.1"
tracing-subscriber = "0.3"

# 错误处理
thiserror = "1.0"
anyhow = "1.0"

# HTTP 客户端
reqwest = { version = "0.11", features = ["json"] }

# 环境变量
dotenv = "0.15"

[dev-dependencies]
# 测试框架
tokio-test = "0.4"
```

## 5. 环境变量配置

### `.env.example`
```bash
# 以太坊 RPC 节点 URL
ETHEREUM_RPC_URL=https://mainnet.infura.io/v3/YOUR_PROJECT_ID

# 钱包私钥（用于交易签名）
PRIVATE_KEY=0x1234567890abcdef...

# CoinGecko API 密钥（可选，用于价格查询）
COINGECKO_API_KEY=your_api_key_here
```

## 6. 模块依赖关系

```
main.rs
├── config.rs
├── mcp/server.rs
│   └── mcp/tools.rs
│       ├── ethereum/client.rs
│       ├── wallet.rs
│       └── error.rs
└── error.rs
```

## 7. 编码规范

### 7.1 函数规范
- 每个函数必须有文档注释
- 函数长度不超过 50 行
- 参数和返回值类型明确
- 错误处理完整

### 7.2 模块规范
- 每个模块有清晰的职责
- 公共接口最小化
- 内部实现隐藏
- 依赖关系简单

### 7.3 注释规范
```rust
/// 获取指定地址的 ETH 余额
/// 
/// # 参数
/// * `address` - 要查询的以太坊地址
/// 
/// # 返回值
/// * `Result<Decimal, EthTradeError>` - 余额（以 ETH 为单位）或错误
/// 
/// # 示例
/// ```
/// let balance = get_eth_balance("0x742d35Cc6634C0532925a3b8D4C9db96c4b4d8b").await?;
/// ```
pub async fn get_eth_balance(address: &str) -> Result<Decimal, EthTradeError> {
    // 实现代码
}
```

## 8. 测试结构

### 8.1 单元测试
- 每个模块的核心函数测试
- 错误处理测试
- 边界条件测试

### 8.2 集成测试
- MCP 协议端到端测试
- 以太坊网络交互测试
- 工具功能完整性测试

## 9. 构建和运行

### 9.1 开发环境
```bash
# 编译项目
cargo build

# 运行测试
cargo test

# 运行程序
cargo run
```

### 9.2 生产环境
```bash
# 优化编译
cargo build --release

# 运行
./target/release/eth_trade_mcp
```

## 10. 核心约束遵循

### 10.1 技术约束
- ✅ 使用 Rust + tokio 异步运行时
- ✅ 使用 ethers-rs 以太坊客户端
- ✅ 手动实现 JSON-RPC 2.0（不使用 rmcp SDK）
- ✅ 使用 tracing 进行日志记录
- ✅ 使用 rust_decimal 进行精确数值计算

### 10.2 功能约束
- ✅ 连接真实以太坊 RPC 节点
- ✅ 获取真实链上数据
- ✅ 构建真实 Uniswap 交易
- ✅ 使用 eth_call 模拟执行（不实际发送）
- ✅ 基本钱包管理（环境变量私钥）

## 11. 项目特点

### 11.1 简化设计
- 最小化模块数量
- 直接的依赖关系
- 清晰的职责分工
- 避免过度抽象

### 11.2 专注核心
- 只实现必需的三个工具
- 不添加额外功能
- 保持代码简洁
- 满足原始需求即可