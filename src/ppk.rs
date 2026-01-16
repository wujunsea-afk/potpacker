//! 7z 压缩 + PPK 容器打包模块

use crate::format::PpkHeader;
use crate::scanner::MatchedDir;
use crate::sign;
use anyhow::{Context, Result};
use ed25519_dalek::SigningKey;
use log::{debug, info};
use std::fs::File;
use std::io::{Cursor, Write};
use std::path::Path;
use walkdir::WalkDir;
use zip;

/// 打包统计信息
pub struct PackStats {
    pub dir_count: usize,
    pub file_count: usize,
    pub compressed_size: u64,
}

/// 将匹配的目录打包成 .ppk 文件（7z 格式 + ED25519 签名）
pub fn create_ppk(
    dirs: &[MatchedDir],
    output: &Path,
    signing_key: &SigningKey,
) -> Result<PackStats> {
    // 1. 创建临时目录用于组织文件结构
    let temp_dir = tempfile::tempdir().context("Failed to create temp directory")?;
    let staging_dir = temp_dir.path();

    let mut file_count = 0;

    // 2. 复制文件到临时目录，保持 owner/potname 结构
    for dir in dirs {
        debug!("Staging directory: {}/{}", dir.owner, dir.potname);

        for entry in WalkDir::new(&dir.path) {
            let entry = entry.with_context(|| {
                format!("Failed to walk directory: {}", dir.path.display())
            })?;

            let entry_path = entry.path();

            // 获取文件/目录名
            let name = match entry_path.file_name().and_then(|n| n.to_str()) {
                Some(name) => name,
                None => continue,
            };

            // 跳过隐藏文件和目录
            if name.starts_with('.') {
                debug!("Skip hidden: {}", entry_path.display());
                continue;
            }

            // 计算相对路径
            let relative_path = entry_path
                .strip_prefix(&dir.path)
                .with_context(|| "Failed to strip prefix")?;

            // 构建目标路径: staging_dir/owner/potname/...
            let target_path = if relative_path.as_os_str().is_empty() {
                staging_dir.join(&dir.owner).join(&dir.potname)
            } else {
                staging_dir
                    .join(&dir.owner)
                    .join(&dir.potname)
                    .join(relative_path)
            };

            if entry.file_type().is_dir() {
                std::fs::create_dir_all(&target_path)
                    .with_context(|| format!("Failed to create dir: {}", target_path.display()))?;
                debug!("Created directory: {}", target_path.display());
            } else if entry.file_type().is_file() {
                if let Some(parent) = target_path.parent() {
                    std::fs::create_dir_all(parent)?;
                }
                std::fs::copy(entry_path, &target_path)
                    .with_context(|| format!("Failed to copy file: {}", entry_path.display()))?;
                debug!("Copied file: {}", target_path.display());
                file_count += 1;
            }
        }
    }

    // 3. 使用 zip 压缩到内存
    let mut zip_data = Vec::new();
    {
        let cursor = Cursor::new(&mut zip_data);
        let mut zip = zip::ZipWriter::new(cursor);
        
        // 压缩选项 (Deflate)
        // 使用 SimpleFileOptions 以避免泛型推导问题
        let options = zip::write::SimpleFileOptions::default()
            .compression_method(zip::CompressionMethod::Deflated)
            .unix_permissions(0o755);

        // 遍历 staging 目录并添加文件
        for entry in WalkDir::new(staging_dir) {
            let entry = entry?;
            let entry_path = entry.path();

            if entry_path == staging_dir {
                continue;
            }

            let relative_path = entry_path
                .strip_prefix(staging_dir)?
                .to_string_lossy();

            if entry.file_type().is_dir() {
                zip.add_directory(relative_path.to_string(), options)
                   .with_context(|| format!("Failed to add dir to zip: {}", relative_path))?;
            } else if entry.file_type().is_file() {
                zip.start_file(relative_path.to_string(), options)
                   .with_context(|| format!("Failed to start file in zip: {}", relative_path))?;
                
                let mut f = File::open(entry_path)?;
                std::io::copy(&mut f, &mut zip)
                    .with_context(|| format!("Failed to write file to zip: {}", entry_path.display()))?;
            }
        }

        zip.finish().context("Failed to finish zip archive")?;
    }

    let compressed_size = zip_data.len() as u64;
    info!("Zip compressed size: {} bytes", compressed_size);

    // 4. 对 zip 数据签名
    let signature = sign::sign(signing_key, &zip_data);
    info!("Data signed with ED25519");

    // 提取公钥
    let verifying_key = signing_key.verifying_key();
    let public_key_bytes = verifying_key.to_bytes();

    // 5. 写入 PPK 文件
    let mut output_file = File::create(output)
        .with_context(|| format!("Failed to create output file: {}", output.display()))?;

    // 写入 Header
    let header = PpkHeader::new(compressed_size, public_key_bytes, signature);
    header.write_to(&mut output_file)?;

    // 写入 zip 数据
    output_file
        .write_all(&zip_data)
        .context("Failed to write zip data")?;

    info!(
        "Created: {} ({} directories, {} files, {} bytes)",
        output.display(),
        dirs.len(),
        file_count,
        compressed_size
    );

    Ok(PackStats {
        dir_count: dirs.len(),
        file_count,
        compressed_size,
    })
}

