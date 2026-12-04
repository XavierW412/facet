# 03 · 网络网关与出口校验（facet-gate）

这是产品的核心安全部件。**默认关闸**是唯一不可妥协的原则：任何不确定状态下，新连接都被拒绝。

## 1. 适用范围

- 只有 `network.mode = "proxy"` 的身份有网关。
- `system`：浏览器不加代理参数。`direct`：浏览器加 `--no-proxy-server`，不经网关。

## 2. 端口

- 每个 proxy 身份一个端口，范围 `41000–41999`，只绑定 `127.0.0.1`（不绑 `0.0.0.0`，也不绑 `::1`）。
- 首次分配：在范围内随机选一个可绑定的端口，写入 `state.json.gate_ports[id]`。
- 之后每次启动都用同一端口（FR-403），这样 Facet 重启后已运行的浏览器继续可用。
- 端口被其它程序占用：重新分配新端口并写回；该身份如有运行中的浏览器 → 实例状态标记 `needs_restart`（它还指向旧端口，此时它的流量会失败 = 安全）。
- 身份删除：释放端口记录。

## 3. 入站协议

浏览器参数：`--proxy-server=http://127.0.0.1:<port>`。入站只实现 **HTTP 代理**（不实现 SOCKS 入站），原因：Chrome 走 HTTP 代理时主机名原样交给代理，天然远程解析 DNS。

用 hyper 1.x server（http1 only，`preserve_header_case`）：

| 请求 | 处理 |
|---|---|
| `CONNECT host:port` | 闸门检查 → 通过上游建立隧道 → 回 `200 Connection Established` → `copy_bidirectional`；连接登记到该身份的活动连接集合（带 CancellationToken） |
| absolute-form（`GET http://host/path`） | 闸门检查 → hyper client（自定义 connector：经上游连 host:80）转发；转为 origin-form；去掉 hop-by-hop 头和 `Proxy-Authorization`、`Proxy-Connection` |
| origin-form（直接访问网关自身） | 返回 404，不暴露任何信息 |
| 目标是回环地址（127.0.0.0/8、::1、localhost） | 拒绝 403（正常情况下浏览器不会把回环发给代理） |

闸门关闭时：
- CONNECT → `502 Bad Gateway`，响应头 `X-Facet-Reason: <code>`。浏览器显示自己的“隧道连接失败”错误页，**无法**显示自定义页面 —— 所以同时发系统通知（受 FR-703 限流）并更新托盘。
- 明文 HTTP → `503`，返回本地生成的阻断说明页（HTML 内联，无外部资源），内容：身份名、原因、期望条件、当前出口（打码）、“打开 Facet”提示。

## 4. 上游 connector

trait：
```rust
#[async_trait]
pub trait Upstream: Send + Sync {
    /// 建立到 target 的 TCP 隧道。target 是主机名（不在本地解析）+ 端口。
    async fn connect(&self, target: &TargetAddr) -> Result<BoxedStream, UpstreamError>;
    /// 只检测上游本身可达（TCP 连上代理端口并完成握手），不访问外网。
    async fn probe(&self) -> Result<(), UpstreamError>;
}
```
- SOCKS5：`tokio-socks`，**必须**用域名类型地址（ATYP=0x03）把主机名交给代理；支持用户名密码认证。
- HTTP：发 `CONNECT host:port HTTP/1.1`，可带 `Proxy-Authorization: Basic`；非 2xx 视为失败。
- 超时：连上游 5s，握手 10s。
- 错误分类：`UpstreamUnreachable`（连不上代理端口）、`UpstreamAuth`、`UpstreamRefused`（代理连不上目标）、`Timeout`。只有 `UpstreamUnreachable` 连续 3 次才影响闸门状态（见 §6）；`UpstreamRefused` 是单个网站的问题，不影响闸门。

## 5. 出口检测

### 5.1 检测服务

| id | 请求 | 解析 | 能拿到 |
|---|---|---|---|
| `cf_trace` | `GET https://1.1.1.1/cdn-cgi/trace`（Host: 1.1.1.1，SNI 无） → 若失败改 `https://www.cloudflare.com/cdn-cgi/trace` | 文本 `ip=`、`loc=` 行 | IP、国家 |
| `ipinfo` | `GET https://ipinfo.io/json` | `ip`、`country`、`org`（形如 `AS2516 KDDI`，解析出 ASN 和名称） | IP、国家、ASN、运营商 |
| `ipsb` | `GET https://api.ip.sb/geoip` | `ip`、`country_code`、`asn`、`organization` | IP、国家、ASN、运营商 |
| `custom` | 用户填 URL | 必须返回 ipinfo 兼容 JSON | 视返回而定 |

- 全部请求**经该身份的上游**发出（复用 §4 connector + rustls），绝不走本机直连。
- 单次请求超时 8s；User-Agent 固定为 `Facet/<版本>`。

### 5.2 省配额的检测流程（每次“校验”）

