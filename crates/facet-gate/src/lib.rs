//! Facet 本地网关。
//!
//! 每个 `proxy` 身份一个本地 HTTP 代理：入站接收浏览器的 CONNECT / absolute-form 请求，
//! 出站经身份的上游（SOCKS5 / HTTP CONNECT）转发，出口检测与闸门状态机在此实现
//! （见 `docs/03-network-gate.md`）。
//!
//! 任务 T-01 只建立骨架，具体实现见 T-11 ~ T-15。

/// 本 crate 的语义化版本。
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
