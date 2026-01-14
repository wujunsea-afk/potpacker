# PotPacker 设计与实现文档

## 1. 概述

PotPacker 是一个命令行工具，用于扫描指定的 owner 目录，并将符合条件的 pot 组件打包成带数字签名的 `.ppk` 归档文件。

### 1.1 核心功能

- 扫描 owner 目录下的子目录（potname）
- 解析 `pot.yml` 配置文件
- 使用 Zip 格式压缩
- 使用 ED25519 算法签名
- 生成自定义 PPK 容器格式

### 1.2 技术栈

- **语言**: Rust 2021 Edition
- **命令行解析**: clap 4.x（derive 宏模式）
- **YAML 解析**: serde_yaml 0.9
- **Zip 压缩**: zip 2.x
- **数字签名**: ed25519-dalek 2.x
- **日志框架**: log 0.4 + env_logger 0.11
- **错误处理**: anyhow 1.x

## 2. 架构设计

### 2.1 模块划分

```
src/
├── main.rs          # 程序入口、命令行解析、流程控制
├── config.rs        # pot.yml 配置结构定义与解析
├── scanner.rs       # 目录扫描与匹配逻辑
├── packer.rs        # Zip 压缩 + PPK 容器打包
├── format.rs        # PPK 文件格式定义
└── sign.rs          # ED25519 签名/验签
```

### 2.2 PPK 文件格式

```
偏移量  长度    字段
─────────────────────────────────
0x00    4       MAGIC: "PPK\x00"
0x04    1       VERSION: 0x01
0x05    1       FLAGS: 保留
0x06    1       SIGN_ALGO: 0x01 = ED25519
0x07    1       保留
0x08    8       CONTENT_LEN: Zip 数据长度 (小端序)
0x10    64      SIGNATURE: ED25519 签名
0x50    16      保留（填充到 96 bytes）
─────────────────────────────────
0x60    N       Zip 压缩数据
```

**Header 大小**: 96 bytes (0x60)

### 2.3 数据流

```
┌─────────────────────────────────────────────────────────────────┐
│                         命令行参数                               │
│              potpacker -p <owner_path> -k <key> [-o <output>]        │
└─────────────────────────────────────────────────────────────────┘
                                │
                                ▼
┌─────────────────────────────────────────────────────────────────┐
│                       加载私钥 (sign)                            │
└─────────────────────────────────────────────────────────────────┘
                                │
                                ▼
┌─────────────────────────────────────────────────────────────────┐
│                       目录扫描 (scanner)                         │
│                                                                  │
│  1. 从指定路径获取 owner 名称                                     │
│  2. 遍历子目录（potname，跳过隐藏目录）                           │
│  3. 检查 pot.yml 是否存在                                        │
│  4. 解析 pot.yml                                                 │
│  5. 验证 owner == 指定路径目录名                                 │
│  6. 验证 potname == 子目录名                                     │
└─────────────────────────────────────────────────────────────────┘
                                │
                                ▼
┌─────────────────────────────────────────────────────────────────┐
│                       打包 (packer)                              │
│                                                                  │
│  1. 复制文件到临时目录（保持 owner/potname 结构）                 │
│  2. 使用 zip 压缩到内存                                          │
│  3. 使用 ED25519 私钥对 Zip 数据签名                             │
│  4. 写入 PPK Header（含签名）                                    │
│  5. 写入 Zip 数据                                                │
└─────────────────────────────────────────────────────────────────┘
                                │
                                ▼
┌─────────────────────────────────────────────────────────────────┐
│                         输出 .ppk 文件                           │
└─────────────────────────────────────────────────────────────────┘
```

## 3. 模块详解

### 3.1 format.rs - 格式模块

**职责**: 定义 PPK 文件的 Header 结构和序列化/反序列化。

```rust
pub struct PpkHeader {
    pub magic: [u8; 4],           // "PPK\x00"
    pub version: u8,               // 0x01
    pub flags: u8,                 // 保留
    pub sign_algo: u8,             // 0x01 = ED25519
    pub content_len: u64,          // Zip 数据长度
    pub signature: [u8; 64],       // ED25519 签名
}

impl PpkHeader {
    pub fn new(content_len: u64, signature: [u8; 64]) -> Self;
    pub fn to_bytes(&self) -> [u8; 96];
    pub fn from_bytes(buf: &[u8; 96]) -> Result<Self>;
    pub fn read_from<R: Read>(reader: &mut R) -> Result<Self>;
    pub fn write_to<W: Write>(&self, writer: &mut W) -> Result<()>;
}
```

### 3.2 sign.rs - 签名模块

**职责**: ED25519 密钥生成、保存、加载、签名、验签。

```rust
pub struct KeyPair {
    pub signing_key: SigningKey,
    pub verifying_key: VerifyingKey,
}

impl KeyPair {
    pub fn generate() -> Self;
    pub fn save_private_key(&self, path: &Path) -> Result<()>;
    pub fn save_public_key(&self, path: &Path) -> Result<()>;
}

pub fn load_private_key(path: &Path) -> Result<SigningKey>;
pub fn load_public_key(path: &Path) -> Result<VerifyingKey>;
pub fn sign(signing_key: &SigningKey, data: &[u8]) -> [u8; 64];
pub fn verify(verifying_key: &VerifyingKey, data: &[u8], signature: &[u8; 64]) -> Result<()>;
```

### 3.3 packer.rs - 打包模块

**职责**: Zip 压缩和 PPK 容器生成。

```rust
pub fn create_ppk(
    dirs: &[MatchedDir],
    output: &Path,
    signing_key: &SigningKey,
) -> Result<PackStats>;

pub fn verify_ppk(ppk_path: &Path, public_key: &VerifyingKey) -> Result<()>;
```

### 3.4 main.rs - 入口模块

**职责**: 命令行解析、子命令分发。

```rust
enum Commands {
    Pack { path, output, key },   // 打包
    Keygen { output },            // 生成密钥
    Verify { file, key },         // 验证签名
}
```

## 4. 命令行接口

```bash
# 生成密钥对
potpacker keygen -o mykey
# → mykey.key (私钥)
# → mykey.pub (公钥)

# 打包
potpacker -p /path/to/owner -k mykey.key [-o output.ppk]

# 验签
potpacker verify -f package.ppk -k mykey.pub
```

## 5. 安全设计

### 5.1 签名流程

1. 使用 Zip (Deflate) 压缩目录内容
2. 对压缩后的数据计算 ED25519 签名
3. 签名存储在 PPK Header 中

### 5.2 验签流程

1. 读取 PPK Header，提取签名
2. 读取 Zip 数据
3. 使用公钥验证签名
4. 签名有效则继续，否则拒绝

### 5.3 密钥安全

- 私钥文件权限设置为 600（仅所有者可读写）
- 私钥使用 PEM 格式存储
- 建议将私钥存储在安全位置

## 6. 依赖版本

```toml
[dependencies]
clap = { version = "4", features = ["derive"] }
anyhow = "1"
serde = { version = "1", features = ["derive"] }
serde_yaml = "0.9"
zip = { version = "2", default-features = false, features = ["deflate"] }
walkdir = "2"
log = "0.4"
env_logger = "0.11"
ed25519-dalek = { version = "2", features = ["rand_core"] }
rand = "0.8"
base64 = "0.22"
tempfile = "3"
```
