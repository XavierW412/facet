# 04 · 启动浏览器、链接路由、选择器、URL 处理

## 1. 浏览器发现

每次启动身份时重新解析路径（浏览器更新/移动后不坏），结果在内存缓存 60s。

| browser | Windows（按顺序找第一个存在的） | macOS | Linux（`which` 顺序） |
|---|---|---|---|
| chrome | `%ProgramFiles%\Google\Chrome\Application\chrome.exe`、`%ProgramFiles(x86)%\...`、`%LOCALAPPDATA%\Google\Chrome\Application\chrome.exe`；再查注册表 `HKLM/HKCU\SOFTWARE\Microsoft\Windows\CurrentVersion\App Paths\chrome.exe` | `/Applications/Google Chrome.app/Contents/MacOS/Google Chrome`、`~/Applications/...` | `google-chrome-stable`、`google-chrome` |
| edge | `%ProgramFiles(x86)%\Microsoft\Edge\Application\msedge.exe`、`%ProgramFiles%\...`；App Paths `msedge.exe` | `/Applications/Microsoft Edge.app/Contents/MacOS/Microsoft Edge` | `microsoft-edge-stable`、`microsoft-edge` |
| brave (P1) | `...\BraveSoftware\Brave-Browser\Application\brave.exe` | `/Applications/Brave Browser.app/Contents/MacOS/Brave Browser` | `brave-browser` |
| chromium (P1) | 仅 custom | `/Applications/Chromium.app/Contents/MacOS/Chromium` | `chromium`、`chromium-browser` |
| vivaldi (P1) | `%LOCALAPPDATA%\Vivaldi\Application\vivaldi.exe` | `/Applications/Vivaldi.app/Contents/MacOS/Vivaldi` | `vivaldi-stable` |

Linux 上 snap/flatpak 版 Chrome：flatpak 用 `flatpak run com.google.Chrome`，作为特殊 launcher 处理（P1）；snap 版的 `--user-data-dir` 必须在 `~/snap/...` 下，校验时提示（P1）。

**主数据目录**（shared 身份、发现配置用）：
- Chrome：Win `%LOCALAPPDATA%\Google\Chrome\User Data`；mac `~/Library/Application Support/Google/Chrome`；Linux `~/.config/google-chrome`
- Edge：Win `%LOCALAPPDATA%\Microsoft\Edge\User Data`；mac `~/Library/Application Support/Microsoft Edge`；Linux `~/.config/microsoft-edge`

**发现配置**：读 `<主数据目录>/Local State`（JSON），遍历 `profile.info_cache`：键 = 目录名，`name` = 显示名，`user_name` = 登录账号（可能为空）。忽略 `Guest Profile`、`System Profile`。读取失败（Chrome 正在写）→ 200ms 后重试 3 次。

## 2. 参数构造（纯函数，facet-core，必须有完整单元测试）

```rust
pub fn build_args(identity: &Identity, ctx: &LaunchCtx, url: Option<&ValidatedUrl>) -> Vec<OsString>
```
顺序固定（便于测试和实例比对）：

1. 隔离：
   - shared → `--profile-directory=<profile_dir>`
   - isolated → `--user-data-dir=<绝对路径>`（规范化：Windows 统一反斜杠、去尾部分隔符）
2. 网络：
   - system → 无
   - direct → `--no-proxy-server`
   - proxy → `--proxy-server=http://127.0.0.1:<port>`、`--host-resolver-rules=MAP * ~NOTFOUND , EXCLUDE localhost , EXCLUDE 127.0.0.1`、`--force-webrtc-ip-handling-policy=disable_non_proxied_udp`
3. isolated 额外：`--no-first-run`、`--no-default-browser-check`
4. 无痕（Alt）：Chrome/Brave/Chromium/Vivaldi `--incognito`；Edge `--inprivate`
5. `extra_args`（已通过校验）
6. 有 URL 时：`--` 然后 URL（`--` 让 Chromium 停止解析开关，防注入）

Firefox（P2）另写 `build_args_firefox`：`-P`/`-profile <dir>`、`-no-remote`，代理通过在 profile 的 `user.js` 写 `network.proxy.*` 实现，留待 P2 设计。

