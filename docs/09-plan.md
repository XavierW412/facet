# 09 · 开发计划与任务清单

**用法**：编码 AI 每次只做一个任务（`T-xx`）。开始前读 `AGENTS.md` 和任务里“参考”列出的章节；完成后对照“验收”逐条自检，更新本文件该任务的状态，提交。

状态：`todo` / `doing` / `done` / `blocked(原因)`。

## 工作量估算

| 阶段 | 任务数 | 编码 AI 会话（约） | 日历时间（你每天抽 1–2 小时测试与把关） |
|---|---|---|---|
| 第一期 Windows MVP（M0–M6） | 31 | 35–50 次 | 3–5 周 |
| 第二期 跨平台（M7–M8） | 9 | 12–18 次 | 2–4 周 |
| 第三期 分享与完善（M9） | 6 | 8–12 次 | 2–3 周 |

最耗时的不是写代码，而是：网关在真实 Clash 下的边界情况、Windows 默认浏览器/焦点问题、三平台打包签名。建议严格按顺序，**M2（网关）完成并通过集成测试前不要做界面**。

费用提醒：macOS 签名公证需 Apple Developer（99 美元/年）；Windows 代码签名证书可选（不签会有 SmartScreen 提示）。

---

## 第一期：Windows MVP

### M0 骨架
| ID | 任务 | 参考 | 验收 | 依赖 | 状态 |
|---|---|---|---|---|---|
| T-01 | 建 Cargo workspace 和全部 crate 空壳、`app/` Tauri 2 + React + Vite（pnpm）、rustfmt/clippy 配置 | 02 §2 §3 | 三平台 `cargo build` 通过；`pnpm tauri dev` 打开空窗口 | — | done |

完成说明：workspace 含 facet-core/gate/platform/doctor/ipc/open/cli 七个 crate 与 `app/src-tauri`；`app/ui` 为 React 19 + TS + Vite + Zustand + i18next 骨架；已配 rustfmt/clippy/MSRV 感知依赖解析（`.cargo/config.toml`）与 pnpm workspace（`pnpm tauri dev` 从仓库根运行）。本机（Linux）`cargo build`/`cargo clippy`/`cargo test` 全绿；应用进程可启动并拉起 vite，但沙箱内 Weston 合成器无法显示窗口，窗口可见性与 macOS/Windows 构建需在 T-02 的 CI 与真机上确认。
| T-02 | GitHub Actions：三平台 build + test + lint；Windows 上额外 `tauri build` 产出 NSIS（currentUser） | 02 §3, 05 Windows | PR 上 CI 全绿，artifacts 里有 Windows 安装包 | T-01 | done |

完成说明：仓库已建在 https://github.com/XavierW412/facet （public），`.github/workflows/ci.yml` 四个作业：rust 矩阵（ubuntu/macos/windows：fmt、clippy -D warnings、test、build --locked）、前端（lint/typecheck/test）、Windows NSIS 打包并上传 artifact（`facet-windows-nsis`，约 1.9MB）。三平台全绿。过程中修掉三个问题：Windows checkout 变 CRLF 导致 fmt 失败（加 `.gitattributes`）、sysinfo 0.3.19 不支持 Windows（升到 0.36.1）、artifact 路径写错（workspace `target/`）。
| T-03 | 日志（tracing，按天滚动 7 天，打码工具函数 `redact_ip/redact_email/redact_path`） | 01 NFR-03 | 单测：打码函数；日志文件生成在 data_local_dir/logs | T-01 | todo |

