# Codex Provider Switch

轻量级 **Codex Desktop 后端切换器**：保留 ChatGPT 官方登录，在 App 内通过并列 flyout 快速切换任意用户自定义 API 供应商，无需退出 Codex。

**仓库**：https://github.com/DwDestiny/codex-provider-switch

## 项目状态

| 阶段 | 状态 |
|------|------|
| POC 验证（Codex++ 能力边界） | ✅ 已完成（2026-06-24） |
| 产品文档 | ✅ 本仓库 |
| 技术栈定稿 | ✅ [docs/05-技术栈与架构定稿.md](docs/05-技术栈与架构定稿.md) |
| 工程规范 | ✅ [docs/06-项目工程规范.md](docs/06-项目工程规范.md) |
| 仓库 | GitHub 公开（初始化中） |
| MVP 实现 | ⏳ M1 切换内核待实现 |

## 核心定位

- **只做一件事**：在 Codex App 内切换 `~/.codex/config.toml` 的 `model` + `model_provider`，让第三方 API 真正可跑。
- **不做**：Codex++ 全套增强（插件解锁、删会话、Zed、聚合中转、广告等）。
- **不定死后端**：除 `official`（ChatGPT Auth）外，全部为可配置 `api` profile（URL、Key、协议、模型 ID）。

## 文档索引

| 文档 | 说明 |
|------|------|
| [docs/01-原始需求.md](docs/01-原始需求.md) | 问题背景与用户原始诉求 |
| [docs/02-需求规格.md](docs/02-需求规格.md) | 功能/非功能需求、约束与验收口径 |
| [docs/03-MVP.md](docs/03-MVP.md) | MVP 范围、里程碑、不做清单 |
| [docs/04-方案设计.md](docs/04-方案设计.md) | 技术架构、切换时序、UI 注入、配置 schema |
| [docs/05-技术栈与架构定稿.md](docs/05-技术栈与架构定稿.md) | **已定稿**：Rust / CDP / 竞品取舍 / crate 划分 |
| [docs/06-项目工程规范.md](docs/06-项目工程规范.md) | 命名、体量、模块边界（写作时遵守） |
| [docs/poc/2026-06-24-codexplusplus验证结论.md](docs/poc/2026-06-24-codexplusplus验证结论.md) | Codex++ POC 实测结论 |

## 目录结构

```
codex-provider-switch/
├── apps/cps-launcher/     # cps 二进制
├── crates/                # cps-core / cps-bridge / cps-inject
├── assets/injector/       # TS flyout 注入脚本
├── config/                # profiles 示例
├── docs/                  # 产品与技术文档
└── scripts/               # 构建与可选自检脚本
```

## 技术栈（定稿）

| 层 | 选型 |
|----|------|
| 主工程 | **Rust 1.85+** 单二进制 `cps` |
| 注入 | **CDP** + TypeScript/esbuild → `injector.bundle.js` |
| 桥接 | **axum** `@ 127.0.0.1:57331` |
| 配置 | **serde_yaml** + **toml_edit** 原子写 |

**路线 A（MVP）**：选中第三方模型 → 原子写入 `config.toml` + 备份 → App 内即时生效，不重启。

**路线 B（不做 MVP）**：本地智能代理按模型分流；合规与反代风险更高。

```bash
make build
make check              # fmt + clippy + test

# 准备配置
cp config/profiles.example.yaml ~/.codex-provider-switch/profiles.yaml

# M1 CLI（切换内核）
cargo run -p cps-launcher -- profiles-validate
cargo run -p cps-launcher -- switch ollama-cloud glm-5.2
cargo run -p cps-launcher -- official gpt-5.5

# M2 Launcher（需先退出 Codex++；会带 --remote-debugging-port=9229 启动 Codex）
cargo run -p cps-launcher -- doctor
cargo run -p cps-launcher -- launch
```

## 参考

- [Codex++](https://github.com/BigPizzaV3/CodexPlusPlus) v1.2.18 — 补丁与 `RelayProfile` 思路参考，非依赖
- Wiki：`/Users/dw/wiki/wiki/sources/codexplusplus-capability-probe-jun22.md`

## 本地环境前提

- macOS · Codex Desktop App（实测版本区间：0.133.x – 0.142.x）
- `~/.codex/config.toml` 为切换目标
- ChatGPT 账号登录保持 `preferred_auth_method = "chatgpt"`