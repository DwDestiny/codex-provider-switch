# Codex Provider Switch — Agent 协作入口

## 项目目的

为 Codex Desktop 提供轻量后端切换能力：官方 GPT 与任意第三方 API 在 UI 上并列可选，切换时原子改写 `~/.codex/config.toml`。

## 阅读顺序（GEB）

1. 本文件（L1）
2. **`docs/06-项目工程规范.md`**（体量、命名、深度 — **写作时遵守**）
3. 目标模块 `AGENTS.md`（L2）
4. 源文件 L3 头（`Input / Output / Pos`）

## 架构地图

| 路径 | 职责 |
|------|------|
| `crates/cps-core/` | profile、switcher、backup、toml |
| `crates/cps-bridge/` | axum `127.0.0.1:57331` |
| `crates/cps-inject/` | CDP 注入 |
| `apps/cps-launcher/` | `cps` CLI |
| `assets/injector/` | TS flyout bundle |
| `docs/` | 产品 + 工程规范 |
| `scripts/check-governance.sh` | 可选自检脚本 |

## 工程约束（摘要）

| 项 | 目标上限 |
|----|----------|
| `.rs` 文件 | 400 行 |
| `lib.rs` / `mod.rs` | 80 行 |
| `main.rs` | 100 行 |
| 模块目录深度 | 4 层 |

全文见 `docs/06-项目工程规范.md`。不设 pre-commit 硬拦截。

## 边界

| 允许 | 禁止 |
|------|------|
| 读写本项目源码 | 未经授权改 `~/.codex/` |
| 只读参考 Codex++ | 在上游写 GEB 文档 |
| 遵守规范拆分模块 | 超大单文件、跨 crate 环依赖 |

## 命令

```bash
cd /Users/dw/Desktop/codex-provider-switch
make check         # fmt + clippy + test
make governance    # 可选体量/L3 抽查
cargo run -p cps-launcher -- doctor
```

## 文档维护

结构变更：L3 → L2 → L1。产品决策同步 `docs/01`–`05`；工程规范变更同步 `docs/06`。