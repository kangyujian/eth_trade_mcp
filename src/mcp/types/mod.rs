/// 通用MCP类型定义
pub mod common;
/// 余额查询相关类型
pub mod balance;
/// 价格查询相关类型
pub mod price;
/// 代币交换相关类型
pub mod swap;

// 重新导出所有公共类型，方便外部使用
pub use common::*;
pub use balance::*;
pub use price::*;
pub use swap::*;