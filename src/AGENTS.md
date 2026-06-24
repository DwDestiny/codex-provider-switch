# src/ — 已迁移

源码已迁至 Rust workspace，本目录仅保留占位。

| 路径 | 职责 |
|------|------|
| `crates/cps-core/` | Switcher、备份、YAML/TOML |
| `crates/cps-bridge/` | axum 本地 API |
| `crates/cps-inject/` | CDP 客户端 |
| `apps/cps-launcher/` | `cps` 二进制 |
| `assets/injector/` | TS flyout 注入脚本 |

## 依赖

- Codex Desktop App（Electron）
- `~/.codex/config.toml`
- 参考 Codex++ `write_codex_live_atomic`、`renderer-inject.js` 思路

## 规则

- 每个新源文件加 L3 头：`Input / Output / Pos`。
- 不引入 Codex++ 全量依赖；仅借鉴必要逻辑。
- App 版本升级后注入点可能失效，须有检测与降级提示。