//! PotPacker - A command-line packaging tool for pot directories
//! 
//! Features:
//! - Zip compression
//! - ED25519 digital signature
//! - Custom PPK container format
//! - Batch packing from config file

mod batch;
mod config;
mod format;
mod packer;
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
#[command(version = "0.2.0")]
#[command(about = "Pack pot directories into a signed .ppk archive", long_about = None)]
struct Cli {
    /// Path to the owner directory to scan (for single packing)
    #[arg(short, long)]
    path: Option<PathBuf>,

    /// Output file path (default: <owner>.ppk)
    #[arg(short, long)]
    output: Option<PathBuf>,

    /// Private key file for signing (single pack mode, default: built-in)
    #[arg(short, long)]
    key: Option<PathBuf>,

    /// Batch config file for multiple packages
    #[arg(short, long)]
    config: Option<PathBuf>,

    /// Enable verbose output
    #[arg(short, long, global = true)]
    verbose: bool,

    #[command(subcommand)]
    command: Option<Commands>,
}

#[derive(Subcommand)]
enum Commands {
    /// Generate a new ED25519 key pair
    Keygen {
        /// Output base name (will create <name>.key and <name>.pub)
        #[arg(short, long, default_value = "potpacker")]
        output: String,
    },

    /// Verify a .ppk file signature
    Verify {
        /// PPK file to verify
        #[arg(short, long)]
        file: PathBuf,

        /// Public key file for verification (default: built-in)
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
                cmd_batch(&config_path)?;
            } else {
                // 单包模式
                let path = cli.path.ok_or_else(|| {
                    anyhow::anyhow!("Missing required argument: --path (-p) or --config (-c)\n\nUsage:\n  potpacker -p <PATH> [-k <KEY>] [-o <OUTPUT>]\n  potpacker -c <CONFIG>")
                })?;
                
                cmd_pack(&path, cli.output, cli.key.as_ref())?;
            }
        }
    }

    Ok(())
}

/// 批量打包命令
fn cmd_batch(config_path: &PathBuf) -> Result<()> {
    info!("Loading config: {}", config_path.display());

    // 获取配置文件所在目录（用于解析相对路径）
    let config_dir = config_path
        .parent()
        .map(|p| p.to_path_buf())
        .unwrap_or_else(|| PathBuf::from("."));

    // 加载配置
    let config = batch::load_config(config_path)?;

    println!("Batch packing {} packages...", config.packages.len());
    println!();

    // 执行批量打包
    let result = batch::run_batch(&config, &config_dir)?;

    // 输出汇总
    println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");
    if result.failed == 0 {
        println!("✓ Successfully created {} packages", result.success);
    } else {
        println!(
            "⚠ Completed: {} success, {} failed",
            result.success, result.failed
        );
    }

    if result.failed > 0 {
        bail!("{} packages failed to build", result.failed);
    }

    Ok(())
}

/// 打包命令
fn cmd_pack(path: &PathBuf, output: Option<PathBuf>, key_path: Option<&PathBuf>) -> Result<()> {
    info!("Scanning: {}", path.display());

    // 加载私钥
    let signing_key = if let Some(p) = key_path {
        let k = sign::load_private_key(p)?;
        info!("Loaded private key: {}", p.display());
        k
    } else {
        info!("Using built-in default key for signing");
        sign::load_default_private_key()?
    };

    // 扫描目录
    let scan_result = scanner::scan(path)?;

    // 检查是否有匹配结果
    if scan_result.matched_dirs.is_empty() {
        error!("No matching directories found in: {}", path.display());
        bail!("No matching directories found. Please check your pot.yml files.");
    }

    info!("Found {} matching directories", scan_result.matched_dirs.len());

    // 确定输出文件路径
    let output_path = match output {
        Some(p) => p,
        None => PathBuf::from(format!("{}.ppk", scan_result.owner)),
    };

    // 打包
    let stats = packer::create_ppk(&scan_result.matched_dirs, &output_path, &signing_key)?;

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

    let priv_path = PathBuf::from(format!("{}.key", output_base));
    let pub_path = PathBuf::from(format!("{}.pub", output_base));

    keypair.save_private_key(&priv_path)?;
    keypair.save_public_key(&pub_path)?;

    println!("✓ Key pair generated:");
    println!("  Private key: {}", priv_path.display());
    println!("  Public key:  {}", pub_path.display());
    println!();
    println!("⚠ Keep your private key secure and never share it!");

    Ok(())
}

/// 验签命令
fn cmd_verify(file: &PathBuf, key_path: Option<&PathBuf>) -> Result<()> {
    info!("Verifying: {}", file.display());

    // 加载公钥
    let public_key = if let Some(p) = key_path {
        let k = sign::load_public_key(p)?;
        info!("Loaded public key: {}", p.display());
        k
    } else {
        info!("Using built-in default key for verification");
        sign::load_default_public_key()?
    };

    // 验证签名
    packer::verify_ppk(file, &public_key)?;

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
