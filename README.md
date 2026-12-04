# Facet · 浏览器分身

一个跨平台桌面应用：把浏览器分成多个互相隔离的身份（个人 / 公司 / 走代理的干净环境……），点任何链接时选择用哪个身份打开，并为每个身份执行用户选择的网络策略——跟随系统、强制直连、必须走代理、代理且出口满足条件、固定出口 IP。网络不符合策略时**直接断网，绝不悄悄直连**。

当前状态：**编码中**（T-01 骨架完成：Cargo workspace + Tauri 2 + React 前端）。

## 文档索引

| 文件 | 内容 | 谁要读 |
|---|---|---|
| [AGENTS.md](AGENTS.md) | 编码 AI 的工作流程和硬性规则 | 编码 AI 每次必读 |
| [docs/01-PRD.md](docs/01-PRD.md) | 需求：目标、非目标、FR/NFR 编号 | 所有人 |
| [docs/02-architecture.md](docs/02-architecture.md) | 进程、技术栈、仓库结构、IPC、配置 schema | 编码 AI |
| [docs/03-network-gate.md](docs/03-network-gate.md) | 本地网关、出口检测、闸门状态机（核心） | 编码 AI |
| [docs/04-launch-and-routing.md](docs/04-launch-and-routing.md) | 浏览器发现、启动参数、运行实例、路由、选择器、URL 安全 | 编码 AI |
| [docs/05-platform.md](docs/05-platform.md) | Windows / macOS / Linux 的具体实现 | 编码 AI |
| [docs/06-doctor.md](docs/06-doctor.md) | 体检项 | 编码 AI |
| [docs/07-ui.md](docs/07-ui.md) | 界面、设计令牌、向导、托盘、文案 | 编码 AI |
| [docs/08-testing.md](docs/08-testing.md) | 自动化测试和手工验收清单 | 编码 AI、你（验收） |
| [docs/09-plan.md](docs/09-plan.md) | 任务清单（T-01…T-46）、依赖、估算 | 你 + 编码 AI |
| [docs/DECISIONS.md](docs/DECISIONS.md) | 关键决策和理由 | 想改设计时 |
| [docs/config.example.toml](docs/config.example.toml) | 配置示例 | — |

## 怎么交给别的 AI 编码

1. 把整个目录放进一个 git 仓库（建议推到 GitHub，CI 需要 Windows runner）。
2. 每次开新会话，给编码 AI 这句话：

   > 阅读 AGENTS.md，按其中流程完成 docs/09-plan.md 中下一个可做的任务。完成后告诉我需要我手动验证什么。

3. 你负责：在 Windows 真机上按它说的验收清单编号手动测试；遇到它在 `docs/DECISIONS.md` 里提出的 `Proposed` 决策时拍板。
4. 一个任务一个提交，出问题就回退那个提交。

## 本地开发

依赖：Rust stable（MSRV 1.80）、Node 20+、pnpm、Linux 需 `webkit2gtk-4.1` 等 Tauri 系统依赖。

```bash
pnpm install                 # 安装前端依赖（根目录 pnpm workspace）
pnpm tauri dev               # 启动桌面应用（vite dev server + Tauri）
pnpm -C app/ui lint          # 前端 lint / typecheck / test
cargo fmt --all
cargo clippy --all-targets -- -D warnings
cargo test --workspace
```

目录：`crates/` 为各 Rust crate，`app/src-tauri` 为 Tauri 后端，`app/ui` 为 React 前端。

## 背景

本项目取代原来的做法：PowerShell Skill（`~/.claude/skills/chrome-identities`）+ 桌面快捷方式 + BrowserPicker。原 Skill 在第一期完成前继续可用。
