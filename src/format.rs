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
pub const HEADER_SIZE: usize = 96;

/// 签名大小 (ED25519)
pub const SIGNATURE_SIZE: usize = 64;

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
    /// ED25519 签名
    pub signature: [u8; SIGNATURE_SIZE],
    /// 保留（填充）
    pub reserved2: [u8; 16],
}

impl PpkHeader {
    /// 创建新的 Header
    pub fn new(content_len: u64, signature: [u8; SIGNATURE_SIZE]) -> Self {
        Self {
            magic: *MAGIC,
            version: VERSION,
            flags: 0,
            sign_algo: SIGN_ALGO_ED25519,
            reserved1: 0,
            content_len,
            signature,
            reserved2: [0u8; 16],
        }
    }

    /// 序列化为字节数组
    pub fn to_bytes(&self) -> [u8; HEADER_SIZE] {
        let mut buf = [0u8; HEADER_SIZE];
        
        // MAGIC (0x00-0x03)
        buf[0..4].copy_from_slice(&self.magic);
        // VERSION (0x04)
        buf[4] = self.version;
        // FLAGS (0x05)
        buf[5] = self.flags;
        // SIGN_ALGO (0x06)
        buf[6] = self.sign_algo;
        // RESERVED1 (0x07)
        buf[7] = self.reserved1;
        // CONTENT_LEN (0x08-0x0F)
        buf[8..16].copy_from_slice(&self.content_len.to_le_bytes());
        // SIGNATURE (0x10-0x4F)
        buf[16..80].copy_from_slice(&self.signature);
        // RESERVED2 (0x50-0x5F)
        buf[80..96].copy_from_slice(&self.reserved2);
        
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

        let mut signature = [0u8; SIGNATURE_SIZE];
        signature.copy_from_slice(&buf[16..80]);

        let mut reserved2 = [0u8; 16];
        reserved2.copy_from_slice(&buf[80..96]);

        Ok(Self {
            magic,
            version,
            flags,
            sign_algo,
            reserved1,
            content_len,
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
        let header = PpkHeader::new(12345, signature);
        
        let bytes = header.to_bytes();
        let parsed = PpkHeader::from_bytes(&bytes).unwrap();
        
        assert_eq!(parsed.magic, *MAGIC);
        assert_eq!(parsed.version, VERSION);
        assert_eq!(parsed.content_len, 12345);
        assert_eq!(parsed.signature, signature);
    }
}