```
1. cf_trace 拿 (ip, country)
2. 如果 ip == 上次结果的 ip  → 复用上次的 asn/org，结束
3. 否则（新 IP 或首次） → 依次请求 ipinfo、ipsb（任一成功即可）补全 asn/org
4. 如果策略需要 ASN 而 3 全部失败 → 结果标记 asn=unknown
5. cf_trace 失败 → 改用 ipinfo → ipsb 拿全部字段
6. 全部失败 → 结果 = CheckUnavailable
```
交叉验证：步骤 3 拿到的 country 与 cf_trace 不一致时，以“多数”为准；只有两个且不一致 → 国家标记 unknown。

### 5.3 ExitInfo
```rust
pub struct ExitInfo {
    pub ip: IpAddr,
    pub country: Option<String>,   // ISO alpha-2 大写
    pub asn: Option<u32>,
    pub org: Option<String>,
    pub sources: Vec<String>,      // 用到的检测服务 id
    pub checked_at: DateTime<Utc>,
}
```

## 6. 策略判定（纯函数，放在 facet-core）

```rust
pub enum Verdict { Pass, Fail(FailReason), Unknown(UnknownReason) }
pub fn evaluate(exit: &ExitPolicy, info: &ExitInfo, sticky: Option<&StickyBase>) -> Verdict
```
| exit.kind | Pass 条件 | 字段缺失时 |
|---|---|---|
| any | 总是 Pass | — |
| match | 满足**所有已填写**的维度：country ∈ countries（若填）且 asn ∈ asns（若填）且 ip ∈ 任一 cidr（若填） | 需要的字段为 None → Unknown |
| fixed | ip ∈ ips | — |
| sticky | 无基准 → Pass 并把当前 (country, asn) 写为基准；有基准 → country 与 asn 都相等 | 需要的字段为 None → Unknown |

## 7. 闸门状态机

```
            start
              │
              ▼
          Checking ──(Pass)──────────────► Open
           │   ▲  ──(Fail)──► Closed(reason)
           │   │  ──(Unknown/CheckUnavailable)──► 见下
           │   └──── 触发校验（定时 / 网络变化 / 唤醒 / 用户点“重新检测” / 配置变化）
           │
   UpstreamDown ◄── 上游 probe 连续 3 次 UpstreamUnreachable（任何状态）
           └── probe 成功 → Checking
```

规则（按 exit.kind）：

| 情况 | kind=any | match / fixed / sticky |
|---|---|---|
| 启动初始 | Checking：**允许**连接（上游通即可，安全性由“只走上游”保证） | Checking：**拒绝**连接，直到 Pass |
| 校验 Pass | Open | Open（若 auto_reopen=false 且之前 Closed，保持 Closed 直到用户点“恢复”） |
| 校验 Fail | 不会发生 | `on_fail=block` → Closed 并**断开所有活动连接**；`warn` → Open + 通知；`log` → Open |
| Unknown / CheckUnavailable | 保持当前状态，只显示“出口未知” | 当前 Open：连续 3 次才转 Closed(check_unavailable)；当前 Checking/Closed：保持拒绝 |
| 网络变化 / 唤醒 | 立即校验，不改状态 | 立即转 Checking（拒绝新连接）并校验；活动连接**不**断开，若校验 Fail 再断开 |
| UpstreamDown | 拒绝（上游不通本来也连不上） | 拒绝 |

- 定时：每 `check_interval_secs`（±10% 抖动）校验一次；Closed 状态下每 30s 重试一次，以便自动恢复。
- 上游 probe：每 15s 一次（只是 TCP 握手，不出外网）。
- 用户手动“暂停身份” → 状态 `Paused`：拒绝一切连接。

## 8. 网络变化与唤醒检测（facet-platform 提供，gate 消费）

- 每 5s 采集：本机所有非回环接口 + IP 列表的哈希（`if-addrs`）；变化 → `NetworkChanged`。
- 唤醒：5s 定时器里比较单调时钟与系统时钟的差值，跳变 > 30s → 视为唤醒 → `NetworkChanged`。
- Windows P1 可换成 `NotifyIpInterfaceChange` 事件驱动，接口不变。

## 9. 并发与资源

- 每个身份最多 512 个活动连接（超过返回 503），防止异常网页耗尽资源。
- 活动连接集合：`DashMap<ConnId, CancellationToken>`；关闸时逐个 cancel。
- 统计（仅内存，界面显示）：活动连接数、近 1 分钟上行/下行字节、最近一次错误。

## 10. 不在网关里做的事

- 不做 TLS 解密、不改内容、不缓存。
- 不做按域名分流（那是 Clash 的事）。
- 不记录访问的域名到磁盘（日志只在 debug 级别、且 `log_full_urls=true` 时记录 host）。

## 11. 已知限制（要在界面 / 文档中告知用户）

1. **Clash 规则模式**：检测请求与实际网站可能命中不同规则。缓解：FR-208 向导提供专用 listener 片段：
   ```yaml
   listeners:
     - name: facet-clean
       type: mixed
       port: 7899
       listen: 127.0.0.1
       proxy: 节点选择   # 用户的主策略组名
   ```
2. **TUN 模式**：`direct` 也会被 TUN 接管。体检 D09 提示。
3. **扩展可覆盖代理**：浏览器里有 `proxy` 权限的扩展优先级高于命令行参数。体检 D07。
4. **企业策略**：Chrome 策略里的代理设置优先级最高。体检 D08。
5. HTTPS 被阻断时只能显示浏览器自带错误页，靠通知告知原因。
