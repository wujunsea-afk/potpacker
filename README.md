# PotPacker

一个用于打包 pot 目录的命令行工具，使用 Rust 编写。

## 功能特性

- 扫描 owner 目录中的 `pot.yml` 配置文件
- 验证 `owner` 字段与指定路径目录名是否匹配
- 验证 `potname` 字段与子目录名是否匹配
- 将匹配的目录打包成 `.ppk` 归档文件（ZIP 格式）

## 使用方法

```bash
# 基本用法（自动生成输出文件名）
potpacker -p /path/to/potstack
# → 输出: potstack.ppk

# 指定输出文件名
potpacker -p /path/to/potstack -o custom.ppk

# 启用详细日志
potpacker -p /path/to/potstack -v

# 查看帮助
potpacker --help
```

### 命令行参数

| 参数 | 短选项 | 必填 | 说明 |
|------|--------|------|------|
| `--path` | `-p` | ✅ | owner 目录路径 |
| `--output` | `-o` | ❌ | 输出文件路径（缺省: `<owner>.ppk`） |
| `--verbose` | `-v` | ❌ | 启用详细日志输出 |

## 目录结构要求

工具期望以下目录结构：

```
/path/to/potstack/       # 指定路径 = owner 目录
├── keeper/              # 子目录 = potname
│   └── pot.yml          # owner: "potstack", potname: "keeper"
├── repo/
│   └── pot.yml          # owner: "potstack", potname: "repo"
└── loader/
    └── pot.yml          # owner: "potstack", potname: "loader"
```

## pot.yml 格式

```yaml
title: "我的沙箱"
version: "1.0.0"
description: "示例沙箱配置"
owner: "potstack"          # 必须与指定路径目录名完全匹配（区分大小写）
potname: "keeper"          # 必须与子目录名完全匹配（区分大小写）
env:
  - name: APP_MODE
    value: "dev"
  - name: DB_HOST
    value: "192.168.1.10"
```

## 匹配规则

1. **Owner 匹配**：`owner` 字段必须与指定路径的目录名完全匹配（区分大小写）
2. **Potname 匹配**：`potname` 字段必须与子目录名完全匹配（区分大小写）
3. **隐藏目录**：以 `.` 开头的目录会被忽略
4. **缺少 pot.yml**：没有 `pot.yml` 的目录会被跳过并输出警告

## 编译与运行

### 使用脚本（推荐）

```bash
# 编译 Release 版本（默认）
./build.sh

# 编译 Debug 版本
./build.sh debug

# 清理编译产物
./build.sh clean

# 运行（自动选择 release/debug 二进制）
./run.sh -p /path/to/myowner
./run.sh -p /path/to/myowner -o output.ppk -v

# 快速打包
./pack.sh /path/to/myowner
./pack.sh /path/to/myowner output.ppk -v
```

### 脚本说明

| 脚本 | 用途 | 用法 |
|------|------|------|
| `build.sh` | 编译脚本 | `./build.sh [debug\|release\|clean]` |
| `run.sh` | 运行脚本 | `./run.sh -p <路径> [-o <输出文件>] [-v]` |
| `pack.sh` | 快速打包 | `./pack.sh [源目录] [输出文件] [-v]` |

### 使用 Cargo

```bash
# Debug 编译
cargo build

# Release 编译（优化版本）
cargo build --release

# 直接运行
cargo run -- -p ./potstack

# 二进制文件位置：
# - Debug: target/debug/potpacker
# - Release: target/release/potpacker
```

## 使用示例

```bash
# 扫描并打包
$ potpacker -p ./potstack -v

[INFO ] Scanning: ./potstack
[INFO ] Owner: potstack
[INFO ] Matched: potstack/keeper
[INFO ] Matched: potstack/repo
[WARN ] Skip loader: pot.yml not found
[INFO ] Found 2 matching directories
[INFO ] Created: potstack.ppk (2 directories, 4 files)
✓ Successfully created: potstack.ppk (2 directories, 4 files)
```

## 错误处理

| 场景 | 处理方式 |
|------|----------|
| 指定路径不存在 | 报错退出，提示路径无效 |
| pot.yml 解析失败 | 警告日志，跳过该目录 |
| owner/potname 不匹配 | 警告日志，跳过该目录 |
| 无任何匹配目录 | 报错退出（退出码 1） |
| 输出文件已存在 | 直接覆盖 |

## 许可证

MIT