# PPK 文件格式规范

本文档定义了 PotPacker 使用的 PPK（Pot Package）文件格式规范。

## 1. 文件结构

PPK 文件由两部分组成：

```
┌─────────────────────────────────────┐
│  Header (128 bytes)                 │
├─────────────────────────────────────┤
│  Body (Zip 压缩数据)                │
└─────────────────────────────────────┘
```

## 2. Header 格式

| 偏移量 | 长度 | 字段 | 说明 |
|--------|------|------|------|
| 0x00 | 4 | MAGIC | 固定值 `PPK\x00` |
| 0x04 | 1 | VERSION | 版本号，当前为 `0x01` |
| 0x05 | 1 | FLAGS | 保留，当前为 `0x00` |
| 0x06 | 1 | SIGN_ALGO | 签名算法，`0x01` = ED25519 |
| 0x07 | 1 | RESERVED | 保留 |
| 0x08 | 8 | CONTENT_LEN | Zip 数据长度（小端序，Little-Endian） |
| 0x10 | 32 | PUBLIC_KEY | ED25519 公钥（32 bytes） |
| 0x30 | 64 | SIGNATURE | ED25519 签名（64 bytes） |
| 0x70 | 16 | RESERVED | 保留（填充到 128 bytes） |

**Header 总大小**: 128 bytes (0x80)

## 3. Body 格式

Body 部分是 Zip 压缩的归档数据，使用 Deflate 压缩算法。

### 3.1 Zip 内部结构

```
<owner>/
├── <potname1>/
│   ├── pot.yml
│   └── ...
├── <potname2>/
│   ├── pot.yml
│   └── ...
└── ...
```

## 4. 签名规范

### 4.1 签名算法

- **算法**: ED25519 (RFC 8032)
- **内部 Hash**: SHA-512（算法内部使用，对调用者透明）
- **密钥长度**: 私钥 32 bytes，公钥 32 bytes
- **签名长度**: 64 bytes

> **注意**: ED25519 算法内部使用 SHA-512 对消息进行 hash，但这是算法实现细节。
> 调用者直接传入原始数据，签名库会自动处理 hash 过程。

### 4.2 签名数据

签名覆盖 **Body 部分（Zip 压缩数据）**，不包含 Header。

```
signature = ED25519_SIGN(private_key, zip_data)
// 内部实现: SHA-512(prefix || zip_data) → 签名计算
```

### 4.3 验签流程

```
1. 读取 Header，验证 MAGIC = "PPK\x00"
2. 提取 PUBLIC_KEY、SIGNATURE、CONTENT_LEN
3. 读取 CONTENT_LEN 字节的 Zip 数据
4. 检查文件末尾无额外数据
5. 验证: ED25519_VERIFY(PUBLIC_KEY, zip_data, SIGNATURE)
```

## 5. 密钥文件格式

PotPacker 使用 PEM 风格的密钥文件，公私钥合并存储：

```
-----BEGIN POTPACKER PRIVATE KEY-----
<Base64 编码的 32 字节私钥>
-----END POTPACKER PRIVATE KEY-----
-----BEGIN POTPACKER PUBLIC KEY-----
<Base64 编码的 32 字节公钥>
-----END POTPACKER PUBLIC KEY-----
```

### 5.1 文件权限

密钥文件创建时设置权限为 `0600`（仅所有者可读写）。

## 6. 打包流程

```
输入: 目录列表, 密钥文件 (.key)
输出: PPK 文件

1. 从密钥文件加载私钥和公钥
2. 创建内存 Zip 归档
3. 遍历目录列表:
   a. 计算相对路径: owner/potname/...
   b. 将文件添加到 Zip 归档
4. 完成 Zip 压缩，获取 zip_data
5. 计算签名: signature = ED25519_SIGN(private_key, zip_data)
6. 构造 Header:
   - MAGIC = "PPK\x00"
   - VERSION = 0x01
   - SIGN_ALGO = 0x01
   - CONTENT_LEN = len(zip_data)
   - PUBLIC_KEY = public_key
   - SIGNATURE = signature
7. 写入 Header (128 bytes)
8. 写入 zip_data
```

## 7. 验签流程

```
输入: PPK 文件, 可选的密钥文件 (.key)
输出: 验证结果

1. 打开 PPK 文件
2. 读取 128 bytes Header
3. 验证 MAGIC = "PPK\x00"
4. 解析 PUBLIC_KEY、SIGNATURE、CONTENT_LEN
5. 如提供密钥文件:
   a. 从密钥文件中提取公钥
   b. 比对: 密钥文件中的公钥 == Header 中的 PUBLIC_KEY
   c. 不匹配则报错退出（确认签名者身份）
6. 读取 CONTENT_LEN 字节的 zip_data
7. 检查文件末尾无额外数据
8. 验证签名: ED25519_VERIFY(PUBLIC_KEY, zip_data, SIGNATURE)
9. 返回结果
```

## 8. 错误代码

| 错误 | 说明 |
|------|------|
| Invalid MAGIC | 文件不是有效的 PPK 格式 |
| Invalid public key | Header 中的公钥无效 |
| Public key mismatch | 公钥比对不匹配 |
| Extra data at end | 文件末尾有额外数据 |
| Signature verification failed | 签名验证失败 |

## 9. 版本历史

| 版本 | 变更 |
|------|------|
| 0x01 | 初始版本，Header 128 bytes，含嵌入公钥 |
