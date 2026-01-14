# PotPacker

一个用于打包 pot 目录的命令行工具，使用 Rust 编写。

## 功能特性

- **Zip 压缩**：使用兼容性好的 Zip 格式压缩
- **ED25519 签名**：数字签名确保包的完整性和来源可信
- **自定义 PPK 格式**：签名和压缩数据封装在单一文件中
- 验证 `owner` 和 `potname` 字段与目录名匹配

## 安装

```bash
# 编译 Release 版本
./build.sh

# 二进制文件位置
./target/release/potpacker
```

## 使用方法

### 1. 打包目录

```bash
# 使用内置默认密钥打包
potpacker -p /path/to/owner
# → 输出: owner.ppk

# 指定输出文件名
potpacker -p /path/to/owner -o custom.ppk

# 启用详细日志
potpacker -p /path/to/owner -v
```

### 2. 批量打包

使用配置文件批量打包多个目录：

```bash
potpacker -c batch.yaml
```

**配置文件格式 (batch.yaml)**:

```yaml
# 签名私钥路径 (可选，省略则使用内置默认密钥)
# key: "release.key"

# 输出目录（可选）
output_dir: "./dist"

# 打包任务列表
packages:
  - path: "/path/to/owner1"
  - path: "/path/to/owner2"
    output: "custom-name.ppk"
```

### 3. 验证签名

```bash
# 使用内置默认公钥验证签名
potpacker verify -f package.ppk
```

### 4. 高级用法：使用自定义密钥

#### 4.1 生成密钥对

首次使用前需要生成 ED25519 密钥对：

```bash
potpacker keygen -o mykey
# → 生成 mykey.key (私钥) 和 mykey.pub (公钥)
```

⚠️ **请妥善保管私钥，不要泄露！**

#### 4.2 使用自定义密钥打包

```bash
potpacker -p /path/to/owner -k mykey.key
```

#### 4.3 使用自定义公钥验签

```bash
potpacker verify -f package.ppk -k mykey.pub
```

## 命令行参数

### 打包（默认行为）

| 参数 | 短选项 | 必填 | 说明 |
|------|--------|------|------|
| `--path` | `-p` | ✅* | owner 目录路径 |
| `--key` | `-k` | ❌ | 私钥文件路径（缺省：内置默认密钥） |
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
| `--key` | `-k` | ❌ | 公钥文件路径（缺省：内置默认公钥） |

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
│  Header (96 bytes)                  │
│  ├─ MAGIC: "PPK\x00"                │
│  ├─ VERSION: 0x01                   │
│  ├─ SIGN_ALGO: ED25519              │
│  ├─ CONTENT_LEN: Zip 数据长度        │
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
$ potpacker -p ./potstack -v
[INFO ] Scanning: ./potstack
[WARN ] Using BUILT-IN default key for signing...
[INFO ] Owner: potstack
[INFO ] Matched: potstack/keeper
[INFO ] Matched: potstack/repo
[INFO ] Zip compressed size: 396 bytes
[INFO ] Data signed with ED25519
✓ Successfully created: potstack.ppk (2 directories, 3 files, 396 bytes compressed)

$ potpacker verify -f potstack.ppk
[WARN ] Using BUILT-IN default key for verification.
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