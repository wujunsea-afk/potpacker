# PotPacker

一个用于打包 pot 目录的命令行工具，使用 Rust 编写。

## 功能特性

- **Zip 压缩**：使用兼容性好的 Zip 格式压缩
- **ED25519 签名**：数字签名确保包的完整性和来源可信
- **自定义 PPK 格式**：签名和压缩数据封装在单一文件中
- 验证 `owner` 和 `potname` 字段与目录名匹配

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

### 选项说明

```bash
# 1. 编译 Release 版本 (默认)
# 依赖系统 glibc，适合本机运行，体积较小
./build.sh

# 2. 编译 Static 版本 (推荐用于分发)
# 使用 MUSL 静态链接，不依赖系统库，可跨 Linux 发行版运行
./build.sh static
```

### 产物位置
- Release: `./target/release/potpacker`
- Static:  `./target/x86_64-unknown-linux-musl/release/potpacker`

## 使用方法
 
### 1. 生成密钥 (首次使用)
 
打包前必须先拥有签名密钥。
 
```bash
# 生成名为 release 的密钥对
potpacker keygen -o release
# → 生成 release.key (私钥, 用于打包)
# → 生成 release.pub (公钥, 仅供存档)
```
 
⚠️ **请妥善保管私钥 (*.key)，切勿泄露！**
 
### 2. 打包目录 (单包模式)
 
指定 owner 目录和私钥进行打包。
 
```bash
# 基本打包
potpacker -p /path/to/owner -k release.key
# → 输出: owner.ppk
 
# 指定输出文件名
potpacker -p /path/to/owner -o custom.ppk -k release.key
 
# 启用详细日志
potpacker -p /path/to/owner -k release.key -v
```
 
### 3. 批量打包
 
使用配置文件批量打包多个目录：
 
```bash
potpacker -c batch.yaml
```
 
**配置文件格式 (batch.yaml)**:
 
```yaml
# 签名私钥路径 (必填)
key: "release.key"
 
# 输出目录（可选）
output_dir: "./dist"
 
# 打包任务列表
packages:
  - path: "../components/potstack"      # 默认输出为 potstack.ppk
  
  - path: "../components/monitor"       # 指定输出文件名
    output: "monitor-v1.0.ppk"
```
 
### 4. 验证签名
 
验证 PPK 文件的完整性和签名有效性（无需提供公钥，自包含验证）。
 
```bash
# 验证签名
potpacker verify -f package.ppk
```

## 命令行参数

### 打包（默认行为）

| 参数 | 短选项 | 必填 | 说明 |
|------|--------|------|------|
| `--path` | `-p` | ✅* | owner 目录路径 |
| `--key` | `-k` | ✅ | 私钥文件路径 |   
| `--output` | `-o` | ❌ | 输出文件路径（缺省: `<owner>.ppk`） |
| `--config` | `-c` | ✅* | 批量打包配置文件 |

*注：单包模式需要 `-p`，批量模式需要 `-c`

### `keygen` - 密钥生成命令

| 参数 | 短选项 | 必填 | 说明 |
|------|--------|------|------|
| `--output` | `-o` | ❌ | 密钥文件基名（缺省: `potpacker`） |

### `verify` - 验签命令

| 参数 | 短选项 | 必填 | 说明 |
|------|--------|------|------|
| `--file` | `-f` | ✅ | PPK 文件路径 |

## 目录结构要求

```
/path/to/owner/          # 指定路径 = owner 目录
├── keeper/              # 子目录 = potname
│   └── pot.yml          # owner: "owner", potname: "keeper"
├── repo/
│   └── pot.yml
└── loader/
    └── pot.yml
```

## pot.yml 格式

```yaml
title: "我的沙箱"
version: "1.0.0"
description: "示例沙箱配置"
owner: "myowner"           # 必须与指定路径目录名完全匹配
potname: "keeper"          # 必须与子目录名完全匹配
env:
  - name: APP_MODE
    value: "dev"
```

## PPK 文件格式

PPK 文件是自定义的容器格式，包含：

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

**私钥 (*.key)**:
```
-----BEGIN POTPACKER PRIVATE KEY-----
<Base64 编码的 32 字节私钥>
-----END POTPACKER PRIVATE KEY-----
```

**公钥 (*.pub)**:
```
-----BEGIN POTPACKER PUBLIC KEY-----
<Base64 编码的 32 字节公钥>
-----END POTPACKER PUBLIC KEY-----
```

## 使用示例

```bash
# 快速开始
$ potpacker -p ./potstack -k potstack.key -v
[INFO ] Scanning: ./potstack
[INFO ] Loaded private key: potstack.key
[INFO ] Owner: potstack
[INFO ] Matched: potstack/keeper
[INFO ] Matched: potstack/repo
[INFO ] Zip compressed size: 396 bytes
[INFO ] Data signed with ED25519
✓ Successfully created: potstack.ppk (2 directories, 3 files, 396 bytes compressed)

$ potpacker verify -f potstack.ppk
[INFO ] Embedded Public Key: XYZ...
✓ Signature verification successful: potstack.ppk
```

## 错误处理

| 场景 | 处理方式 |
|------|----------|
| 指定路径不存在 | 报错退出 |
| 私钥/公钥文件无效 | 报错退出 |
| pot.yml 解析失败 | 警告日志，跳过该目录 |
| owner/potname 不匹配 | 警告日志，跳过该目录 |
| 无任何匹配目录 | 报错退出（退出码 1） |
| 签名验证失败 | 报错退出 |
| 输出文件已存在 | 直接覆盖 |

## 许可证

MIT