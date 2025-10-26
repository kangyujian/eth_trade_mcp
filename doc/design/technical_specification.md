# Ethereum Trading MCP Server 技术方案

## 1. 项目概述

基于 Model Context Protocol (MCP) 的以太坊交易服务器，使用 Rust 实现。为 AI 代理提供三个核心工具：余额查询、价格查询和代币交换模拟。

## 2. 核心功能

严格按照原始需求实现以下三个 MCP 工具：

### 2.1 get_balance
- **输入**: 钱包地址，可选的代币合约地址
- **输出**: 余额信息（包含正确的小数位数）
- **实现**: 直接调用以太坊 RPC 获取链上数据

### 2.2 get_token_price  
- **输入**: 代币地址或符号
- **输出**: USD 或 ETH 价格数据
- **实现**: 调用价格 API 获取实时价格

### 2.3 swap_tokens
- **输入**: from_token, to_token, amount, slippage tolerance
- **输出**: 模拟结果（预估输出和 gas 费用）
- **实现**: 构建真实的 Uniswap 交易，使用 eth_call 模拟执行（不上链）

## 3. 技术栈

### 3.1 必需依赖
- **Rust**: async runtime (tokio)
- **以太坊客户端**: ethers-rs
- **MCP 协议**: 手动实现 JSON-RPC 2.0
- **日志**: tracing
- **数值精度**: rust_decimal

### 3.2 外部服务
- **以太坊 RPC**: Infura/Alchemy 公共端点
- **Uniswap**: V2/V3 协议合约

## 4. 项目结构

```
src/
├── main.rs                 # 程序入口
├── lib.rs                  # 库入口
├── mcp/                    # MCP 协议实现
│   ├── mod.rs
│   ├── server.rs           # MCP 服务器
│   └── tools.rs            # 三个工具实现
├── ethereum/               # 以太坊客户端
│   ├── mod.rs
│   └── client.rs           # RPC 客户端
├── wallet.rs               # 钱包管理
├── config.rs               # 配置管理
└── error.rs                # 错误定义
```

## 5. 核心约束

### 5.1 必须满足的约束
- 连接真实的以太坊 RPC（使用公共端点或 Infura/Alchemy）
- 余额查询必须获取真实的链上数据
- 交换功能：构建真实的 Uniswap V2/V3 交易并使用 RPC 方法模拟
- 交易签名：实现基本钱包管理（通过环境变量或配置文件的私钥）
- 使用 rust_decimal 确保金融精度

### 5.2 实现要点
- **不执行链上交易**：swap_tokens 只模拟，不实际执行
- **真实合约交互**：使用真实的 Uniswap 合约地址和 ABI
- **精确的小数位处理**：正确处理不同代币的 decimals
- **基础错误处理**：提供清晰的错误信息

## 6. 交付要求

### 6.1 工作代码
- Rust 项目能够编译和运行
- `cargo build` 成功编译
- `cargo test` 测试通过

### 6.2 README 文档
- 设置说明（依赖、环境变量、运行方法）
- MCP 工具调用示例（JSON 请求/响应）
- 设计决策说明（3-5 句话描述方法）
- 已知限制或假设

### 6.3 测试
- 演示核心功能的测试用例
- 单元测试覆盖主要功能
- 集成测试验证端到端流程

## 7. 配置示例

### 7.1 环境变量
```bash
# 以太坊 RPC
ETH_RPC_URL=https://mainnet.infura.io/v3/YOUR_PROJECT_ID

# 钱包私钥
WALLET_PRIVATE_KEY=0x...

# 服务配置
MCP_SERVER_PORT=3000
```

### 7.2 Cargo.toml 核心依赖
```toml
[dependencies]
tokio = { version = "1.0", features = ["full"] }
ethers = "2.0"
serde = { version = "1.0", features = ["derive"] }
serde_json = "1.0"
rust_decimal = "1.0"
tracing = "0.1"
anyhow = "1.0"
```