# swap_tokens 工具实现任务

## 任务描述

实现 `swap_tokens` 工具，用于模拟 Uniswap 代币交换操作。

## 功能要求

**`swap_tokens`** - Execute a token swap on Uniswap V2 or V3
- **输入**: from_token, to_token, amount, slippage tolerance
- **输出**: 模拟结果（预估输出和 gas 费用）
- **重要**: 构建真实的 Uniswap 交易并提交到区块链进行模拟（使用 `eth_call` 或类似方法）。交易不应在链上执行。

## 开发规范

1. **实现位置**: 在 `src/tools/swap/` 目录下实现
2. **接口定义**: 
   - 输入: `SwapTokensRequest`
   - 输出: `SwapTokensResponse`
3. **技术要求**:
   - 构建真实的 Uniswap V2/V3 交换交易
   - 使用 RPC 方法进行模拟
   - 实现基本钱包管理（通过环境变量或配置文件的私钥）
4. **测试要求**: 编写对应的单元测试和集成测试

## 实现约束

- 使用真实的 Uniswap 合约地址和 ABI
- 交易签名但不执行上链
- 使用 `eth_call` 进行交易模拟
- 正确计算滑点和 gas 费用
- 支持 Uniswap V2 和 V3 协议
