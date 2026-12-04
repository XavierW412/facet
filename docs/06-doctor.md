# 06 · 体检（facet-doctor）

图形界面“体检”页、托盘“体检”、`facet doctor [--json]` 共用同一实现（FR-501）。体检**只读**，修复动作由用户点击触发。

## 输出结构
```json
{"version":1,"generated_at":"2026-12-04T10:00:00Z","platform":"windows",
 "items":[{"id":"D05","identity":"clean","level":"error",
           "title_key":"doctor.D05.title","detail":"出口 SG 不在允许列表 [JP]",
           "actions":[{"id":"recheck","label_key":"action.recheck"},{"id":"accept_exit","label_key":"action.accept_exit"}]}]}
```
level：`ok` | `info` | `warn` | `error`。`--json` 输出中邮箱、IP、用户目录名默认打码，`--unredacted` 才输出原文（仅本地终端）。

## 体检项

| ID | 检查 | 级别 | 修复动作 | 期 |
|---|---|---|---|---|
| D01 | 每个身份的浏览器能找到 | error | 选择路径 | P0 |
| D02 | Facet 是默认浏览器（http、https） | warn | 打开系统设置 | P0 |
| D03 | 配置文件合法（含行号错误） | error | 打开配置文件 / 恢复上一份备份 | P0 |
| D04 | 每个上游可连通（probe） | error | 扫描本机代理端口并建议 | P0 |
| D05 | 每个 proxy 身份最近一次出口校验结果 | ok/error | 重新检测、接受新出口（sticky） | P0 |
| D06 | 运行中实例参数与期望一致（ok / needs_restart / unsafe） | warn/error | 重启该身份 | P0 |
| D07 | isolated 身份里装了带 `proxy` 权限的扩展 | warn | 打开该身份的扩展页 `chrome://extensions` | P0 |
| D08 | 浏览器企业策略设置了代理 | error（对 proxy/direct 身份） | 无，说明原因 | P0 |
| D09 | 检测到 TUN 网卡 | info（有 direct 身份时 warn） | 无，说明影响 | P0 |
| D10 | 禁止账号出现在某身份中 | error | 打开该身份 / 归档数据 | P1 |
| D11 | proxy 身份出口国家与系统时区不一致 | info | 说明（这是一个本机信息暴露点） | P1 |
| D12 | 桌面上有直接指向浏览器、但带 `--user-data-dir`/`--proxy-server` 的旧快捷方式（绕过 Facet） | warn | 替换为 Facet 入口（先备份） | P0 |
| D13 | 网关端口冲突 / 被占用 | error | 重新分配 | P0 |
| D14 | facet-open 注册路径存在且版本一致 | error | 重新注册 | P0 |
| D15 | 有 shared 身份的 profile_dir 在 Local State 中不存在 | warn | 选择现有配置 | P0 |
| D16 | 两个身份指向同一个 isolated 数据目录 | error | 修改其一 | P0 |
| D17 | 自启动未开启但有 proxy 身份（重启电脑后浏览器先于 Facet 打开会断网） | info | 开启自启动 | P0 |

## 实现细节
- D07：遍历 `<data_dir>/<每个配置目录>/Extensions/<扩展id>/<版本>/manifest.json`，`permissions` 或 `optional_permissions` 含 `"proxy"`。读取 `Preferences` 中 `extensions.settings.<id>.state`（1=启用）判断是否启用；读不到状态时按启用处理。
- D10：读 `Local State` 的 `profile.info_cache.*.user_name`，与 `forbid_accounts` 比较（不区分大小写）。
- D11：出口国家 → 该国常见时区集合（内置精简表：每个国家的 IANA 时区列表，来自 `chrono-tz` 不含国家映射，需内置 `zone1970.tab` 的国家映射）；系统时区不在集合中 → info。
- D12：Windows 扫描用户桌面、公共桌面、开始菜单的 `.lnk`；mac/Linux 扫描 `.desktop`（P1）。
- 体检总耗时目标 < 3s（出口检测使用缓存结果，不重新发请求；用户点“重新检测”才发）。