/// 验证 PPK 文件签名
/// 
/// # 参数
/// - `ppk_path`: PPK 文件路径
/// - `expected_public_key`: 可选的预期公钥，用于比对 PPK 中嵌入的公钥
pub fn verify_ppk(ppk_path: &Path, expected_public_key: Option<&ed25519_dalek::VerifyingKey>) -> Result<()> {
    use std::io::Read;
    use ed25519_dalek::VerifyingKey;
    use base64::{engine::general_purpose::STANDARD as BASE64, Engine};

    let mut file = File::open(ppk_path)
        .with_context(|| format!("Failed to open PPK file: {}", ppk_path.display()))?;

    // 读取 Header
    let header = PpkHeader::read_from(&mut file)?;

    info!("PPK version: {}", header.version);
    info!("Content length: {} bytes", header.content_len);

    // 解析 Header 中的公钥
    let embedded_public_key = VerifyingKey::from_bytes(&header.public_key)
        .context("Invalid public key in PPK header")?;
    
    // 打印公钥指纹 (前12位)
    let pk_fingerprint = BASE64.encode(header.public_key);
    info!("Embedded Public Key: {}...", &pk_fingerprint[..12]);

    // 如果提供了预期公钥，进行比对
    if let Some(expected) = expected_public_key {
        if embedded_public_key.to_bytes() != expected.to_bytes() {
            let expected_fingerprint = BASE64.encode(expected.to_bytes());
            anyhow::bail!(
                "Public key mismatch!\n  Expected: {}...\n  Embedded: {}...",
                &expected_fingerprint[..12],
                &pk_fingerprint[..12]
            );
        }
        info!("Public key verification: MATCH");
    }

    // 读取 zip 数据
    let mut zip_data = vec![0u8; header.content_len as usize];
    file.read_exact(&mut zip_data)
        .context("Failed to read zip data")?;

    // 检查文件尾部是否还有数据
    let mut buf = [0u8; 1];
    if file.read(&mut buf)? > 0 {
        anyhow::bail!("Verification failed: Extra data found at the end of file");
    }

    // 验证签名
    sign::verify(&embedded_public_key, &zip_data, &header.signature)?;

    info!("Signature verification successful!");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sign::KeyPair;
    use std::fs::{self, File};
    use std::io::Write;
    use tempfile::tempdir;

    #[test]
    fn test_create_and_verify_ppk() {
        let dir = tempdir().unwrap();
        
        // Prepare source
        let owner_dir = dir.path().join("myowner");
        let pot_dir = owner_dir.join("mypot");
        fs::create_dir_all(&pot_dir).unwrap();
        
        let mut file = File::create(pot_dir.join("sample.txt")).unwrap();
        writeln!(file, "Hello, world!").unwrap();

        let matched_dir = MatchedDir {
            path: pot_dir.clone(),
            owner: "myowner".to_string(),
            potname: "mypot".to_string(),
        };

        // Prepare keys
        let keypair = KeyPair::generate();
        let ppk_path = dir.path().join("output.ppk");

        // Create PPK
        let stats = create_ppk(&[matched_dir], &ppk_path, &keypair.signing_key).unwrap();
        assert_eq!(stats.file_count, 1);
        assert!(ppk_path.exists());

        // Verify PPK (self-contained, no key comparison)
        verify_ppk(&ppk_path, None).unwrap();

        // Verify PPK (with key comparison)
        verify_ppk(&ppk_path, Some(&keypair.verifying_key)).unwrap();
    }
}
