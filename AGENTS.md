# 给编码 AI 的工作规则

你在实现 **Facet**：一个跨平台桌面应用，管理多个浏览器身份，作为默认浏览器在点链接时选择身份，并为每个身份执行网络策略（经本地网关、出口校验、失败即断网）。设计文档在 `docs/`，**文档是需求的唯一来源**。

## 每次会话的流程
1. 读 `README.md`、本文件、`docs/09-plan.md`。
2. 只领取**一个**任务：第一个状态为 `todo` 且依赖都 `done` 的任务（或人指定的任务）。把它改为 `doing`。
3. 读该任务“参考”列出的文档章节，以及 `docs/DECISIONS.md`。
4. 实现 + 测试。
5. 对照任务“验收”逐条自检；能自动化的必须写成测试。
6. 运行：`cargo fmt --all`、`cargo clippy --all-targets -- -D warnings`、`cargo test --workspace`；改了前端再跑 `pnpm -C app/ui lint && pnpm -C app/ui typecheck && pnpm -C app/ui test`。
7. 把任务状态改为 `done`（或 `blocked(原因)`），在任务行后追加一句完成说明。
8. 提交，一个任务一个提交：`T-xx: <简述>`。
9. 向人报告：做了什么、怎么验证的、哪些需要人在真机上手动验证（引用 `docs/08-testing.md` 的清单编号）。

## 不可违反的规则
- **默认关闸**：任何影响是否放行流量的错误路径都拒绝连接（ADR-005）。不确定时拒绝。
- **不在本地解析目标域名**：上游 SOCKS5 一律用域名寻址。
- **URL 只能以 `ValidatedUrl` 类型传给 `build_args`**，参数中 URL 前必须有 `--`。
- **选择器不联网**；唯一的外网请求是出口检测，且只能经身份的上游发出。
- **不写 Windows UserChoice 注册表**（ADR-006）；不需要管理员权限的设计不得引入需要管理员的步骤。
- **不删除浏览器数据目录**，只改名归档（ADR-010）。
- **日志不记录完整 URL、完整 IP、邮箱、密码**；用 `facet-core` 的打码函数。
- 密码只进系统钥匙串，绝不写入配置文件或日志。
- 不添加遥测、统计、崩溃上报。
- 不做指纹伪装（ADR-004）。

## 偏离设计
文档有矛盾、缺失、或你认为有更好的做法：在 `docs/DECISIONS.md` 末尾追加 `Status: Proposed` 记录，说明问题和建议，然后**停下来问人**。不要自行改需求编号或删除需求。小的实现细节（函数命名、内部结构）可以自行决定，不需要 ADR。

## 代码约定
- Rust：edition 2021；错误用 `thiserror`（库）/`anyhow`（bin）；禁止 `unwrap()`/`expect()` 出现在非测试代码中（启动早期的不可恢复错误除外，需注释原因）。公共函数写文档注释并引用需求编号，如 `/// FR-307`。
- 平台代码只在 `facet-platform`，用 `#[cfg(...)]`；未实现平台返回 `PlatformError::Unsupported`，三平台都必须能编译。
- 纯逻辑（配置、规则、URL、参数、策略判定）放 `facet-core`，不得有 IO。
- 前端：React 函数组件 + TypeScript strict；所有字符串走 i18n；颜色只用 `tokens.css` 变量；Rust 类型通过 ts-rs 生成，不手写重复类型。
- 包管理只用 **pnpm**（不要 npm/npx/yarn）。
- 新增依赖前确认：维护活跃、许可证为 MIT/Apache-2.0/BSD/MPL-2.0；在提交说明里写明新增了什么、为什么。
- Windows 安装包只在 GitHub Actions 的 Windows runner 上构建，不要用 wine。

## 定义“完成”
- 任务验收条目全部满足；
- CI 三平台通过；
- 无新增 clippy 警告；
- 涉及用户可见行为时，中英文文案都已添加；
- `docs/09-plan.md` 状态已更新。
