# 02 · 架构

## 1. 进程与组件

```
任意软件点链接
   │  (系统把 URL 交给默认浏览器)
   ▼
facet-open  ── 极小的启动器（Rust，无 GUI 依赖，冷启动 <20ms）
   │  1. 采集：URL、修饰键状态(Shift/Alt)、前台窗口进程名、光标位置
   │  2. Windows: AllowSetForegroundWindow(ASFW_ANY)
   │  3. 通过本地 IPC 发给常驻进程；连不上就启动 Facet 并重试(最多 3s)
   ▼
Facet 常驻进程（Tauri 2 应用，托盘常驻，开机自启可选）
   ├─ core      配置、身份、规则引擎、URL 处理、浏览器发现、参数构造、启动
   ├─ gate      每个 proxy 身份一个本地网关 + 出口校验 + 状态机
   ├─ platform  各 OS 特有：注册浏览器、默认浏览器检测、进程命令行、网络变化、钥匙串、快捷方式
   ├─ doctor    体检
   └─ UI        选择器窗口（预创建、隐藏）、主窗口、托盘
   │
   ▼
浏览器进程（chrome.exe --user-data-dir=... --proxy-server=http://127.0.0.1:<port> -- <url>）
   │
   ▼
Facet 网关 127.0.0.1:<port>  ──►  上游（Clash 等）──► 网站
```

macOS 上系统直接把 URL 通过 Apple Event 发给已注册的 .app，**不需要** facet-open；facet-open 只用于 Windows、Linux 和桌面入口。

## 2. 技术栈（固定，改动需写 ADR）

| 层 | 选型 | 版本约束 |
|---|---|---|
| 语言 | Rust stable | edition 2021，MSRV 1.80 |
| 桌面框架 | Tauri | 2.x |
| 异步 | tokio | 1.x（full） |
| HTTP 代理入站 | hyper + hyper-util | 1.x |
| 出口检测 HTTP 客户端 | hyper client（走自建上游 connector），rustls | — |
| SOCKS5 出站 | tokio-socks | 0.5.x |
| 配置 | toml + serde | toml 0.8 |
| URL / 公共后缀 | url 2.x、psl 2.x | — |
| 进程信息 | sysinfo | 0.3x |
| 钥匙串 | keyring | 3.x |
| 路径 | directories | 5.x |
| 本地 IPC | interprocess（Windows 命名管道 / Unix socket） | 2.x |
| 日志 | tracing + tracing-appender（按天滚动，保留 7 天） | — |
| 前后端类型共享 | ts-rs（Rust 结构体导出 TS 类型） | — |
| 前端 | React 19 + TypeScript + Vite | — |
| 前端组件 | Radix UI primitives、lucide-react 图标、纯 CSS 变量（无 Tailwind） | — |
| 前端状态 | Zustand | — |
| 前端 i18n | i18next + react-i18next | — |
| 包管理 | pnpm | — |
| 测试 | cargo test、Vitest、Playwright（仅 UI 组件快照，可选） | — |

## 3. 仓库结构

```
facet/
├─ AGENTS.md / CLAUDE.md        编码 AI 的规则
├─ README.md
├─ docs/                        本套设计文档
├─ Cargo.toml                   workspace
├─ crates/
│  ├─ facet-core/               无 IO 副作用优先：配置模型、规则、URL、参数构造、策略判定（纯函数）
│  ├─ facet-gate/               网关、上游 connector、出口检测、状态机
│  ├─ facet-platform/           trait + 各平台实现（cfg(windows)/cfg(target_os="macos")/cfg(target_os="linux")）
│  ├─ facet-doctor/             体检项
│  ├─ facet-ipc/                facet-open ↔ 常驻进程的消息定义与传输
│  ├─ facet-open/               启动器 bin（依赖尽量少：facet-ipc + 平台最小代码）
│  └─ facet-cli/                bin `facet`
├─ app/
│  ├─ src-tauri/                Tauri 后端：组装各 crate、命令、事件、托盘、窗口
│  └─ ui/                       React 前端（picker 与 main 两个入口页面）
├─ assets/                      图标
├─ packaging/                   各平台打包配置、.desktop 模板、Info.plist 片段
└─ .github/workflows/           CI 与发布（Windows 安装包只在 Windows runner 构建）
```

依赖方向：`facet-core` 不依赖任何其它 facet crate；`facet-gate`、`facet-doctor` 依赖 core；`facet-platform` 依赖 core；`app/src-tauri` 和 `facet-cli` 组装全部。`facet-open` 只依赖 `facet-ipc`。

## 4. 本地 IPC 协议（facet-open → Facet，CLI → Facet）

- 端点名：Windows `\\.\pipe\facet-<用户SID 的 sha256 前 12 位>`；Unix `$XDG_RUNTIME_DIR/facet.sock`，无该变量时 `~/.local/state/facet/facet.sock`（mac：`~/Library/Application Support/Facet/facet.sock`）。文件权限 0600。
- 帧格式：4 字节大端长度 + UTF-8 JSON。单条 ≤ 64KB。
- 请求：
```json
{"v":1,"kind":"open_url","url":"https://...","mods":{"shift":false,"alt":false},
 "source":{"exe":"WXWork.exe","bundle_id":null},"cursor":{"x":1200,"y":640},"ts":1733300000000}
{"v":1,"kind":"launch_identity","identity":"clean","url":null}
{"v":1,"kind":"cli","cmd":"doctor","args":{"json":true}}
```
- 响应：`{"v":1,"ok":true}` 或 `{"v":1,"ok":false,"error":{"code":"...","message":"..."}}`。facet-open 收到 ok 即退出，不等待用户选择。
- 版本不匹配（v 不同）：常驻进程返回 `code=version_mismatch`，facet-open 弹系统消息提示重启 Facet。

