# config/ — 配置模板模块

## 边界

用户侧 profile 定义、示例 YAML、未来密钥路径约定。不含密钥明文。

## 文件

- `profiles.example.yaml` — 多 profile 配置示例（official + api）

## 规则

- 示例文件不得含真实 API Key；用占位符。
- 运行时配置目标路径：`~/.codex-provider-switch/profiles.yaml`（待定，实现时确认）。
- 切换逻辑写入 `~/.codex/config.toml`，本目录只提供 schema 与模板。