# cps-core — 领域逻辑 crate

## 边界

- **拥有**：profile YAML、config.toml 读写、切换、备份
- **禁止**：HTTP server、CDP、CLI 参数解析

## 目录

| 路径 | 职责 |
|------|------|
| `src/profile/` | schema + validate |
| `src/switcher/` | `to_api` / `to_official` |
| `src/codex_toml/` | read + atomic write |
| `src/backup/` | 时间戳快照 |
| `src/paths.rs` | `~/.codex-provider-switch` |
| `src/error.rs` | `CpsError` |

## 依赖

仅标准生态 + `toml_edit` / `serde_yaml` / `directories`。

## 验证

```bash
cargo test -p cps-core
make governance
```