# get_token_price 工具实现任务

## 任务描述

实现 `get_token_price` 工具，用于获取代币的实时价格信息。

## 功能要求

**`get_token_price`** - Get current token price in USD or ETH
- **输入**: 代币地址或符号
- **输出**: 价格数据（USD 或 ETH 价格）

## 开发规范

1. **实现位置**: 在 `src/tools/get_token_price/` 目录下实现
2. **接口定义**: 
   - 输入: `GetTokenPriceRequest`
   - 输出: `GetTokenPriceResponse`
3. **技术要求**:
   - 调用真实的公开免费 HTTP 接口获取价格
   - 支持通过代币地址或符号查询
   - 返回 USD 和 ETH 价格
4. **测试要求**: 编写对应的单元测试和集成测试

## 实现约束

- 使用 reqwest 库进行 HTTP 请求
- 使用 rust_decimal 确保价格精度
- 支持主流价格 API（如 CoinGecko）
- 错误处理要完整和清晰
- 处理 API 限流和网络异常