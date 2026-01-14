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

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use tempfile::NamedTempFile;

    #[test]
    fn test_load_config() {
        let mut file = NamedTempFile::new().unwrap();
        writeln!(file, "
title: \"Test Pot\"
version: \"1.0.0\"
owner: \"testowner\"
potname: \"testpot\"
env:
  - name: TEST_VAR
    value: \"test_val\"
").unwrap();

        let config = PotConfig::load(file.path()).unwrap();
        assert_eq!(config.owner, "testowner");
        assert_eq!(config.potname, "testpot");
        assert_eq!(config.title.unwrap(), "Test Pot");
        assert_eq!(config.env.len(), 1);
        assert_eq!(config.env[0].name, "TEST_VAR");
        assert_eq!(config.env[0].value, "test_val");
    }

    #[test]
    fn test_missing_fields() {
        let mut file = NamedTempFile::new().unwrap();
        writeln!(file, "
owner: \"testowner\"
# Missing potname
").unwrap();

        let result = PotConfig::load(file.path());
        assert!(result.is_err());
    }
}