## 5. 配置文件

位置（`directories` crate 的 config_dir）：
- Windows `%APPDATA%\Facet\config.toml`
- macOS `~/Library/Application Support/Facet/config.toml`
- Linux `~/.config/facet/config.toml`

运行状态（非用户编辑）：同目录 `state.json`；日志：data_local_dir 下 `logs/`；isolated 身份默认数据目录：data_local_dir 下 `profiles/<id>/`。

完整示例见 `docs/config.example.toml`。Schema（Rust 为准，以下为说明）：

```toml
schema = 1                       # 必填；不认识的更高版本 → 只读模式打开并提示升级

[settings]
language = "zh-CN"               # zh-CN | en
autostart = true
picker_position = "cursor"       # cursor | center
picker_click_outside = "cancel"  # cancel | keep
strip_tracking = true
unwrap_redirects = true
check_interval_secs = 120        # 30..=900
auto_reopen = true
log_full_urls = false

[[upstreams]]
id = "clash"
kind = "socks5"                  # socks5 | http | https(P1)
host = "127.0.0.1"
port = 7897
username = ""                    # 可空
password_ref = ""                # 钥匙串条目名，不存明文

[[identities]]
id = "clean"                     # ^[a-z0-9][a-z0-9-]{0,31}$，创建后不可改
name = "Clean"
color = "#1f7a4d"
glyph = "净"                      # 1 个字符
browser = "chrome"               # chrome | edge | brave | chromium | vivaldi | firefox(P2) | custom
browser_path = ""                # 仅 custom 或用户覆盖
isolation = "isolated"           # shared | isolated
profile_dir = ""                 # shared 时必填：如 "Default"、"Profile 1"
data_dir = ""                    # isolated 时可空 = 默认 profiles/<id>
extra_args = ["--lang=en-US"]
forbid_accounts = []
  [identities.network]
  mode = "proxy"                 # system | direct | proxy
  upstream = "clash"             # mode=proxy 必填
  on_fail = "block"              # block | warn | log
    [identities.network.exit]
    kind = "any"                 # any | match | fixed | sticky
    countries = []               # ISO-3166 alpha-2，大写
    asns = []                    # 整数
    cidrs = []                   # "1.2.3.0/24"
    ips = []                     # fixed 用

[[rules]]
id = "r-1"                       # 自动生成
kind = "domain"                  # domain | host | glob | regex
pattern = "corp.example.com"
source_exe = ""                  # 可选，大小写不敏感（Windows）
source_bundle = ""               # 可选（macOS）
identity = "work"
origin = "manual"                # manual | remembered
enabled = true
```

**校验规则**（加载时执行，错误带行号）：
- identity.id 唯一；rules.identity 指向存在的身份；upstream 引用存在。
- `network.mode != "system"` ⇒ `isolation == "isolated"`（FR-105）。
- `exit.kind == "match"` ⇒ countries/asns/cidrs 至少一个非空；`fixed` ⇒ ips 非空。
- extra_args 不得包含受管参数：`--user-data-dir --profile-directory --proxy-server --no-proxy-server --proxy-pac-url --proxy-auto-detect --host-resolver-rules --force-webrtc-ip-handling-policy`；危险参数 `--no-sandbox --remote-debugging-port --remote-debugging-pipe --disable-web-security --load-extension` 需要 `[identities.unsafe] allow = true` 才可保存。
- regex 规则编译失败 → 该规则禁用并报错，不影响其它规则。

**写入**：先写 `config.toml.tmp` 再原子 rename；写入前把旧文件复制到 `backups/config-<时间>.toml`，保留最近 20 份。界面保存时保留用户手写的注释（使用 `toml_edit` 做增量修改，而非整体重写）。

**state.json**：
```json
{"schema":1,
 "gate_ports":{"clean":41237},
 "sticky":{"clean":{"country":"JP","asn":2516,"since":"2026-12-04T10:00:00Z"}},
 "last_choice":{"host:docs.example.com":"work"},
 "first_run_done":true}
```

## 6. 常驻进程内部

- 一个 tokio runtime（Tauri 自带）。各模块通过 `tokio::sync::broadcast` 事件总线通信，事件类型：`GateStateChanged{identity, state}`、`ExitChanged`、`ConfigReloaded`、`InstanceStateChanged`、`NetworkChanged`、`OpenRequest`。
- UI 订阅事件，通过 Tauri event 推给前端；前端只读快照 + 发命令，不持有业务逻辑。
- 配置热重载：`notify` crate 监听 config.toml，去抖 300ms。重载时：新增 proxy 身份 → 启动网关；删除 → 停网关；上游或策略变 → 网关进入 Checking 并重新校验（不换端口）。

## 7. 选择器窗口

- 启动时创建、隐藏、无装饰、置顶、不在任务栏显示。收到 open_url → 更新内容 → 定位 → show + focus。
- 关闭只 hide，不销毁。
- 前端渲染选择器所需数据（身份列表、状态）始终在内存里，show 时不做任何 IO。

## 8. 错误处理原则

1. 任何影响“是否放行流量”的错误路径都默认关闸（NFR-02）。
2. 网关任务 panic → supervisor 重启该网关（同端口），期间连接被拒绝；1 分钟内连续 3 次 panic → 该身份标记 error 状态，停止自动重启，通知用户。
3. 用户可见错误统一结构：`code`（稳定的机器码，如 `gate.upstream_unreachable`）、`message`（i18n key）、`detail`（可选）、`actions`（可执行修复）。
