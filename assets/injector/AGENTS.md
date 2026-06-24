# assets/injector — Renderer 注入脚本

## 边界

- **拥有**：flyout DOM、bridge HTTP 调用
- **禁止**：provider 配置解析、写本地文件

## 模块（单文件 ≤ 300 行）

| 文件 | 职责 |
|------|------|
| `src/bridge-client.ts` | fetch bridge API |
| `src/flyout-menu.ts` | 挂载并列 flyout |
| `src/native-model-watch.ts` | 监听原生 Model 选择 |
| `src/injector.ts` | bootstrap 入口 |

## 构建

```bash
make injector
```

产物：`dist/injector.bundle.js`（勿手改）