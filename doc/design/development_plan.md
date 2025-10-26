# Ethereum Trading MCP Server 开发计划

1. 定义服务的接口，包括 get_balance, get_token_price, swap_tokens 等方法。
2. 实现 MCP 服务器，手动实现 JSON-RPC 2.0，处理 JSON-RPC 请求。
3. 实现 get_balance 方法，直接调用以太坊 RPC 获取余额。
4. 实现 get_token_price 方法，调用价格 API 获取实时价格。
5. 实现 swap_tokens 方法，构建 Uniswap 交易并使用 eth_call 模拟执行。
6. 编写测试用例，确保每个方法的正确性。
7. 部署到生产环境，监控性能和日志。
8. 实现代码逻辑的时候，不要用太多的rust特性，参考golang风格；