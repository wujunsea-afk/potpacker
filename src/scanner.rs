//! 目录扫描模块

use crate::config::PotConfig;
use anyhow::{Context, Result};
use log::{debug, info, warn};
use std::fs;
use std::path::{Path, PathBuf};

/// 匹配成功的目录信息
#[derive(Debug)]
pub struct MatchedDir {
    /// 完整路径
    pub path: PathBuf,
    /// owner 名称（指定路径的目录名）
    pub owner: String,
    /// potname（子目录名）
    pub potname: String,
}

/// 扫描结果
pub struct ScanResult {
    /// owner 名称
    pub owner: String,
    /// 匹配的目录列表
    pub matched_dirs: Vec<MatchedDir>,
}

/// 扫描指定的 owner 目录，返回所有匹配的子目录
/// 
/// # 参数
/// - `owner_path`: owner 目录的路径（如 /path/to/potstack）
/// 
/// # 返回
/// - owner 名称（从路径获取）
/// - 匹配的目录列表
pub fn scan(owner_path: &Path) -> Result<ScanResult> {
    // 检查目录是否存在
    if !owner_path.exists() {
        anyhow::bail!("Path does not exist: {}", owner_path.display());
    }

    if !owner_path.is_dir() {
        anyhow::bail!("Path is not a directory: {}", owner_path.display());
    }

    // 从路径获取 owner 名称
    let owner = owner_path
        .file_name()
        .and_then(|n| n.to_str())
        .ok_or_else(|| anyhow::anyhow!("Invalid path: cannot extract directory name"))?
        .to_string();

    info!("Owner: {}", owner);

    let mut matched = Vec::new();

    // 遍历子目录（potname 级别）
    let entries = fs::read_dir(owner_path)
        .with_context(|| format!("Failed to read directory: {}", owner_path.display()))?;

    for entry in entries {
        let entry = match entry {
            Ok(e) => e,
            Err(e) => {
                warn!("Failed to read entry: {}", e);
                continue;
            }
        };

        let potname_path = entry.path();

        // 跳过非目录
        if !potname_path.is_dir() {
            continue;
        }

        let potname = match potname_path.file_name().and_then(|n| n.to_str()) {
            Some(name) => name.to_string(),
            None => continue,
        };

        // 跳过隐藏目录
        if potname.starts_with('.') {
            debug!("Ignore hidden directory: {}", potname);
            continue;
        }

        // 检查 pot.yml 是否存在
        let yml_path = potname_path.join("pot.yml");
        if !yml_path.exists() {
            warn!("Skip {}: pot.yml not found", potname);
            continue;
        }

        // 解析 pot.yml
        let config = match PotConfig::load(&yml_path) {
            Ok(config) => config,
            Err(e) => {
                warn!("Skip {}: failed to parse pot.yml: {}", potname, e);
                continue;
            }
        };

        // 匹配 owner（区分大小写）
        if config.owner != owner {
            warn!(
                "Skip {}: owner mismatch (expected: {}, got: {})",
                potname, owner, config.owner
            );
            continue;
        }

        // 匹配 potname（区分大小写）
        if config.potname != potname {
            warn!(
                "Skip {}: potname mismatch (expected: {}, got: {})",
                potname, potname, config.potname
            );
            continue;
        }

        // 匹配成功
        info!("Matched: {}/{}", owner, potname);
        matched.push(MatchedDir {
            path: potname_path,
            owner: owner.clone(),
            potname,
        });
    }

    Ok(ScanResult {
        owner,
        matched_dirs: matched,
    })
}