### M1 核心模型（facet-core，纯逻辑）
| ID | 任务 | 参考 | 验收 | 依赖 | 状态 |
|---|---|---|---|---|---|
| T-04 | 配置模型（serde 结构体 + ts-rs 导出）、加载、全部校验规则、带行号错误 | 02 §5 | 每条校验规则正反例单测；示例 `docs/config.example.toml` 能加载 | T-01 | todo |
| T-05 | 配置写入：toml_edit 保留注释、原子写、备份 20 份；state.json 读写 | 02 §5 | 单测：改一个字段后注释仍在；并发写不损坏 | T-04 | todo |
| T-06 | URL：校验（ValidatedUrl）、拆壳、去跟踪、风险标签 | 04 §6 | 单测覆盖文档中每个拆壳站点、每个参数、每个标签、注入样例 | T-01 | todo |
| T-07 | 规则引擎：四种 kind、来源条件、IDNA、manual/remembered 顺序、记住选择（psl） | 04 §4 | 单测含国际化域名、co.uk 等多级后缀 | T-04 | todo |
| T-08 | 策略判定 `evaluate` | 03 §6 | 每个 kind × 字段缺失 × sticky 有无基准的单测 | T-04 | todo |
| T-09 | 浏览器发现（Windows 实现 + 其它平台的路径表）、读 Local State 发现配置 | 04 §1 | 在 Windows CI 上：找不到 Chrome 时返回明确错误；用夹具目录测 Local State 解析 | T-04 | todo |
| T-10 | `build_args`（Chromium 系） | 04 §2 | 快照测试覆盖所有组合；URL 前必有 `--` | T-06, T-09 | todo |

### M2 网关（facet-gate）
| ID | 任务 | 参考 | 验收 | 依赖 | 状态 |
|---|---|---|---|---|---|
| T-11 | 上游 connector：SOCKS5（域名寻址、认证）、HTTP CONNECT（Basic）；probe | 03 §4 | 08 §2 用例 1、14；MockSocks5 夹具完成 | T-01 | todo |
| T-12 | 入站 HTTP 代理：CONNECT 隧道、absolute-form 转发、回环拒绝、并发上限、活动连接集合 | 03 §3 §9 | 用例 1、11、13 | T-11 | todo |
| T-13 | 出口检测：三个 provider、省配额流程、交叉验证、providers_override（test-hooks） | 03 §5 | MockExitProvider；单测每个 provider 解析（含异常响应） | T-11 | todo |
| T-14 | 闸门状态机 + 定时/probe 调度 + 关闸断连 + 阻断页 + supervisor | 03 §7 §3 | 用例 2–10、15 | T-12, T-13, T-08 | todo |
| T-15 | 端口分配与持久化、网络变化/唤醒检测（通用轮询实现） | 03 §2 §8 | 用例 12；单测：时钟跳变判定 | T-14, T-05 | todo |

### M3 入口与路由
| ID | 任务 | 参考 | 验收 | 依赖 | 状态 |
|---|---|---|---|---|---|
| T-16 | facet-ipc：协议、命名管道/Unix socket 传输 | 02 §4 | 单测：编解码、超长、版本不匹配 | T-01 | todo |
| T-17 | facet-open（Windows）：采集修饰键/来源/光标、AllowSetForegroundWindow、未运行时拉起、失败兜底 | 05 Windows | 手工：常驻未运行时点链接 3s 内弹出选择器 | T-16 | todo |
| T-18 | Windows 注册为浏览器 / 检测默认 / 打开设置 / 卸载清理 | 05 Windows | 手工：系统“默认应用”里出现 Facet；检测结果正确 | T-17 | todo |
| T-19 | 运行实例检测（ok/needs_restart/unsafe）与正常关闭重启 | 04 §3 | 手工 D1、D2；单测：命令行解析与比对 | T-10 | todo |
| T-20 | 路由编排：去重、清理、规则、可用性判断、等待队列、启动 | 04 §4 §5 | 单测（模拟 launcher 与 gate 状态）：FR-302/307/308/311 | T-07, T-10, T-14, T-19 | todo |

