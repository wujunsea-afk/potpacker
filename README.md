# PotPacker

一个用于打包 pot 目录的命令行工具，使用 Rust 编写。

## 功能特性

- **Zip 压缩**：使用兼容性好的 Zip 格式压缩
- **ED25519 签名**：数字签名确保包的完整性和来源可信
- **自定义 PPK 格式**：签名和压缩数据封装在单一文件中
- **灵活路径扫描**：支持从任意路径扫描，自动定位 owner 目录
- **严格目录校验**：验证 `owner` 和 `potname` 字段与目录名匹配

## 安装

### 下载二进制文件
[**🚀 从 GitHub Releases 下载最新版本**](https://github.com/wujunsea-afk/potpacker/releases/latest)

```bash
# 示例：下载 v1.0.1 (Linux Musl)
wget https://github.com/wujunsea-afk/potpacker/releases/download/v1.0.1/potpacker-v1.0.1-x86_64-unknown-linux-musl

# 赋予执行权限并重命名
chmod +x potpacker-v1.0.1-x86_64-unknown-linux-musl
mv potpacker-v1.0.1-x86_64-unknown-linux-musl potpacker
```

### 源码编译

```bash
# 1. 编译 Release 版本 (默认)
./build.sh

# 2. 编译 Static 版本 (推荐用于分发)
./build.sh static
```

### 产物位置
- Release: `./target/release/potpacker`
- Static:  `./target/x86_64-unknown-linux-musl/release/potpacker`

## 使用方法

### 1. 生成密钥 (首次使用)

打包前必须先拥有签名密钥。

```bash
# 生成密钥文件
potpacker keygen -o release
# → 生成 release.key (包含公钥和私钥)
```

⚠️ **请妥善保管密钥文件，切勿泄露！**

### 2. 打包目录 (单包模式)

指定任意路径扫描，程序会自动定位 pot.yml 并打包。

```bash
# 基本打包
potpacker -p /path/to/scan -k release.key
# → 输出: <owner>.ppk

# 指定输出文件名
potpacker -p /path/to/scan -o custom.ppk -k release.key

# 启用详细日志
potpacker -p /path/to/scan -k release.key -V

# 排除目录（可多次指定）
potpacker -p /path/to/scan -k release.key -e node_modules -e .git
```

### 3. 配置文件打包

使用配置文件定义打包参数：

```bash
potpacker -c pack.yaml
```

**配置文件格式 (pack.yaml)**:

```yaml
# 签名密钥文件路径 (必填)
key: "release.key"

# 扫描基础路径（可选，默认为配置文件所在目录）
# 即组件所在的父目录；若配置了 include，则作为相对路径的基准
path: "./components"

# 输出目录（可选，默认为当前目录）
# output_dir: "./dist"

# 输出文件名（可选，默认使用 owner 名称）
# 注意：如果未指定后缀，会自动追加 .ppk；如果已有 .ppk 后缀则不会重复追加
# output_name: "custom-package"

# 仅扫描以下子路径（可选，省略则扫描 path 下所有）
# 注意：所有 include 的路径将被扫描并合并到一个 PPK 中（必须属于同一个 owner）
include:
  - "potstack"
  - "monitor"
```

### 4. 验证签名

验证 PPK 文件的完整性和签名有效性。

```bash
# 基本验证（自包含验证）
potpacker verify -f package.ppk

# 验证并比对公钥（确认签名者身份）
potpacker verify -f package.ppk -k release.key
```

## 命令行参数

### 打包（默认行为）

| 参数 | 短选项 | 必填 | 说明 |
|------|--------|------|------|
| `--path` | `-p` | ✅* | 扫描路径 |
| `--key` | `-k` | ✅ | 密钥文件路径 |
| `--output` | `-o` | ❌ | 输出文件路径（缺省: `<owner>.ppk`） |
| `--exclude` | `-e` | ❌ | 排除目录名（可多次指定） |
| `--config` | `-c` | ✅* | 批量打包配置文件 |
| `--verbose` | `-V` | ❌ | 启用详细日志 |

*注：单包模式需要 `-p`，批量模式需要 `-c`

### `keygen` - 密钥生成命令

| 参数 | 短选项 | 必填 | 说明 |
|------|--------|------|------|
| `--output` | `-o` | ❌ | 密钥文件基名（缺省: `potpacker`） |

### `verify` - 验签命令

| 参数 | 短选项 | 必填 | 说明 |
|------|--------|------|------|
| `--file` | `-f` | ✅ | PPK 文件路径 |
| `--key` | `-k` | ❌ | 密钥文件，用于公钥比对 |

## 目录结构要求

程序会递归扫描指定路径下的所有 `pot.yml` 文件，并自动定位 owner 目录：

```
/path/to/scan/           # 可以从任意层级开始扫描
└── components/
    └── owner/           # owner 目录（由 pot.yml 中的 owner 字段验证）
        ├── keeper/      # potname 目录
        │   └── pot.yml  # owner: "owner", potname: "keeper"
        ├── repo/
        │   └── pot.yml
        └── loader/
            └── pot.yml
```

**限制**：单次打包只允许存在一个 owner，若扫描到多个不同的 owner 会报错退出。

## pot.yml 格式

```yaml
owner: "myowner"           # 必须与父目录的父目录名匹配
potname: "keeper"          # 必须与父目录名匹配
title: "我的沙箱"           # 可选
version: "1.0.0"           # 可选
description: "示例沙箱配置" # 可选
```

## PPK 文件格式

```
┌─────────────────────────────────────┐
│  Header (128 bytes)                 │
│  ├─ MAGIC: "PPK\x00"                │
│  ├─ VERSION: 0x01                   │
│  ├─ SIGN_ALGO: ED25519              │
│  ├─ CONTENT_LEN: Zip 数据长度        │
│  ├─ PUBLIC_KEY: 32 bytes ED25519公钥 │
│  └─ SIGNATURE: 64 bytes 签名        │
├─────────────────────────────────────┤
│  Body                               │
│  └─ Zip 压缩数据                     │
└─────────────────────────────────────┘
```

## 密钥文件格式

密钥文件同时包含私钥和公钥：

```
-----BEGIN POTPACKER PRIVATE KEY-----
<Base64 编码的 32 字节私钥>
-----END POTPACKER PRIVATE KEY-----
-----BEGIN POTPACKER PUBLIC KEY-----
<Base64 编码的 32 字节公钥>
-----END POTPACKER PUBLIC KEY-----
```

## 错误处理

| 场景 | 处理方式 |
|------|----------|
| 指定路径不存在 | 报错退出 |
| 密钥文件无效 | 报错退出 |
| pot.yml 解析失败 | 报错退出 |
| owner/potname 与目录名不一致 | 报错退出 |
| 存在多个不同的 owner | 报错退出 |
| 无任何匹配目录 | 报错退出 |
| 签名验证失败 | 报错退出 |
| 公钥比对不匹配 | 报错退出 |
| 输出文件已存在 | 直接覆盖 |

## 许可证

MIT