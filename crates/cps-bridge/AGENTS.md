# cps-bridge — 本地 HTTP 桥

## 边界

- **拥有**：`127.0.0.1:57331` axum 路由
- **禁止**：CDP、直接解析 YAML（经 `AppState` 注入）

## 路由

| 方法 | 路径 |
|------|------|
| GET | `/v1/status` |
| GET | `/v1/profiles` |
| POST | `/v1/switch` |
| POST | `/v1/switch/official` |

## 依赖

仅 `cps-core` + `axum`。

## 验证

```bash
cargo test -p cps-bridge
```