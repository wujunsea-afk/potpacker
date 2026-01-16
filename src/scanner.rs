//! 目录扫描模块

use crate::config::PotConfig;
use anyhow::{bail, Context, Result};
use log::{debug, info, warn};
use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};
use walkdir::WalkDir;

/// 匹配成功的目录信息
#[derive(Debug)]
pub struct MatchedDir {
    /// 完整路径
    pub path: PathBuf,
    /// owner 名称
    pub owner: String,
    /// potname
    pub potname: String,
}

/// 扫描结果
#[derive(Debug)]
pub struct ScanResult {
    /// owner 名称
    pub owner: String,
    /// owner 目录路径
    pub owner_path: PathBuf,
    /// 匹配的目录列表
    pub matched_dirs: Vec<MatchedDir>,
}

/// 扫描配置
pub struct ScanOptions {
    /// 排除的目录名列表
    pub exclude: Vec<String>,
}

impl Default for ScanOptions {
    fn default() -> Self {
        Self {
            exclude: vec![],
        }
    }
}

/// 扫描指定路径，自动定位 owner 并返回所有匹配的 pot 目录
/// 
/// # 参数
/// - `scan_path`: 任意扫描起点路径
/// - `options`: 扫描选项（排除目录等）
/// 
/// # 行为
/// 1. 递归扫描所有 pot.yml 文件
/// 2. 验证目录结构：pot.yml 的父目录名 == potname，祖父目录名 == owner
/// 3. 若存在多个不同的 owner，报错退出
/// 4. 若 owner/potname 与目录名不一致，报错退出
pub fn scan(scan_path: &Path, options: &ScanOptions) -> Result<ScanResult> {
    // 检查目录是否存在
    if !scan_path.exists() {
        bail!("Path does not exist: {}", scan_path.display());
    }

    if !scan_path.is_dir() {
        bail!("Path is not a directory: {}", scan_path.display());
    }

    info!("Scanning: {}", scan_path.display());

    let mut matched = Vec::new();
    let mut owners: HashSet<String> = HashSet::new();
    let mut owner_paths: HashSet<PathBuf> = HashSet::new();

    // 构建排除集合
    let exclude_set: HashSet<&str> = options.exclude.iter().map(|s| s.as_str()).collect();

    // 递归扫描所有 pot.yml 文件
    for entry in WalkDir::new(scan_path)
        .into_iter()
        .filter_entry(|e| {
            // 不过滤扫描起点（depth 为 0）
            if e.depth() == 0 {
                return true;
            }
            // 跳过隐藏目录和排除目录
            let name = e.file_name().to_str().unwrap_or("");
            !name.starts_with('.') && !exclude_set.contains(name)
        })
        .filter_map(|e| e.ok())
    {
        let path = entry.path();
        
        // 只处理 pot.yml 文件
        if !path.is_file() || path.file_name().and_then(|n| n.to_str()) != Some("pot.yml") {
            continue;
        }

        debug!("Found pot.yml: {}", path.display());

        // 获取 potname 目录（pot.yml 的父目录）
        let potname_dir = match path.parent() {
            Some(p) => p,
            None => {
                warn!("Cannot get parent of pot.yml: {}", path.display());
                continue;
            }
        };

        // 获取 owner 目录（pot.yml 的祖父目录）
        let owner_dir = match potname_dir.parent() {
            Some(p) => p,
            None => {
                warn!("Cannot get owner directory for pot.yml: {}", path.display());
                continue;
            }
        };

        // 从目录名提取 owner 和 potname
        let dir_owner = owner_dir
            .file_name()
            .and_then(|n| n.to_str())
            .ok_or_else(|| anyhow::anyhow!("Invalid owner directory name"))?
            .to_string();

        let dir_potname = potname_dir
            .file_name()
            .and_then(|n| n.to_str())
            .ok_or_else(|| anyhow::anyhow!("Invalid potname directory name"))?
            .to_string();

        // 解析 pot.yml
        let config = PotConfig::load(path)
            .with_context(|| format!("Failed to parse pot.yml: {}", path.display()))?;

        // 严格校验：pot.yml 中的 owner 必须与目录名一致
        if config.owner != dir_owner {
            bail!(
                "Owner mismatch in {}: directory is '{}', but pot.yml says '{}'",
                path.display(),
                dir_owner,
                config.owner
            );
        }

        // 严格校验：pot.yml 中的 potname 必须与目录名一致
        if config.potname != dir_potname {
            bail!(
                "Potname mismatch in {}: directory is '{}', but pot.yml says '{}'",
                path.display(),
                dir_potname,
                config.potname
            );
        }

        // 记录 owner
        owners.insert(dir_owner.clone());
        owner_paths.insert(owner_dir.to_path_buf());

        // 匹配成功
        info!("Matched: {}/{}", dir_owner, dir_potname);
        matched.push(MatchedDir {
            path: potname_dir.to_path_buf(),
            owner: dir_owner,
            potname: dir_potname,
        });
    }

    // 检查是否找到任何 pot.yml
    if matched.is_empty() {
        bail!("No pot.yml files found in: {}", scan_path.display());
    }

    // 检查是否只有一个 owner
    if owners.len() > 1 {
        let owner_list: Vec<_> = owners.iter().collect();
        bail!(
            "Multiple owners found: {:?}. Only one owner is allowed per package.",
            owner_list
        );
    }

    let owner = owners.into_iter().next().unwrap();
    let owner_path = owner_paths.into_iter().next().unwrap();

    info!("Owner: {} ({})", owner, owner_path.display());
    info!("Found {} matching directories", matched.len());

    Ok(ScanResult {
        owner,
        owner_path,
        matched_dirs: matched,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs::{self, File};
    use std::io::Write;
    use tempfile::tempdir;

    #[test]
    fn test_scan_flexible_path() {
        let dir = tempdir().unwrap();
        
        // 创建结构: root/components/myowner/validpot/pot.yml
        let components = dir.path().join("components");
        let owner_dir = components.join("myowner");
        let valid_dir = owner_dir.join("validpot");
        fs::create_dir_all(&valid_dir).unwrap();
        
        let mut file = File::create(valid_dir.join("pot.yml")).unwrap();
        writeln!(file, "owner: myowner\npotname: validpot").unwrap();

        // 从不同层级扫描都应该成功
        let opts = ScanOptions::default();
        
        // 从 components 扫描
        let result = scan(&components, &opts).unwrap();
        assert_eq!(result.owner, "myowner");
        assert_eq!(result.matched_dirs.len(), 1);
        assert_eq!(result.matched_dirs[0].potname, "validpot");
        
        // 从 owner 目录扫描
        let result = scan(&owner_dir, &opts).unwrap();
        assert_eq!(result.owner, "myowner");
        assert_eq!(result.matched_dirs.len(), 1);
    }

    #[test]
    fn test_scan_owner_mismatch() {
        let dir = tempdir().unwrap();
        let owner_dir = dir.path().join("myowner");
        let pot_dir = owner_dir.join("mypot");
        fs::create_dir_all(&pot_dir).unwrap();
        
        let mut file = File::create(pot_dir.join("pot.yml")).unwrap();
        writeln!(file, "owner: wrongowner\npotname: mypot").unwrap();

        let opts = ScanOptions::default();
        let result = scan(&owner_dir, &opts);
        
        assert!(result.is_err());
        assert!(result.unwrap_err().to_string().contains("Owner mismatch"));
    }

    #[test]
    fn test_scan_potname_mismatch() {
        let dir = tempdir().unwrap();
        let owner_dir = dir.path().join("myowner");
        let pot_dir = owner_dir.join("mypot");
        fs::create_dir_all(&pot_dir).unwrap();
        
        let mut file = File::create(pot_dir.join("pot.yml")).unwrap();
        writeln!(file, "owner: myowner\npotname: wrongpotname").unwrap();

        let opts = ScanOptions::default();
        let result = scan(&owner_dir, &opts);
        
        assert!(result.is_err());
        assert!(result.unwrap_err().to_string().contains("Potname mismatch"));
    }

    #[test]
    fn test_scan_multiple_owners() {
        let dir = tempdir().unwrap();
        
        // owner1/pot1
        let owner1 = dir.path().join("owner1");
        let pot1 = owner1.join("pot1");
        fs::create_dir_all(&pot1).unwrap();
        let mut file = File::create(pot1.join("pot.yml")).unwrap();
        writeln!(file, "owner: owner1\npotname: pot1").unwrap();

        // owner2/pot2
        let owner2 = dir.path().join("owner2");
        let pot2 = owner2.join("pot2");
        fs::create_dir_all(&pot2).unwrap();
        let mut file = File::create(pot2.join("pot.yml")).unwrap();
        writeln!(file, "owner: owner2\npotname: pot2").unwrap();

        let opts = ScanOptions::default();
        let result = scan(dir.path(), &opts);
        
        // 应该返回错误，因为存在多个 owner
        match result {
            Ok(r) => panic!("Expected error, but got Ok with owner: {}, matched dirs: {:?}", r.owner, r.matched_dirs),
            Err(e) => {
                let msg = e.to_string();
                assert!(msg.contains("Multiple owners"), "Expected 'Multiple owners' error, got: {}", msg);
            }
        }
    }

    #[test]
    fn test_scan_with_exclude() {
        let dir = tempdir().unwrap();
        let owner_dir = dir.path().join("myowner");
        
        // Valid pot
        let valid = owner_dir.join("validpot");
        fs::create_dir_all(&valid).unwrap();
        let mut file = File::create(valid.join("pot.yml")).unwrap();
        writeln!(file, "owner: myowner\npotname: validpot").unwrap();

        // Pot in excluded directory
        let excluded = owner_dir.join("node_modules").join("excluded");
        fs::create_dir_all(&excluded).unwrap();
        let mut file = File::create(excluded.join("pot.yml")).unwrap();
        writeln!(file, "owner: myowner\npotname: excluded").unwrap();

        let opts = ScanOptions {
            exclude: vec!["node_modules".to_string()],
        };
        
        let result = scan(&owner_dir, &opts).unwrap();
        assert_eq!(result.matched_dirs.len(), 1);
        assert_eq!(result.matched_dirs[0].potname, "validpot");
    }
}
