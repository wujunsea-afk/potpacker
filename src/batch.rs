//! 批量打包模块

use crate::packer;
use crate::scanner;
use crate::sign;
use anyhow::{Context, Result};
use log::info;
use serde::Deserialize;
use std::fs;
use std::path::{Path, PathBuf};

/// 批量打包配置
#[derive(Debug, Deserialize)]
pub struct BatchConfig {
    /// 签名私钥路径 (可选，默认使用内置密钥)
    #[serde(default)]
    pub key: Option<String>,
    
    /// 输出目录（可选，缺省为当前目录）
    #[serde(default)]
    pub output_dir: Option<String>,
    
    /// 打包任务列表
    pub packages: Vec<PackageEntry>,
}

/// 单个打包任务
#[derive(Debug, Deserialize)]
pub struct PackageEntry {
    /// 源目录路径
    pub path: String,
    
    /// 输出文件名（可选，缺省自动生成）
    #[serde(default)]
    pub output: Option<String>,
}

/// 批量打包结果
pub struct BatchResult {
    pub total: usize,
    pub success: usize,
    pub failed: usize,
}

/// 加载批量配置文件
pub fn load_config(path: &Path) -> Result<BatchConfig> {
    let content = fs::read_to_string(path)
        .with_context(|| format!("Failed to read config file: {}", path.display()))?;
    
    let config: BatchConfig = serde_yaml::from_str(&content)
        .with_context(|| format!("Failed to parse config file: {}", path.display()))?;
    
    Ok(config)
}

/// 执行批量打包
pub fn run_batch(config: &BatchConfig, config_dir: &Path) -> Result<BatchResult> {
    let total = config.packages.len();
    let mut success = 0;
    let mut failed = 0;

    // 加载私钥
    let signing_key = if let Some(ref k) = config.key {
        let key_path = resolve_path(config_dir, k);
        info!("Key: {}", key_path.display());
        sign::load_private_key(&key_path)?
    } else {
        info!("Key: Using built-in default key");
        sign::load_default_private_key()?
    };

    // 解析输出目录
    let output_dir = config
        .output_dir
        .as_ref()
        .map(|d| resolve_path(config_dir, d))
        .unwrap_or_else(|| config_dir.to_path_buf());

    // 确保输出目录存在
    if !output_dir.exists() {
        fs::create_dir_all(&output_dir)
            .with_context(|| format!("Failed to create output directory: {}", output_dir.display()))?;
    }

    info!("Output directory: {}", output_dir.display());
    println!();

    // 处理每个包
    for (i, pkg) in config.packages.iter().enumerate() {
        let index = i + 1;
        let source_path = resolve_path(config_dir, &pkg.path);

        println!("[{}/{}] Packing: {}", index, total, source_path.display());

        match pack_single(&source_path, &output_dir, pkg.output.as_deref(), &signing_key) {
            Ok((output_file, stats)) => {
                println!(
                    "      → {} ({} dirs, {} files, {} bytes)",
                    output_file.display(),
                    stats.dir_count,
                    stats.file_count,
                    stats.compressed_size
                );
                success += 1;
            }
            Err(e) => {
                println!("      ✗ Error: {}", e);
                failed += 1;
            }
        }
        println!();
    }

    Ok(BatchResult {
        total,
        success,
        failed,
    })
}

/// 打包单个目录
fn pack_single(
    source_path: &Path,
    output_dir: &Path,
    custom_output: Option<&str>,
    signing_key: &ed25519_dalek::SigningKey,
) -> Result<(PathBuf, packer::PackStats)> {
    // 扫描目录
    let scan_result = scanner::scan(source_path)?;

    if scan_result.matched_dirs.is_empty() {
        anyhow::bail!("No matching directories found");
    }

    // 确定输出文件路径
    let output_filename = custom_output
        .map(|s| s.to_string())
        .unwrap_or_else(|| format!("{}.ppk", scan_result.owner));

    let output_path = output_dir.join(&output_filename);

    // 打包
    let stats = packer::create_ppk(&scan_result.matched_dirs, &output_path, signing_key)?;

    Ok((output_path, stats))
}

/// 解析路径（支持相对路径）
fn resolve_path(base_dir: &Path, path: &str) -> PathBuf {
    let p = Path::new(path);
    if p.is_absolute() {
        p.to_path_buf()
    } else {
        base_dir.join(p)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use tempfile::NamedTempFile;

    #[test]
    fn test_load_config() {
        let mut file = NamedTempFile::new().unwrap();
        writeln!(file, "
key: \"test.key\"
output_dir: \"./dist\"
packages:
  - path: \"pkg1\"
  - path: \"pkg2\"
    output: \"custom.ppk\"
").unwrap();

        let config = load_config(file.path()).unwrap();
        assert_eq!(config.key.as_deref(), Some("test.key"));
        assert_eq!(config.output_dir.unwrap(), "./dist");
        assert_eq!(config.packages.len(), 2);
        assert_eq!(config.packages[0].path, "pkg1");
        assert!(config.packages[0].output.is_none());
        assert_eq!(config.packages[1].path, "pkg2");
        assert_eq!(config.packages[1].output.as_deref(), Some("custom.ppk"));
    }
}
