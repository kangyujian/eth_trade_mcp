# get_balance 工具实现任务

## 任务描述

实现 `get_balance` 工具，用于查询以太坊钱包的余额信息。

## 功能要求

**`get_balance`** - Query ETH and ERC20 token balances
- **输入**: 钱包地址，可选的代币合约地址
- **输出**: 余额信息（包含正确的小数位数）

## 开发规范

1. **实现位置**: 在 `src/tools/get_balance/` 目录下实现
2. **接口定义**: 
   - 输入: `GetBalanceRequest`
   - 输出: `GetBalanceResponse`
3. **技术要求**:
   - 必须连接真实的以太坊 RPC 节点
   - 余额查询必须获取真实的链上数据
   - 正确处理不同代币的小数位数
4. **测试要求**: 编写对应的单元测试和集成测试

## 实现约束

- 使用 ethers-rs 库进行以太坊交互
- 使用 rust_decimal 确保数值精度
- 支持 ETH 和 ERC20 代币余额查询
- 错误处理要完整和清晰