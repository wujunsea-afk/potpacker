//! ED25519 签名模块

use anyhow::{bail, Context, Result};
use base64::{engine::general_purpose::STANDARD as BASE64, Engine};
use ed25519_dalek::{Signature, Signer, SigningKey, Verifier, VerifyingKey};
use rand::rngs::OsRng;
use std::fs;
use std::path::Path;

const PRIVATE_KEY_HEADER: &str = "-----BEGIN POTPACKER PRIVATE KEY-----";
const PRIVATE_KEY_FOOTER: &str = "-----END POTPACKER PRIVATE KEY-----";
const PUBLIC_KEY_HEADER: &str = "-----BEGIN POTPACKER PUBLIC KEY-----";
const PUBLIC_KEY_FOOTER: &str = "-----END POTPACKER PUBLIC KEY-----";

/// 内置默认私钥
const DEFAULT_PRIVATE_KEY_PEM: &str = r#"-----BEGIN POTPACKER PRIVATE KEY-----
o/CXjZzOB87AnNHJHb9IJc/Wys0jGdPazdT5bkxqScE=
-----END POTPACKER PRIVATE KEY-----"#;

/// 内置默认公钥
const DEFAULT_PUBLIC_KEY_PEM: &str = r#"-----BEGIN POTPACKER PUBLIC KEY-----
uZZ2tEe/xaD2f0oeZrL+oRkgXaUvJkajnhMUQjzKh3I=
-----END POTPACKER PUBLIC KEY-----"#;

/// 密钥对
pub struct KeyPair {
    pub signing_key: SigningKey,
    pub verifying_key: VerifyingKey,
}

impl KeyPair {
    /// 生成新的密钥对
    pub fn generate() -> Self {
        let signing_key = SigningKey::generate(&mut OsRng);
        let verifying_key = signing_key.verifying_key();
        Self {
            signing_key,
            verifying_key,
        }
    }

    /// 保存私钥到文件
    pub fn save_private_key(&self, path: &Path) -> Result<()> {
        let key_bytes = self.signing_key.to_bytes();
        let encoded = BASE64.encode(key_bytes);
        let content = format!("{}\n{}\n{}\n", PRIVATE_KEY_HEADER, encoded, PRIVATE_KEY_FOOTER);
        fs::write(path, content).with_context(|| format!("Failed to write private key: {}", path.display()))?;
        
        // 设置文件权限为 600 (仅所有者可读写)
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mut perms = fs::metadata(path)?.permissions();
            perms.set_mode(0o600);
            fs::set_permissions(path, perms)?;
        }
        
        Ok(())
    }

    /// 保存公钥到文件
    pub fn save_public_key(&self, path: &Path) -> Result<()> {
        let key_bytes = self.verifying_key.to_bytes();
        let encoded = BASE64.encode(key_bytes);
        let content = format!("{}\n{}\n{}\n", PUBLIC_KEY_HEADER, encoded, PUBLIC_KEY_FOOTER);
        fs::write(path, content).with_context(|| format!("Failed to write public key: {}", path.display()))?;
        Ok(())
    }
}

/// 从文件加载私钥
pub fn load_private_key(path: &Path) -> Result<SigningKey> {
    let content = fs::read_to_string(path)
        .with_context(|| format!("Failed to read private key: {}", path.display()))?;
    load_private_key_from_str(&content)
}

/// 加载默认内置私钥
pub fn load_default_private_key() -> Result<SigningKey> {
    load_private_key_from_str(DEFAULT_PRIVATE_KEY_PEM)
}

fn load_private_key_from_str(content: &str) -> Result<SigningKey> {
    
    let encoded = extract_key_data(&content, PRIVATE_KEY_HEADER, PRIVATE_KEY_FOOTER)?;
    let key_bytes = BASE64.decode(encoded.trim())
        .context("Failed to decode private key")?;
    
    if key_bytes.len() != 32 {
        bail!("Invalid private key length: expected 32, got {}", key_bytes.len());
    }
    
    let mut key_array = [0u8; 32];
    key_array.copy_from_slice(&key_bytes);
    
    Ok(SigningKey::from_bytes(&key_array))
}

/// 从文件加载公钥
pub fn load_public_key(path: &Path) -> Result<VerifyingKey> {
    let content = fs::read_to_string(path)
        .with_context(|| format!("Failed to read public key: {}", path.display()))?;
    load_public_key_from_str(&content)
}

/// 加载默认内置公钥
pub fn load_default_public_key() -> Result<VerifyingKey> {
    load_public_key_from_str(DEFAULT_PUBLIC_KEY_PEM)
}

fn load_public_key_from_str(content: &str) -> Result<VerifyingKey> {
    
    let encoded = extract_key_data(&content, PUBLIC_KEY_HEADER, PUBLIC_KEY_FOOTER)?;
    let key_bytes = BASE64.decode(encoded.trim())
        .context("Failed to decode public key")?;
    
    if key_bytes.len() != 32 {
        bail!("Invalid public key length: expected 32, got {}", key_bytes.len());
    }
    
    let mut key_array = [0u8; 32];
    key_array.copy_from_slice(&key_bytes);
    
    VerifyingKey::from_bytes(&key_array).context("Invalid public key")
}

/// 使用私钥签名数据
pub fn sign(signing_key: &SigningKey, data: &[u8]) -> [u8; 64] {
    let signature: Signature = signing_key.sign(data);
    signature.to_bytes()
}

/// 使用公钥验证签名
pub fn verify(verifying_key: &VerifyingKey, data: &[u8], signature_bytes: &[u8; 64]) -> Result<()> {
    let signature = Signature::from_bytes(signature_bytes);
    verifying_key.verify(data, &signature).context("Signature verification failed")
}

/// 从 PEM 格式内容中提取 Base64 编码的密钥数据
fn extract_key_data<'a>(content: &'a str, header: &str, footer: &str) -> Result<&'a str> {
    let start = content.find(header)
        .ok_or_else(|| anyhow::anyhow!("Key header not found"))?;
    let end = content.find(footer)
        .ok_or_else(|| anyhow::anyhow!("Key footer not found"))?;
    
    if start >= end {
        bail!("Invalid key format");
    }
    
    let data_start = start + header.len();
    Ok(content[data_start..end].trim())
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn test_keygen_and_sign() {
        let keypair = KeyPair::generate();
        let data = b"Hello, World!";
        
        let signature = sign(&keypair.signing_key, data);
        assert!(verify(&keypair.verifying_key, data, &signature).is_ok());
    }

    #[test]
    fn test_key_save_load() {
        let dir = tempdir().unwrap();
        let keypair = KeyPair::generate();
        
        let priv_path = dir.path().join("test.key");
        let pub_path = dir.path().join("test.pub");
        
        keypair.save_private_key(&priv_path).unwrap();
        keypair.save_public_key(&pub_path).unwrap();
        
        let loaded_priv = load_private_key(&priv_path).unwrap();
        let loaded_pub = load_public_key(&pub_path).unwrap();
        
        assert_eq!(loaded_priv.to_bytes(), keypair.signing_key.to_bytes());
        assert_eq!(loaded_pub.to_bytes(), keypair.verifying_key.to_bytes());
    }
}
