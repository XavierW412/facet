# 08 · 测试与验收

## 1. 自动化测试（CI 必跑，三平台）

| 层 | 内容 | 要求 |
|---|---|---|
| facet-core 单元 | 配置解析与校验（每条校验规则一个正例一个反例）、`build_args`（每种隔离×网络×无痕组合的快照）、URL 校验/清理/拆壳/风险标签、规则匹配、`evaluate` 策略判定（每个 kind × 字段缺失） | 覆盖率 ≥ 90% |
| facet-gate 集成 | 见 §2 | 全部通过 |
| facet-ipc | 帧编解码、超长帧拒绝、版本不匹配 | — |
| facet-doctor | 用临时目录伪造 `Local State`、扩展 manifest、快捷方式 | — |
| 前端 | Vitest：状态文案映射、键盘交互（picker） | — |
| lint | `cargo fmt --check`、`cargo clippy --all-targets -- -D warnings`、`pnpm lint`、`pnpm typecheck` | 0 警告 |

## 2. 网关集成测试（不依赖外网）

测试夹具（`crates/facet-gate/tests/support/`）：
- `MockSocks5`：本地 SOCKS5 服务器，可配置：需要认证、拒绝连接、延迟、在第 N 个连接后“宕机”。
- `MockTarget`：本地 HTTP/HTTPS 目标（自签证书），回显请求。
- `MockExitProvider`：本地 HTTP 服务，返回可在测试中动态修改的 cf_trace / ipinfo / ipsb 响应。检测服务的 URL 在测试中通过 `GateConfig.providers_override` 注入（生产代码中该字段只能由测试 feature 打开：`#[cfg(any(test, feature = "test-hooks"))]`）。

用例（每个一个 test fn）：
1. `any` 策略：上游通 → CONNECT 成功、数据双向正确。
2. 上游宕机 → 3 次 probe 后 UpstreamDown，新 CONNECT 得 502，`X-Facet-Reason: gate.upstream_down`。
3. `match countries=[JP]`：provider 返回 JP → Open；改为 SG → 下次校验后 Closed，**活动隧道被断开**（客户端读到 EOF）。
4. 同上，改回 JP → 自动 Open（auto_reopen=true）；auto_reopen=false 时保持 Closed。
5. `match` 启动初期 Checking 时 CONNECT 被拒绝。
6. 所有 provider 失败：Open 状态需连续 3 次才 Closed；Checking 状态保持拒绝。
7. `sticky`：首次写入基准；ASN 变化 → Closed；`accept_exit` → 新基准 + Open。
8. `fixed`：IP 不在列表 → Closed。
9. 明文 HTTP 在 Closed 时返回 503 阻断页且不含外部资源。
10. 网络变化事件 → 立即 Checking（strict 策略拒绝新连接，不断旧连接）。
11. 回环目标被拒 403。
12. 端口持久化：停止网关再启动，端口相同。
13. 超过 512 并发连接 → 503。
14. SOCKS5 使用域名地址类型（MockSocks5 断言收到 ATYP=0x03）。
15. 网关任务内部注入 panic（test-hooks）→ supervisor 重启同端口，期间连接被拒绝。

## 3. 手工验收清单（第一期，Windows 10 与 Windows 11 各一遍）

准备：安装 Clash Verge Rev（mixed-port 7897），至少两个不同国家的节点。

### 安装与向导
- [ ] A1 普通用户（非管理员）能安装、启动，托盘出现图标。
- [ ] A2 向导发现 Chrome、Edge 及已有配置，显示登录账号。
- [ ] A3 向导扫描到 7897 并显示进程名。
- [ ] A4 用模板创建三个身份；设为默认浏览器的步骤能打开系统设置并检测到成功。
- [ ] A5 从 BrowserPicker 配置和旧桌面快捷方式导入，参数与原来一致。

### 路由与选择器
- [ ] B1 在记事本、微信/企业微信（“在浏览器打开”）、Outlook、终端里点链接，都弹出选择器，位置在鼠标附近，能拿到焦点（键盘立即可用）。
- [ ] B2 数字键、方向键、Enter、Esc、Ctrl+C 都按文档工作。
- [ ] B3 勾选“以后都用它”后，同站其它子域名直接用该身份打开；规则页出现记住的规则。
- [ ] B4 Shift+点击 绕过规则弹窗。
- [ ] B5 Outlook SafeLinks 链接被拆壳；utm 参数被去掉并可撤销。
- [ ] B6 `https://xn--...` 显示仿冒风险标签；`http://1.2.3.4` 显示 IP 与未加密标签。
- [ ] B7 构造以 `--` 开头或含 `" --no-sandbox` 的“URL”，不会被当作参数（任务管理器查看浏览器命令行确认）。
- [ ] B8 选择器出现时间：连续点 20 次链接，主观无卡顿（目标 ≤150ms）。

### 网络策略
- [ ] C1 Clean（any）：正常上网；关掉 Clash → 网页打不开，选择器显示“代理未连接”，托盘变红；开 Clash → 自动恢复，无需重启浏览器。
- [ ] C2 新建“仅 JP”身份（match）：选 JP 节点能用；Clash 切到 SG 节点 → 2 分钟内（或点“重新检测”立即）阻断，已打开页面的后续请求失败，收到 1 条通知。切回 JP 自动恢复。
- [ ] C3 sticky：首次记录基准，换到不同国家节点 → 阻断；点“接受新出口”恢复。
- [ ] C4 fixed：填入当前出口 IP 可用；改成别的 IP 阻断。
- [ ] C5 direct：Clash 系统代理开着时，该身份仍直连（访问 ip 查询站看到本机 IP）。开启 TUN 时体检出现提示。
- [ ] C6 上游带账号密码的 SOCKS5（可用 mihomo 配 `authentication`）能用，密码不出现在 config.toml。
- [ ] C7 泄露检查：在 Clean 中访问 browserleaks.com/webrtc 无本机 IP；dnsleaktest.com 标准测试只出现代理侧 DNS。
- [ ] C8 电脑睡眠 → 唤醒，strict 身份先 Checking 再恢复。
- [ ] C9 退出 Facet 时 Clean 窗口开着：Clean 断网（安全）；再启动 Facet → 端口不变，Clean 自动恢复，不需重启浏览器。

### 运行实例
- [ ] D1 修改 Clean 的上游端口并保存 → 提示需重启；“保存并重启”后窗口正常关闭再打开，会话恢复。
- [ ] D2 手动用不带参数的命令行以 Clean 数据目录打开 Chrome → Clean 标红 unsafe，链接不会发给它。
- [ ] D3 在 Clean 中安装 SwitchyOmega → 体检 D07 警告。

### 稳定性与隐私
- [ ] E1 连续运行 24 小时，内存 ≤ 80MB，无泄漏增长趋势。
- [ ] E2 日志里没有完整 URL、没有完整 IP、没有密码。
- [ ] E3 导出的诊断报告已打码。
- [ ] E4 手工改坏 config.toml → 提示行号，仍按旧配置工作；改好后自动重载。
