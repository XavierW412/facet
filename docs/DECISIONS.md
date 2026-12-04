# 架构决策记录（ADR）

编码 AI 想偏离设计时，先在本文件末尾追加一条 `Status: Proposed` 的记录并停下来问人，不要直接改。

## ADR-001 桌面应用为主，Skill 为辅
Status: Accepted
只做 Skill 会把用户限制在装了 Claude Code 的人，且无法常驻做持续校验。应用 + CLI 覆盖所有人，Skill 只是 CLI 的说明书。

## ADR-002 Tauri 2 + Rust
Status: Accepted
安装包小（目标 ≤20MB），常驻内存低，三平台一套；网关需要高性能异步网络，Rust/tokio 合适。备选 Electron（包大、内存高）、.NET Avalonia（网关生态弱、包大）。

## ADR-003 本地网关入站用 HTTP 代理而不是 SOCKS5
Status: Accepted
Chrome 对 HTTP 代理会把主机名原样交给代理，天然避免本地 DNS 泄露；hyper 成熟。出站支持 SOCKS5/HTTP。

## ADR-004 不做浏览器指纹伪装
Status: Accepted
伪装不一致本身是检测信号；会让产品变成规避风控的工具，违反多数服务条款，也增加维护负担。产品定位是“隐私 + 防串号 + 网络 fail-closed”，只做泄露检查和提示。

## ADR-005 默认关闸（fail-closed）
Status: Accepted
任何不确定状态拒绝新连接。kind=any 的 Checking 状态例外（安全性由“只能经上游”保证）。

## ADR-006 不写 Windows UserChoice
Status: Accepted
有哈希保护，绕过属于对抗系统的行为且可能被安全软件拦截。只打开设置页让用户点。

## ADR-007 配置用 TOML + toml_edit
Status: Accepted
serde_yaml 已停止维护；TOML 适合手写，toml_edit 能保留注释。

## ADR-008 端口持久化
Status: Accepted
Facet 重启后浏览器不需要重启；端口变化时旧实例因指向失效端口而断网（安全方向）。

## ADR-009 出口检测以 Cloudflare trace 为主
Status: Accepted
免费、无明显配额；只有 IP 变化时才请求 ipinfo/ip.sb 补 ASN，避免免费额度耗尽。

## ADR-010 删除数据一律改为归档
Status: Accepted
浏览器数据目录含登录态、扩展、书签，误删不可恢复。
