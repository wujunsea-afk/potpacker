//! 7z 压缩 + PPK 容器打包模块

use crate::format::PpkHeader;
use crate::scanner::MatchedDir;
use crate::sign;
use anyhow::{Context, Result};
use ed25519_dalek::SigningKey;
use log::{debug, info};
use sevenz_rust::SevenZWriter;
use std::fs::File;
use std::io::{Cursor, Write};
use std::path::Path;
use walkdir::WalkDir;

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

    // 3. 使用 sevenz-rust 压缩到内存
    let mut seven_z_data = Vec::new();
    {
        let cursor = Cursor::new(&mut seven_z_data);
        let mut writer = SevenZWriter::new(cursor).context("Failed to create 7z writer")?;

        // 遍历 staging 目录并添加文件
        for entry in WalkDir::new(staging_dir) {
            let entry = entry?;
            let entry_path = entry.path();

            if entry_path == staging_dir {
                continue;
            }

            let relative_path = entry_path
                .strip_prefix(staging_dir)?
                .to_string_lossy()
                .to_string();

            if entry.file_type().is_file() {
                let content = std::fs::read(entry_path)?;
                let content_reader = Cursor::new(content);
                writer
                    .push_archive_entry(
                        sevenz_rust::SevenZArchiveEntry::from_path(entry_path, relative_path),
                        Some(content_reader),
                    )
                    .with_context(|| format!("Failed to add file to 7z: {}", entry_path.display()))?;
            }
        }

        writer.finish().context("Failed to finish 7z archive")?;
    }

    let compressed_size = seven_z_data.len() as u64;
    info!("7z compressed size: {} bytes", compressed_size);

    // 4. 对 7z 数据签名
    let signature = sign::sign(signing_key, &seven_z_data);
    info!("Data signed with ED25519");

    // 5. 写入 PPK 文件
    let mut output_file = File::create(output)
        .with_context(|| format!("Failed to create output file: {}", output.display()))?;

    // 写入 Header
    let header = PpkHeader::new(compressed_size, signature);
    header.write_to(&mut output_file)?;

    // 写入 7z 数据
    output_file
        .write_all(&seven_z_data)
        .context("Failed to write 7z data")?;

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
pub fn verify_ppk(ppk_path: &Path, public_key: &ed25519_dalek::VerifyingKey) -> Result<()> {
    use std::io::Read;

    let mut file = File::open(ppk_path)
        .with_context(|| format!("Failed to open PPK file: {}", ppk_path.display()))?;

    // 读取 Header
    let header = PpkHeader::read_from(&mut file)?;

    info!("PPK version: {}", header.version);
    info!("Content length: {} bytes", header.content_len);

    // 读取 7z 数据
    let mut seven_z_data = vec![0u8; header.content_len as usize];
    file.read_exact(&mut seven_z_data)
        .context("Failed to read 7z data")?;

    // 验证签名
    sign::verify(public_key, &seven_z_data, &header.signature)?;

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

        // Verify PPK
        verify_ppk(&ppk_path, &keypair.verifying_key).unwrap();

        // Verify with wrong key
        let wrong_keypair = KeyPair::generate();
        assert!(verify_ppk(&ppk_path, &wrong_keypair.verifying_key).is_err());
    }
}
