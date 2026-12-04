//! Facet 桌面应用后端库（Tauri 2）。
//!
//! 任务 T-01 只提供最小骨架：一个空的主窗口。

/// 应用名称，显示在窗口标题与托盘中。
pub const APP_NAME: &str = "Facet";

/// 启动 Tauri 应用。
///
/// # Errors
///
/// Tauri 运行期无法初始化（无可用显示环境、事件循环启动失败等）时返回错误。
pub fn run() -> anyhow::Result<()> {
    tauri::Builder::default()
        .run(tauri::generate_context!())
        .map_err(|err| anyhow::anyhow!("启动 Tauri 应用失败: {err}"))
}
