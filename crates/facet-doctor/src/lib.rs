//! Facet 体检。
//!
//! 提供一组可自动执行的诊断项（见 `docs/06-doctor.md`），每项产出结构化结果，
//! 支持打码导出。
//!
//! 任务 T-01 只建立骨架，具体实现见 T-27。

/// 本 crate 的语义化版本。
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
