# PotPacker 设计与实现文档

## 1. 概述

PotPacker 是一个命令行工具，用于扫描指定的 owner 目录，并将符合条件的 pot 组件打包成 `.ppk` 归档文件。

### 1.1 核心功能

- 扫描 owner 目录下的子目录（potname）
- 解析 `pot.yml` 配置文件
- 验证目录名与配置字段的匹配关系
- 生成 ZIP 格式的 `.ppk` 归档包

### 1.2 技术栈

- **语言**: Rust 2021 Edition
- **命令行解析**: clap 4.x（derive 宏模式）
- **YAML 解析**: serde_yaml 0.9
- **ZIP 压缩**: zip 2.x
- **目录遍历**: walkdir 2.x
- **日志框架**: log 0.4 + env_logger 0.11
- **错误处理**: anyhow 1.x

## 2. 架构设计

### 2.1 模块划分

```
src/
├── main.rs          # 程序入口、命令行解析、流程控制
├── config.rs        # pot.yml 配置结构定义与解析
├── scanner.rs       # 目录扫描与匹配逻辑
└── packer.rs        # ZIP 打包逻辑
```

### 2.2 数据流

```
┌─────────────────────────────────────────────────────────────────┐
│                         命令行参数                               │
│                   -p <owner_path> [-o <output>] [-v]            │
└─────────────────────────────────────────────────────────────────┘
                                │
                                ▼
┌─────────────────────────────────────────────────────────────────┐
│                       目录扫描 (scanner)                         │
│                                                                  │
│  1. 从指定路径获取 owner 名称                                     │
│  2. 遍历子目录（potname，跳过隐藏目录）                           │
│  3. 检查 pot.yml 是否存在                                        │
│  4. 解析 pot.yml                                                 │
│  5. 验证 owner == 指定路径目录名                                 │
│  6. 验证 potname == 子目录名                                     │
└─────────────────────────────────────────────────────────────────┘
                                │
                                ▼
┌─────────────────────────────────────────────────────────────────┐
│                       扫描结果 ScanResult                        │
│                                                                  │
│  ScanResult {                                                    │
│      owner: String,              // owner 名称                   │
│      matched_dirs: Vec<MatchedDir>,                              │
│  }                                                               │
│                                                                  │
│  MatchedDir {                                                    │
│      path: PathBuf,              // 完整路径                     │
│      owner: String,              // owner 名称                   │
│      potname: String,            // potname 名称                 │
│  }                                                               │
└─────────────────────────────────────────────────────────────────┘
                                │
                                ▼
┌─────────────────────────────────────────────────────────────────┐
│                    确定输出文件名                                 │
│                                                                  │
│  if -o 参数存在:                                                 │
│      output = 用户指定值                                         │
│  else:                                                           │
│      output = owner + ".ppk"                                     │
└─────────────────────────────────────────────────────────────────┘
                                │
                                ▼
┌─────────────────────────────────────────────────────────────────┐
│                       打包 (packer)                              │
│                                                                  │
│  1. 创建 ZIP 写入器                                              │
│  2. 遍历每个匹配目录                                              │
│  3. 递归添加文件（跳过隐藏文件）                                   │
│  4. 保留目录结构: owner/potname/...                              │
│  5. 完成压缩，生成 .ppk 文件                                     │
└─────────────────────────────────────────────────────────────────┘
                                │
                                ▼
┌─────────────────────────────────────────────────────────────────┐
│                         输出 .ppk 文件                           │
└─────────────────────────────────────────────────────────────────┘
```

## 3. 模块详解

### 3.1 config.rs - 配置模块

**职责**: 定义 `pot.yml` 的数据结构并提供解析功能。

```rust
/// pot.yml 配置结构
pub struct PotConfig {
    pub title: Option<String>,       // 沙箱标题
    pub version: Option<String>,     // 版本号
    pub description: Option<String>, // 描述信息
    pub owner: String,               // 所有者（必须字段）
    pub potname: String,             // pot 名称（必须字段）
    pub env: Vec<EnvVar>,            // 环境变量列表
}

/// 从文件加载配置
impl PotConfig {
    pub fn load(path: &Path) -> Result<Self>;
}
```

### 3.2 scanner.rs - 扫描模块

**职责**: 扫描 owner 目录，筛选符合条件的子目录。

```rust
/// 匹配成功的目录信息
pub struct MatchedDir {
    pub path: PathBuf,    // 完整路径
    pub owner: String,    // owner 名称
    pub potname: String,  // potname 名称
}

/// 扫描结果
pub struct ScanResult {
    pub owner: String,              // owner 名称
    pub matched_dirs: Vec<MatchedDir>,
}

/// 扫描 owner 目录，返回所有匹配的子目录
pub fn scan(owner_path: &Path) -> Result<ScanResult>;
```

**扫描流程**:
1. 验证指定路径存在且为目录
2. 从路径获取 owner 名称
3. 遍历子目录，跳过隐藏目录
4. 检查 `pot.yml` 是否存在
5. 解析 `pot.yml`，提取 `owner` 和 `potname`
6. 验证 `owner` 与路径目录名是否匹配（区分大小写）
7. 验证 `potname` 与子目录名是否匹配（区分大小写）
8. 匹配成功则加入结果列表

### 3.3 packer.rs - 打包模块

**职责**: 将匹配的目录打包成 ZIP 格式的 `.ppk` 文件。

```rust
/// 打包统计信息
pub struct PackStats {
    pub dir_count: usize,   // 目录数
    pub file_count: usize,  // 文件数
}

/// 将匹配的目录打包成 .ppk 文件
pub fn create_ppk(dirs: &[MatchedDir], output: &Path) -> Result<PackStats>;
```

### 3.4 main.rs - 入口模块

**职责**: 命令行解析、日志初始化、流程控制。

```rust
/// 命令行参数定义
#[derive(Parser)]
struct Cli {
    #[arg(short, long)]
    path: PathBuf,              // owner 目录路径（必填）
    
    #[arg(short, long)]
    output: Option<PathBuf>,    // 输出文件（可选，缺省自动生成）
    
    #[arg(short, long)]
    verbose: bool,              // 详细日志
}
```

**主流程**:
1. 解析命令行参数
2. 初始化日志
3. 调用 `scanner::scan()` 扫描目录
4. 检查是否有匹配结果，无匹配则报错退出
5. 确定输出文件名（用户指定或自动生成）
6. 调用 `packer::create_ppk()` 打包
7. 输出成功信息

## 4. 错误处理策略

| 错误类型 | 处理方式 | 退出码 |
|----------|----------|--------|
| 命令行参数缺失 | 显示帮助信息 | 2 |
| 指定路径不存在 | 报错退出 | 1 |
| pot.yml 解析失败 | 警告日志，跳过 | - |
| owner 不匹配 | 警告日志，跳过 | - |
| potname 不匹配 | 警告日志，跳过 | - |
| 无匹配目录 | 报错退出 | 1 |
| 输出文件写入失败 | 报错退出 | 1 |

## 5. 日志级别

| 级别 | 条件 | 输出内容 |
|------|------|----------|
| INFO | 始终 | 扫描开始、owner 名称、匹配成功、打包完成 |
| WARN | 始终 | 跳过的目录及原因 |
| DEBUG | `-v` | 详细的打包过程 |
| ERROR | 始终 | 致命错误 |

## 6. 依赖版本

```toml
[dependencies]
clap = { version = "4", features = ["derive"] }
anyhow = "1"
serde = { version = "1", features = ["derive"] }
serde_yaml = "0.9"
zip = "2"
walkdir = "2"
log = "0.4"
env_logger = "0.11"
```
