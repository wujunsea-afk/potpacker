//! pot.yml 配置文件结构定义与解析

use anyhow::{Context, Result};
use serde::Deserialize;
use std::fs;
use std::path::Path;

/// pot.yml 配置结构
#[derive(Debug, Deserialize)]
pub struct PotConfig {
    /// 沙箱标题
    pub title: Option<String>,
    /// 版本号
    pub version: Option<String>,
    /// 描述信息
    pub description: Option<String>,
    /// 所有者（必须与一级目录名匹配）
    pub owner: String,
    /// pot 名称（必须与二级目录名匹配）
    pub potname: String,
    /// 环境变量列表
    #[serde(default)]
    pub env: Vec<EnvVar>,
}

/// 环境变量定义
#[derive(Debug, Deserialize)]
pub struct EnvVar {
    pub name: String,
    pub value: String,
}

impl PotConfig {
    /// 从文件路径加载配置
    pub fn load(path: &Path) -> Result<Self> {
        let content = fs::read_to_string(path)
            .with_context(|| format!("Failed to read pot.yml: {}", path.display()))?;
        
        let config: PotConfig = serde_yaml::from_str(&content)
            .with_context(|| format!("Failed to parse pot.yml: {}", path.display()))?;
        
        Ok(config)
    }
}
