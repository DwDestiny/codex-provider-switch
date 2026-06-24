# 03 · MVP 定义

> 第一版交付范围：能用的最小闭环，而非功能完备。

## MVP 目标

在 macOS 上，让老党可以：

1. 用 YAML 配置任意数量的 `api` profile；
2. 启动轻量 launcher 后，在 Codex App 模型区看到并列 flyout；
3. 点击模型即切换后端并成功对话；
4. 在原生 `Model ▶` 选 GPT 即回到 official；
5. 出问题时能回滚 config。

## 范围矩阵

| 能力 | MVP | 后续 |
|------|-----|------|
| 路线 A：原子写 `config.toml` | ✅ | — |
| 路线 B：本地分流代理 | ❌ | 评估 |
| Renderer flyout 注入 | ✅ | 多版本适配表 |
| YAML profile 配置 | ✅ | — |
| 图形化配置小窗 | ⚪ 可选 | ✅ 若 YAML 够用可延后 |
| 切换前自动备份 | ✅ | — |
| 一键恢复干净 GPT | ✅ | — |
| `test_relay_profile` 连通性测试 | ⚪ 可选 | ✅ |
| 系统托盘仅作状态展示 | ⚪ 可选 | — |
| Windows / Linux | ❌ | ✅ |
| 多 Codex 版本自动适配 | ⚪ 单版本优先 | ✅ |
| 开源发布 | 待定 | — |

图例：✅ 必做 · ⚪ 有时间就做 · ❌ 不做

## 里程碑

### M0 — 项目奠基（当前）

- [x] 桌面项目目录与文档
- [x] POC 结论归档
- [x] 技术选型确认 → [05-技术栈与架构定稿.md](05-技术栈与架构定稿.md)
- [x] 工程规范与脚手架 → [06-项目工程规范.md](06-项目工程规范.md)

### M1 — 切换内核（无 UI）

- [x] Profile YAML schema 定稿 + 校验器
- [x] `switch_to_api(profile, model)` 实现
- [x] `switch_to_official(model)` 实现
- [x] 备份 / 回滚 CLI
- [x] 单元测试：toml 读写、字段映射

### M2 — Launcher + 注入

- [x] 探测 Codex App 进程与 CDP 端口（默认 `9229`）
- [x] axum bridge 接通 M1 switcher
- [x] CDP 注入 `injector.bundle.js`（5s 重试循环）
- [x] `cps launch` 守护进程
- [x] `cps doctor` Codex++ 冲突检测
- [ ] flyout 挂载到原生模型下拉旁（当前为 body 挂载 MVP）
- [ ] 原生 Model 选择 → official 回调（待 UI 锚定）

### M3 — 闭环验收

- [ ] 老党本机双 profile 实测（如 Ollama Cloud + 任意中转）
- [ ] AC-01 ~ AC-06 走通
- [ ] 恢复干净 GPT 脚本验证
- [ ] 版本不适配时的错误提示

### M4 — 可选增强（MVP+）

- [ ] 配置小窗（裁 Codex++ Manager 供应商页）
- [ ] `test_relay_profile` 按钮
- [ ] 日志查看器

## MVP 不做清单（再次强调）

1. Codex++ 式插件解锁、会话删除、Zed、Token 统计
2. 聚合供应商与权重轮转
3. 预置「Ollama / DeepSeek / GLM」preset 列表
4. 在同一对话内 GPT 与第三方混用
5. 修改 Codex 安装包或 re-sign
6. 保证对所有 Codex 版本永久有效

## 成功标准

| 指标 | 标准 |
|------|------|
| 切换延迟 | 点击 flyout → config 写入完成 < 2s |
| 可靠性 | 连续切换 20 次无 config 损坏 |
| 可恢复 | 「恢复干净 GPT」后 `codex exec -m gpt-5.5` 成功 |
| 体量 | 发行包 < Codex++ 20% 体积（目标，待打包后核实） |

## 风险与缓解

| 风险 | 缓解 |
|------|------|
| Codex 升级破坏注入点 | 版本检测 + 文档记录锚点；快速跟进补丁 |
| `requires_openai_auth` 等字段语义变化 | 对照 `codex doctor` 与官方 config 样例；切换后自检 |
| 用户误配 baseUrl | 可选 test 请求 + 明确错误 toast |
| 与 Codex++ 同时安装冲突 | 文档声明互斥或检测冲突 |

## 交付物

1. 可运行的 launcher 二进制（或 `cargo install` / npm script，待定）
2. `profiles.example.yaml` + 用户指南
3. `scripts/restore-clean-gpt.sh`（或等价命令）
4. 本仓库 docs 四件套保持与实现一致