### M4 界面
| ID | 任务 | 参考 | 验收 | 依赖 | 状态 |
|---|---|---|---|---|---|
| T-21 | Tauri 后端：命令（CRUD、启动、检测、体检）、事件推送、托盘、预创建隐藏选择器窗口、单实例 | 02 §6 §7, 07 §2.5 | 前端能收到 GateStateChanged；托盘菜单可用 | T-20 | todo |
| T-22 | 前端基础：令牌、深浅色、i18n、布局、导航、Zustand store、ts-rs 类型接入 | 07 §1 §3 | 两种语言切换；深浅色跟随系统 | T-21 | todo |
| T-23 | 选择器页面（全部状态、键盘、等待队列交互、定位与焦点） | 04 §5, 07 §2.1 | 08 B1–B6、B8 | T-22 | todo |
| T-24 | 身份页 + 编辑抽屉（含策略卡片、约束、保存并重启） | 07 §2.2 §2.3 | 不能保存违规组合；保存后网关热更新 | T-22 | todo |
| T-25 | 规则页（含“测试网址”） | 07 §2.2 | 测试网址显示命中规则 | T-22 | todo |
| T-26 | 网络页（上游、闸门面板、校验历史、暂停/恢复、接受新出口） | 07 §2.2 | 08 C1–C4 中界面部分 | T-22 | todo |

### M5 体检、向导、导入、打包
| ID | 任务 | 参考 | 验收 | 依赖 | 状态 |
|---|---|---|---|---|---|
| T-27 | facet-doctor：P0 体检项 + 打码导出 + 体检页 | 06 | 每项有夹具单测；界面修复按钮可用 | T-19, T-14 | todo |
| T-28 | 首次向导（含端口扫描、模板、默认浏览器轮询） | 07 §2.4 | 08 A2–A4 | T-24, T-18 | todo |
| T-29 | 从 BrowserPicker settings.json 与 Chrome 快捷方式导入；创建 Facet 快捷方式；替换旧快捷方式（先备份） | 01 FR-602, 04 §7, 06 D12 | 08 A5 | T-24 | todo |
| T-30 | 设置页、自启动、配置热重载与错误提示 | 07 §2.2, 02 §6 | 08 E4 | T-22 | todo |

### M6 第一期验收
| ID | 任务 | 参考 | 验收 | 依赖 | 状态 |
|---|---|---|---|---|---|
| T-31 | 跑完 08 §3 全部清单，修复问题，写 `CHANGELOG.md` 与用户说明 `docs/user-guide.md`，发布 v0.1.0 | 08 §3 | 清单全勾 | 全部 | todo |

---

## 第二期：跨平台与集成
| ID | 任务 | 参考 | 依赖 |
|---|---|---|---|
| T-32 | macOS：URL 接收、设为默认、进程/关闭、企业策略、自启动、打包签名公证 | 05 macOS | T-31 |
| T-33 | macOS：Apple Event 来源软件 + 修饰键 | 05 macOS | T-32 |
| T-34 | Linux：.desktop、xdg 默认、X11 光标/修饰键、Wayland 降级、AppImage/deb | 05 Linux | T-31 |
| T-35 | 浏览器扩展支持：Brave/Chromium/Vivaldi/自定义路径；Linux flatpak/snap 处理 | 04 §1 | T-31 |
| T-36 | 来源软件规则开放到界面（Windows + mac） | 01 FR-304 | T-33 |
| T-37 | Clash/mihomo 控制接口（只读）：模式、节点显示；专用 listener 片段生成 | 01 FR-208, 03 §11 | T-26 |
| T-38 | 账号守护 D10、时区提示 D11、归档身份数据 | 06, 01 FR-107/108 | T-27 |
| T-39 | CLI `facet`（全部子命令 + --json） | 01 FR-605 | T-27 |
| T-40 | Claude Code Skill（薄封装 CLI，见 `skill/` 目录说明） | 01 FR-606 | T-39 |

## 第三期：分享与完善
| ID | 任务 | 依赖 |
|---|---|---|
| T-41 | Firefox 身份（profile + user.js 写代理） | T-35 |
| T-42 | 配置导出/导入、团队模板 | T-31 |
| T-43 | 浏览器主题色（关闭状态下写 Preferences，带备份） | T-31 |
| T-44 | 无痕打开（Alt）、本地 .html 打开 | T-31 |
| T-45 | 自动更新（签名校验，手动触发为默认） | T-32, T-34 |
| T-46 | Windows 网络变化改为事件驱动；性能打磨达到 NFR-01 | T-31 |
