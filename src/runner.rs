//! 配置文件打包模块

use crate::ppk;
use crate::scanner::{self, ScanOptions};
use crate::sign;
use anyhow::{bail, Context, Result};
use log::info;
use serde::Deserialize;
use std::fs;
use std::path::{Path, PathBuf};

/// 打包配置
#[derive(Debug, Deserialize)]
pub struct PackConfig {
    /// 签名密钥文件路径 (必填)
    pub key: String,
    
    /// 扫描基础路径（可选，默认为配置文件所在目录）
    #[serde(default)]
    pub path: Option<String>,
    
    /// 输出目录（可选，默认为当前目录）
    #[serde(default)]
    pub output_dir: Option<String>,
    
    /// 输出文件名（可选，默认使用 owner 名称）
    #[serde(default)]
    pub output_name: Option<String>,
    
    /// 仅扫描以下子路径（可选，省略则扫描 path 下所有）
    #[serde(default)]
    pub include: Vec<String>,
}

/// 打包结果
pub struct PackResult {
    pub success: usize,
    pub failed: usize,
}

/// 加载打包配置文件
pub fn load_config(path: &Path) -> Result<PackConfig> {
    let content = fs::read_to_string(path)
        .with_context(|| format!("Failed to read config file: {}", path.display()))?;
    
    let config: PackConfig = serde_yaml::from_str(&content)
        .with_context(|| format!("Failed to parse config file: {}", path.display()))?;
    
    Ok(config)
}

/// 执行打包
pub fn run_pack(config: &PackConfig, config_dir: &Path) -> Result<PackResult> {
    use std::collections::HashSet;
    use crate::scanner::MatchedDir;

    // 加载密钥
    let key_path = resolve_path(config_dir, &config.key);
    info!("Key: {}", key_path.display());
    let signing_key = sign::load_private_key(&key_path)?;

    // 解析扫描基础路径（默认为配置文件所在目录）
    let scan_root = config
        .path
        .as_ref()
        .map(|p| resolve_path(config_dir, p))
        .unwrap_or_else(|| config_dir.to_path_buf());
    info!("Scan root: {}", scan_root.display());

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

    // 确定要扫描的路径列表
    let scan_paths: Vec<PathBuf> = if config.include.is_empty() {
        vec![scan_root.clone()]
    } else {
        config.include.iter()
            .map(|sub| scan_root.join(sub))
            .collect()
    };

    // 收集所有扫描结果
    let mut all_matched_dirs: Vec<MatchedDir> = Vec::new();
    let mut owners: HashSet<String> = HashSet::new();

    for scan_path in &scan_paths {
        println!("Scanning: {}", scan_path.display());

        if !scan_path.exists() {
            bail!("Path does not exist: {}", scan_path.display());
        }

        let scan_options = ScanOptions::default();
        let scan_result = scanner::scan(scan_path, &scan_options)?;

        owners.insert(scan_result.owner.clone());
        all_matched_dirs.extend(scan_result.matched_dirs);
    }

    // 检查是否只有一个 owner
    if owners.len() > 1 {
        let owner_list: Vec<_> = owners.iter().collect();
        bail!(
            "Multiple owners found: {:?}. Only one owner is allowed per package.",
            owner_list
        );
    }

    if all_matched_dirs.is_empty() {
        bail!("No pot.yml files found");
    }

    let owner = owners.into_iter().next().unwrap();
    info!("Owner: {}", owner);
    info!("Found {} matching directories", all_matched_dirs.len());

    // 生成单个 PPK
    let output_filename = if let Some(name) = &config.output_name {
        // 如果指定了文件名，确保有 .ppk 后缀
        if name.ends_with(".ppk") {
            name.clone()
        } else {
            format!("{}.ppk", name)
        }
    } else {
        // 默认使用 owner 名称
        format!("{}.ppk", owner)
    };
    
    let output_path = output_dir.join(&output_filename);

    let stats = ppk::create_ppk(&all_matched_dirs, &output_path, &signing_key)?;

    println!();
    println!(
        "✓ Created: {} ({} dirs, {} files, {} bytes)",
        output_path.display(),
        stats.dir_count,
        stats.file_count,
        stats.compressed_size
    );

    Ok(PackResult {
        success: 1,
        failed: 0,
    })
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
        writeln!(file, r#"
key: "test.key"
path: "./components"
output_dir: "./dist"
include:
  - "potstack"
  - "monitor"
"#).unwrap();

        let config = load_config(file.path()).unwrap();
        assert_eq!(config.key, "test.key");
        assert_eq!(config.path.as_deref(), Some("./components"));
        assert_eq!(config.output_dir.as_deref(), Some("./dist"));
        assert!(config.output_name.is_none()); // 默认为 None
        assert_eq!(config.include.len(), 2);
        assert_eq!(config.include[0], "potstack");
        assert_eq!(config.include[1], "monitor");
    }

    #[test]
    fn test_load_config_minimal() {
        let mut file = NamedTempFile::new().unwrap();
        writeln!(file, r#"
key: "release.key"
"#).unwrap();

        let config = load_config(file.path()).unwrap();
        assert_eq!(config.key, "release.key");
        assert!(config.path.is_none());  // 默认为 None
        assert!(config.output_dir.is_none());
        assert!(config.output_name.is_none());
        assert!(config.include.is_empty());
    }

    #[test]
    fn test_load_config_with_output_name() {
        let mut file = NamedTempFile::new().unwrap();
        writeln!(file, r#"
key: "release.key"
output_name: "custom-package"
"#).unwrap();

        let config = load_config(file.path()).unwrap();
        assert_eq!(config.key, "release.key");
        assert_eq!(config.output_name.as_deref(), Some("custom-package"));
    }
}
