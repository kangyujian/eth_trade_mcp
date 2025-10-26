//! Swap 模块
//! 
//! 提供代币交换功能，支持 Uniswap V2 协议
//! 
//! # 模块结构
//! - `constants`: 常量定义和 ABI
//! - `utils`: 工具函数
//! - `gas_estimation`: Gas 估算功能
//! - `swap_tokens`: 主要的交换逻辑

pub mod constants;
pub mod utils;
pub mod gas_estimation;
pub mod swap_tokens;

#[cfg(test)]
pub mod swap_tokens_test;

// 重新导出主要功能
pub use swap_tokens::swap_tokens;