//! 构建脚本：生成 Tauri 上下文需要的资源与配置。

use std::fs;
use std::path::PathBuf;

/// 前端产物目录（相对 `app/src-tauri`），与 `tauri.conf.json` 的 `frontendDist` 一致。
const FRONTEND_DIST: &str = "../ui/dist";

fn main() {
    // 前端产物变化时重新编译（资源在编译期内嵌）。
    println!("cargo:rerun-if-changed={FRONTEND_DIST}/index.html");
    tauri_build::build();
    ensure_frontend_dist();
}

/// 保证前端产物目录存在。
///
/// `cargo build` 需要 `frontendDist` 目录存在（Tauri 在编译期把资源嵌入二进制）。
/// 在没有前端产物时写入一个占位页面，保证三平台都能直接 `cargo build`；
/// 真正的构建由 `pnpm tauri build` 的 `beforeBuildCommand` 生成并覆盖。
fn ensure_frontend_dist() {
    let dist = PathBuf::from(FRONTEND_DIST);
    if dist.join("index.html").exists() {
        return;
    }
    if fs::create_dir_all(&dist).is_err() {
        return;
    }
    let placeholder = "<!doctype html>\n<html lang=\"zh-CN\">\n<head>\n<meta charset=\"utf-8\" />\n<title>Facet</title>\n</head>\n<body>\n<p>Facet 前端尚未构建，请先运行 <code>pnpm -C app/ui build</code>。</p>\n</body>\n</html>\n";
    let _ = fs::write(dist.join("index.html"), placeholder);
}