**启动**：`std::process::Command`，不继承控制台（Windows `CREATE_NO_WINDOW` + `DETACHED_PROCESS`），工作目录 = 浏览器所在目录，stdin/out/err 全部 null。macOS 直接执行 .app 内的二进制（不用 `open -a`，因为 `open` 会把参数丢给已运行实例的方式不可控）。

## 3. 运行实例检测（FR-401/402）

用 `sysinfo` 枚举进程（刷新只取进程名和命令行），只看浏览器可执行文件名匹配的进程，且命令行**不含** `--type=`（主进程）。

- isolated 身份：主进程命令行中 `--user-data-dir` 规范化后等于身份数据目录（Windows 比较不区分大小写）。
- shared 身份：主进程命令行**没有** `--user-data-dir`（即主数据目录）。shared 身份无法精确知道哪个配置在运行，只报告“主数据目录有实例在运行”。

实例状态：
| 状态 | 条件 | 行为 |
|---|---|---|
| `not_running` | 无匹配主进程 | 正常启动 |
| `ok` | 运行中，且网络相关参数与 `build_args` 第 2 步完全一致 | 正常（Chrome 会把新 URL 交给已运行实例） |
| `needs_restart` | 运行中，网络参数不同（例如端口变了、策略改了） | 选择器里显示“需重启生效”；用户确认后重启 |
| `unsafe` | proxy 身份的数据目录被一个**没有** `--proxy-server=http://127.0.0.1:<本身份端口>` 的进程占用 | 禁止向它发 URL；红色提示“请关闭这个窗口后重新打开” |

另外检查数据目录锁：Windows `<dir>\lockfile`、Unix `<dir>/SingletonLock` 存在但找不到进程 → 视为残留，忽略。

**重启**：Windows 对该进程的所有顶层窗口发 `WM_CLOSE`；macOS 对 pid 发 Apple Event quit（P1，先用 `SIGTERM`）；Linux `SIGTERM`。等待最长 10s，期间轮询；超时则提示用户手动关闭，**不**强杀（强杀可能丢失会话数据）。退出后按新参数启动，并带上原本要打开的 URL。

## 4. 路由

```
收到 OpenRequest(url, mods, source, cursor)
 1. URL 校验与规范化（§6）。失败 → 选择器显示错误并只提供“复制原文”
 2. 去重：同一规范化 URL 1000ms 内只处理一次
 3. URL 清理：拆跳转壳 → 去跟踪参数（按设置）
 4. mods.shift → 跳到 7
 5. 规则匹配：rules 中 enabled 的，manual 在前、remembered 在后，各自按列表顺序，首个命中
 6. 命中身份 H：
      若 H 可用（见下）→ 启动 H，结束
      否则 → 7，并预选 H、显示原因（FR-308）
 7. 显示选择器
```
“可用”= 浏览器能找到 && 实例状态不是 `unsafe` && （非 proxy 身份 || 闸门 Open 或 kind=any 的 Checking）。

### 规则匹配语义
- `domain`：host 等于 pattern 或以 `.pattern` 结尾。pattern 小写、去掉前导点。
- `host`：host 完全相等。
- `glob`：对 `host + path` 匹配，`*` 匹配除 `/` 外任意字符，`**` 匹配任意字符。用 `globset`。
- `regex`：对完整规范化 URL，用 `regex` crate（无回溯，安全），编译失败的规则禁用。
- `source_exe` / `source_bundle` 非空 → 还必须来源匹配（AND）。
- host 比较前做 IDNA 转 ASCII 小写。

### 记住选择（FR-306）
用 `psl` 取可注册域名（如 `docs.a.example.co.uk` → `example.co.uk`），生成 `kind=domain, origin=remembered`。已存在同 pattern 的 remembered 规则 → 更新其 identity。

## 5. 选择器

### 内容
- 顶部：来源软件名（若有）；URL 一行或两行，域名加粗，超长中间省略，悬停/展开看全文；风险标签（§6.3）。
- 身份列表：颜色方块 + 字、名称、状态行、快捷键编号。状态行文案：
  - system：“跟随系统”
  - direct：“直连”
  - proxy Open：“经代理 · 出口 JP · 正常”
  - proxy Checking：“正在检测出口…”
  - proxy Closed：“出口 SG，不在允许列表 · 已阻断” / “无法确认出口 · 已阻断”
  - UpstreamDown：“代理未连接（127.0.0.1:7897）”
  - 实例 needs_restart：追加“需重启生效”
