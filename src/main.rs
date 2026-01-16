//! PotPacker - A command-line packaging tool for pot directories
//! 
//! Features:
//! - Zip compression
//! - ED25519 digital signature
//! - Custom PPK container format
//! - Pack from config file

mod config;
mod format;
mod ppk;
mod runner;
mod scanner;
mod sign;

use anyhow::{bail, Result};
use clap::{Parser, Subcommand};
use log::{error, info};
use std::path::PathBuf;

/// PotPacker - Pack pot directories with 7z compression and ED25519 signing
#[derive(Parser)]
#[command(name = "potpacker")]
#[command(author = "wuj")]
#[command(version = "1.0.1")]
#[command(about = "Pack pot directories into a signed .ppk archive", long_about = None)]
struct Cli {
    /// Path to scan for pot directories
    #[arg(short, long)]
    path: Option<PathBuf>,

    /// Output file path (default: <owner>.ppk)
    #[arg(short, long)]
    output: Option<PathBuf>,

    /// Key file for signing (required for single pack mode)
    #[arg(short, long)]
    key: Option<PathBuf>,

    /// Exclude directories by name (can be used multiple times)
    #[arg(short, long, action = clap::ArgAction::Append)]
    exclude: Vec<String>,

    /// Pack config file (pack.yaml)
    #[arg(short, long)]
    config: Option<PathBuf>,

    /// Enable verbose output
    #[arg(short = 'V', long, global = true)]
    verbose: bool,

    #[command(subcommand)]
    command: Option<Commands>,
}

#[derive(Subcommand)]
enum Commands {
    /// Generate a new ED25519 key pair
    Keygen {
        /// Output base name (will create <name>.key containing both keys)
        #[arg(short, long, default_value = "potpacker")]
        output: String,
    },

    /// Verify a .ppk file signature
    Verify {
        /// PPK file to verify
        #[arg(short, long)]
        file: PathBuf,

        /// Key file for public key verification (optional)
        #[arg(short, long)]
        key: Option<PathBuf>,
    },
}

fn main() -> Result<()> {
    let cli = Cli::parse();

    // 初始化日志
    init_logger(cli.verbose);

    match cli.command {
        Some(Commands::Keygen { output }) => {
            cmd_keygen(&output)?;
        }
        Some(Commands::Verify { file, key }) => {
            cmd_verify(&file, key.as_ref())?;
        }
        None => {
            // 检查是否为批量模式
            if let Some(config_path) = cli.config {
                // 批量模式
                if cli.path.is_some() {
                    bail!("Cannot use -c (config) and -p (path) together");
                }
                cmd_pack_config(&config_path)?;
            } else {
                // 单包模式
                let path = cli.path.ok_or_else(|| {
                    anyhow::anyhow!("Missing required argument: --path (-p) or --config (-c)\n\nUsage:\n  potpacker -p <PATH> -k <KEY> [-o <OUTPUT>]\n  potpacker -c <CONFIG>")
                })?;
                
                cmd_pack(&path, cli.output, cli.key.as_ref(), &cli.exclude)?;
            }
        }
    }

    Ok(())
}

/// 配置文件打包命令
fn cmd_pack_config(config_path: &PathBuf) -> Result<()> {
    info!("Loading config: {}", config_path.display());

    // 获取配置文件所在目录（用于解析相对路径）
    let config_dir = config_path
        .parent()
        .map(|p| p.to_path_buf())
        .unwrap_or_else(|| PathBuf::from("."));

    // 加载配置
    let config = runner::load_config(config_path)?;

    let scan_count = if config.include.is_empty() { 1 } else { config.include.len() };
    println!("Packing ({} scan paths)...", scan_count);
    println!();

    // 执行打包
    let result = runner::run_pack(&config, &config_dir)?;

    // 输出汇总
    println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");
    println!("✓ Successfully created {} packages", result.success);

    Ok(())
}

/// 打包命令
fn cmd_pack(path: &PathBuf, output: Option<PathBuf>, key_path: Option<&PathBuf>, exclude: &[String]) -> Result<()> {
    // 加载私钥
    let signing_key = if let Some(p) = key_path {
        let k = sign::load_private_key(p)?;
        info!("Loaded key file: {}", p.display());
        k
    } else {
        bail!("Missing key file. Use -k/--key to specify the key file.");
    };

    // 构建扫描选项
    let scan_options = scanner::ScanOptions {
        exclude: exclude.to_vec(),
    };

    // 扫描目录
    let scan_result = scanner::scan(path, &scan_options)?;

    // 确定输出文件路径
    let output_path = match output {
        Some(p) => p,
        None => PathBuf::from(format!("{}.ppk", scan_result.owner)),
    };

    // 打包
    let stats = ppk::create_ppk(&scan_result.matched_dirs, &output_path, &signing_key)?;

    println!(
        "✓ Successfully created: {} ({} directories, {} files, {} bytes compressed)",
        output_path.display(),
        stats.dir_count,
        stats.file_count,
        stats.compressed_size
    );

    Ok(())
}

/// 密钥生成命令
fn cmd_keygen(output_base: &str) -> Result<()> {
    let keypair = sign::KeyPair::generate();

    let key_path = PathBuf::from(format!("{}.key", output_base));

    keypair.save(&key_path)?;

    println!("✓ Key pair generated:");
    println!("  Key file: {}", key_path.display());
    println!();
    println!("⚠ Keep your key file secure and never share it!");

    Ok(())
}

/// 验签命令
fn cmd_verify(file: &PathBuf, key_path: Option<&PathBuf>) -> Result<()> {
    info!("Verifying: {}", file.display());

    // 加载用于比对的公钥（如果指定）
    let expected_public_key = if let Some(p) = key_path {
        info!("Using key file for public key verification: {}", p.display());
        Some(sign::load_public_key(p)?)
    } else {
        None
    };

    // 验证签名（带可选的公钥比对）
    ppk::verify_ppk(file, expected_public_key.as_ref())?;

    println!("✓ Signature verification successful: {}", file.display());

    Ok(())
}

/// 初始化日志系统
fn init_logger(verbose: bool) {
    let level = if verbose {
        log::LevelFilter::Debug
    } else {
        log::LevelFilter::Info
    };

    env_logger::Builder::new()
        .filter_level(level)
        .format_timestamp(None)
        .format_target(false)
        .init();
}
