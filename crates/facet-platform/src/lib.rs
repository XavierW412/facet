//! Facet 平台适配层。
//!
//! 平台相关代码只允许出现在本 crate，并用 `#[cfg(...)]` 分隔；
//! 未实现的平台返回 [`PlatformError::Unsupported`]，三个平台都必须能编译
//! （见 `docs/05-platform.md`）。
//!
//! 任务 T-01 只建立骨架，具体实现见 T-09、T-17、T-18。

use thiserror::Error;

/// 平台适配层的错误类型。
#[derive(Debug, Error)]
pub enum PlatformError {
    /// 当前平台尚未实现该能力。
    #[error("该功能在当前平台不受支持: {0}")]
    Unsupported(&'static str),
    /// 其它平台相关错误。
    #[error("平台错误: {0}")]
    Other(String),
}

/// 本 crate 的语义化版本。
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
