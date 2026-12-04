//! `facet`：命令行工具。
//!
//! 子命令与 `--json` 输出在 T-39 实现（见 `docs/01-PRD.md` FR-605）。

use clap::Parser;

/// Facet 命令行入口。
#[derive(Debug, Parser)]
#[command(name = "facet", version, about = "Facet 浏览器分身 CLI")]
struct Cli {
    /// 保留给子命令的占位参数。
    #[arg(value_name = "ARGS", trailing_var_arg = true)]
    args: Vec<String>,
}

fn main() {
    let cli = Cli::parse();
    if !cli.args.is_empty() {
        println!("facet: 子命令尚未实现（将在 T-39 提供）");
    }
}
