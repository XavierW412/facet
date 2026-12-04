//! Facet 桌面应用后端（Tauri 2）。
//!
//! 常驻进程负责组装各 crate：配置、规则、网关、平台适配、体检，
//! 并向前端推送事件（见 `docs/02-architecture.md` §6）。
//!
//! 任务 T-01 只建立骨架：能启动、能打开一个空窗口。
//! 命令、事件、托盘、选择器窗口在 T-21 ~ T-26 实现。

use facet_app::run;

/// 桌面应用入口。
fn main() {
    if let Err(err) = run() {
        // 启动早期的不可恢复错误：进程即将退出，只能回退到标准错误输出。
        eprintln!("Facet 启动失败: {err:#}");
        std::process::exit(1);
    }
}
