# cps-launcher — `cps` 二进制

## 边界

- **拥有**：CLI、进程组装、子命令 dispatch
- **禁止**：在 `main.rs` 写切换/toml 逻辑（放 `cps-core`）

## 结构

| 路径 | 行数上限 |
|------|----------|
| `src/main.rs` | ≤ 100 |
| `src/cli.rs` | clap 定义 |
| `src/commands/` | 每文件单命令 |

## 子命令

- `launch` — M2
- `doctor` — 环境自检
- `profiles-validate` — YAML 校验

## 验证

```bash
cargo run -p cps-launcher -- doctor
make governance
```