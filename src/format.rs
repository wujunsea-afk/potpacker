//! PPK 文件格式定义
//!
//! PPK 文件结构:
//! - Header (96 bytes)
//! - 7z/Zip 压缩数据 (N bytes)

use anyhow::{bail, Context, Result};
use std::io::{Read, Write};

/// PPK 文件魔数
pub const MAGIC: &[u8; 4] = b"PPK\x00";

/// PPK 文件版本
pub const VERSION: u8 = 0x01;

/// 签名算法: ED25519
pub const SIGN_ALGO_ED25519: u8 = 0x01;

/// Header 大小
pub const HEADER_SIZE: usize = 128;

/// 签名大小 (ED25519)
pub const SIGNATURE_SIZE: usize = 64;

/// 公钥大小 (ED25519)
pub const PUBLIC_KEY_SIZE: usize = 32;

/// PPK Header 结构
#[derive(Debug, Clone)]
pub struct PpkHeader {
    /// 魔数 "PPK\x00"
    pub magic: [u8; 4],
    /// 版本号
    pub version: u8,
    /// 标志位（保留）
    pub flags: u8,
    /// 签名算法
    pub sign_algo: u8,
    /// 保留
    pub reserved1: u8,
    /// 压缩数据长度 (7z/Zip)
    pub content_len: u64,
    /// ED25519 公钥 (新增)
    pub public_key: [u8; PUBLIC_KEY_SIZE],
    /// ED25519 签名
    pub signature: [u8; SIGNATURE_SIZE],
    /// 保留（填充）
    pub reserved2: [u8; 16],
}

impl PpkHeader {
    /// 创建新的 Header
    pub fn new(content_len: u64, public_key: [u8; PUBLIC_KEY_SIZE], signature: [u8; SIGNATURE_SIZE]) -> Self {
        Self {
            magic: *MAGIC,
            version: VERSION,
            flags: 0,
            sign_algo: SIGN_ALGO_ED25519,
            reserved1: 0,
            content_len,
            public_key,
            signature,
            reserved2: [0u8; 16],
        }
    }

    /// 序列化为字节数组
    pub fn to_bytes(&self) -> [u8; HEADER_SIZE] {
        let mut buf = [0u8; HEADER_SIZE];
        
        // 0x00-0x03: MAGIC
        buf[0..4].copy_from_slice(&self.magic);
        // 0x04: VERSION
        buf[4] = self.version;
        // 0x05: FLAGS
        buf[5] = self.flags;
        // 0x06: SIGN_ALGO
        buf[6] = self.sign_algo;
        // 0x07: RESERVED1
        buf[7] = self.reserved1;
        // 0x08-0x0F: CONTENT_LEN
        buf[8..16].copy_from_slice(&self.content_len.to_le_bytes());
        // 0x10-0x2F: PUBLIC_KEY
        buf[16..48].copy_from_slice(&self.public_key);
        // 0x30-0x6F: SIGNATURE
        buf[48..112].copy_from_slice(&self.signature);
        // 0x70-0x7F: RESERVED2
        buf[112..128].copy_from_slice(&self.reserved2);
        
        buf
    }

    /// 从字节数组反序列化
    pub fn from_bytes(buf: &[u8; HEADER_SIZE]) -> Result<Self> {
        let mut magic = [0u8; 4];
        magic.copy_from_slice(&buf[0..4]);
        
        if &magic != MAGIC {
            bail!("Invalid PPK magic: expected {:?}, got {:?}", MAGIC, magic);
        }

        let version = buf[4];
        if version != VERSION {
            bail!("Unsupported PPK version: {}", version);
        }

        let flags = buf[5];
        let sign_algo = buf[6];
        let reserved1 = buf[7];

        let mut content_len_bytes = [0u8; 8];
        content_len_bytes.copy_from_slice(&buf[8..16]);
        let content_len = u64::from_le_bytes(content_len_bytes);

        let mut public_key = [0u8; PUBLIC_KEY_SIZE];
        public_key.copy_from_slice(&buf[16..48]);

        let mut signature = [0u8; SIGNATURE_SIZE];
        signature.copy_from_slice(&buf[48..112]);

        let mut reserved2 = [0u8; 16];
        reserved2.copy_from_slice(&buf[112..128]);

        Ok(Self {
            magic,
            version,
            flags,
            sign_algo,
            reserved1,
            content_len,
            public_key,
            signature,
            reserved2,
        })
    }

    /// 从 Reader 读取 Header
    pub fn read_from<R: Read>(reader: &mut R) -> Result<Self> {
        let mut buf = [0u8; HEADER_SIZE];
        reader.read_exact(&mut buf).context("Failed to read PPK header")?;
        Self::from_bytes(&buf)
    }

    /// 写入到 Writer
    pub fn write_to<W: Write>(&self, writer: &mut W) -> Result<()> {
        writer.write_all(&self.to_bytes()).context("Failed to write PPK header")?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_header_roundtrip() {
        let signature = [0x42u8; SIGNATURE_SIZE];
        let public_key = [0x99u8; PUBLIC_KEY_SIZE];
        let header = PpkHeader::new(12345, public_key, signature);
        
        let bytes = header.to_bytes();
        let parsed = PpkHeader::from_bytes(&bytes).unwrap();
        
        assert_eq!(parsed.magic, *MAGIC);
        assert_eq!(parsed.version, VERSION);
        assert_eq!(parsed.content_len, 12345);
        assert_eq!(parsed.public_key, public_key);
        assert_eq!(parsed.signature, signature);
    }
}
