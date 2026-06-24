# POC：Codex++ 能力验证结论

> 日期：2026-06-24 · 环境：macOS · Codex CLI 0.133.0 · Codex++ v1.2.18

## 目的

验证「不退出 Codex App 切换第三方模型」是否可行，以及 Codex++ 哪些能力可借鉴、哪些必须抛弃。

## 实验矩阵

| 方案 | 操作 | 结果 |
|------|------|------|
| A | Codex++ 仅 UI 补丁（official profile + `modelList` 注入） | 下拉能看见第三方模型；选中报 `not supported when using Codex with a ChatGPT account` |
| B | 全局中转注入 `model_provider=custom` → Ollama | `glm-5.2` 能跑 |
| C | 方案 B 但 `model` 仍为 `gpt-5.5` | 请求打到 `https://ollama.com/v1/responses` 报 404 |
| D | app-server 补丁 | `model_app_server_request_patch_failed`：找不到 `app-server-manager-signals-*` |

## 根因摘要

1. **显示 ≠ 能跑**：仅前端补模型列表，不改变 `model_provider` 时，ChatGPT 账号体系拒绝第三方端点。
2. **全局 provider 语义**：真跑第三方必须写 `model_provider` + provider 块；GPT 模型名与第三方 base URL 不能混用。
3. **版本脆弱**：Codex 26.616 将 app-server 锚点改为 `app-server-manager-hooks-*.js`，Codex++ v1.2.18 部分补丁失效。

## 本机配置快照（POC 后已回滚）

回滚后状态：

- `~/.codex/config.toml`：`gpt-5.5` · `openai`，ChatGPT auth
- 无 `model_provider` / Ollama 残留
- `codex doctor`：13 ok · 0 fail
- `codex exec -m gpt-5.5`：`GPT_OK`

备份路径（供恢复参考）：

| 标签 | 路径 |
|------|------|
| 干净 GPT | `~/.codex/backups/ollama-restore-20260624-173821/` |
| POC 前 | `~/.codex/backups/codexplusplus-poc-20260624-175835/` |
| 中转注入后 | `~/.codex/backups/codexplusplus-relay-apply-20260624-180706/` |
| 回滚前快照 | `~/.codex/backups/pre-rollback-20260624-181039/` |

## 对产品的影响

| 结论 | 设计决策 |
|------|----------|
| 不能 GPT+第三方同列表任意点 | 官方 `Model ▶` + 并列 api flyout |
| 必须写 config 才能跑 | Switcher 内核为 MVP 核心 |
| Codex++ 太重 | 只借鉴注入 + 原子写 + RelayProfile 字段 |
| 补丁会随版本坏 | 版本检测与文档化锚点 |

## 参考

- Wiki：`/Users/dw/wiki/wiki/sources/codexplusplus-capability-probe-jun22.md`
- 上游：`https://github.com/BigPizzaV3/CodexPlusPlus`