- 底部：☐ 以后这个网站都用它；☐ 去掉跟踪参数（显示将去掉几个）；复制链接。

### 交互
| 操作 | 结果 |
|---|---|
| 1–9 / 点击 | 选中身份；可用 → 启动并关闭选择器；不可用 → 展开该行的三个选项（恢复后自动打开 / 复制链接 / 取消） |
| ↑↓ | 移动高亮 |
| Enter | 打开高亮项（初始高亮 = 规则预选 > 该 host 上次选择 > 列表第一个可用身份） |
| Esc | 关闭，不打开 |
| Ctrl/Cmd+C | 复制（清理后的）URL，显示“已复制”，不关闭 |
| Ctrl/Cmd+R | 勾选/取消“以后都用它” |
| 点击外部 | 按设置：取消（默认）或保持 |

- 窗口宽 400px，高度随身份数（最多显示 9 个，超出滚动）。出现位置：光标右下方 12px，超出该屏幕工作区则翻转/夹紧；`picker_position=center` 时居中于光标所在屏幕。
- 出现动画 ≤120ms 的不透明度+轻微位移；`prefers-reduced-motion` 时无动画。

### 等待队列（FR-307）
- 每条：url、identity、创建时间。闸门转 Open → 按顺序启动并通知“已打开”。5 分钟超时 → 通知“未打开，链接已复制”并复制到剪贴板。
- 托盘菜单显示等待数量，可逐条取消。

## 6. URL 处理（facet-core，纯函数）

### 6.1 校验（安全关键，NFR-04）
1. 去除首尾空白和 C0 控制字符；长度 > 16384 → 拒绝（提示“链接过长，已复制”并复制）。
2. 用 `url::Url::parse`；失败 → 拒绝。
3. scheme 只允许 `http`、`https`（P2 加 `file` 且只允许 .html/.htm）。
4. 原始字符串以 `-` 开头 → 拒绝（即使 parse 成功）。
5. 输出 `ValidatedUrl`（newtype，只能由此函数构造），`build_args` 只接受该类型。

### 6.2 清理
- 拆壳（最多递归 3 层，只接受解出来的 http/https）：
  - `*.safelinks.protection.outlook.com/?url=`
  - `www.google.*/url?q=` 或 `url=`
  - `l.facebook.com/l.php?u=`、`lm.facebook.com/l.php?u=`
  - `out.reddit.com/...?url=`
  - `www.youtube.com/redirect?q=`
  - `link.zhihu.com/?target=`
  - `link.juejin.cn/?target=`
  - `c.pc.qq.com/middlem.html?pfurl=`（及 `ios.html`）
- 去跟踪参数（精确名或前缀）：`utm_*`、`fbclid`、`gclid`、`dclid`、`gbraid`、`wbraid`、`msclkid`、`mc_eid`、`igshid`、`yclid`、`_hsenc`、`_hsmi`、`mkt_tok`、`vero_id`、`oly_enc_id`、`oly_anon_id`、`rb_clickid`、`s_cid`。**不**去 `spm`、`si`、`ref` 等可能影响功能的参数。
- 清理在选择器里可见（“已去掉 3 个参数”），可点撤销。

### 6.3 风险标签
| 标签 | 条件 |
|---|---|
| 仿冒风险 | host 任一标签以 `xn--` 开头 |
| IP 地址 | host 是 IPv4/IPv6 字面量 |
| 未加密 | scheme = http（且 host 不是回环） |
| 含账号信息 | URL 有 username 或 password（如 `https://google.com@evil.com`） |
| 端口异常 | 显式端口且不是 80/443 |

## 7. 桌面入口（FR-109）
- 入口执行：`facet-open --identity <id>`（无 URL → 打开新窗口）。
- Windows：`.lnk` 到桌面/开始菜单，图标使用 Facet 生成的带颜色和字的 .ico（存 data_local_dir/icons/<id>.ico）。
- macOS：在 `~/Applications/Facet Identities/<name>.app` 生成最小 app 外壳（脚本 + 图标），P1。
- Linux：`~/.local/share/applications/facet-<id>.desktop`，P1。
