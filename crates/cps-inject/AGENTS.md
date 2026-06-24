# cps-inject — CDP 注入

## 边界

- **拥有**：target 发现、adapter 选择、脚本注入
- **禁止**：写 `config.toml`、启动 axum

## 目录

| 路径 | 职责 |
|------|------|
| `src/adapter.rs` | 版本 → DOM 选择器 |
| `src/target.rs` | Codex page target |
| `src/cdp.rs` | WebSocket CDP 客户端 |

## 验证

```bash
cargo test -p cps-inject
```