//! Facet 本地 IPC。
//!
//! 定义 `facet-open` / `facet-cli` 与常驻进程之间的消息与帧格式，
//! 以及 Windows 命名管道 / Unix socket 两种传输（见 `docs/02-architecture.md` §4）。
//!
//! 任务 T-01 只建立骨架，具体实现见 T-16。

/// 本 crate 的语义化版本。
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
