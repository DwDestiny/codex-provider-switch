# scripts/ — 自动化脚本

## 文件

| 脚本 | 用途 |
|------|------|
| `check-governance.sh` | 体量、深度、L3、L2 门禁 |
| `build-injector.sh` | esbuild 打包 injector |

## 规则

- 新脚本：`动词-对象.sh`，须 GEB-L3 头
- 行数硬上限 **200**（见 `docs/06-项目工程规范.md`）

## 验证

```bash
make governance
```