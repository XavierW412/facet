//! `facet-open`：极小的启动器。
//!
//! 职责（见 `docs/04-launch-and-routing.md`）：
//! 1. 采集 URL、修饰键状态、来源进程与光标位置；
//! 2. 通过本地 IPC 发给常驻进程；
//! 3. 常驻进程不在时拉起 Facet 并重试（最多 3s）。
//!
//! 任务 T-01 只建立骨架，真正的采集与转发在 T-17 实现。

fn main() {
    println!("facet-open {}", env!("CARGO_PKG_VERSION"));
}
