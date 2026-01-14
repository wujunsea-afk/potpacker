//! PotPacker - A command-line packaging tool for pot directories

mod config;
mod packer;
mod scanner;

use anyhow::{bail, Result};
use clap::Parser;
use log::{error, info};
use std::path::PathBuf;

/// PotPacker - A command-line packaging tool for pot directories
#[derive(Parser)]
#[command(name = "potpacker")]
#[command(author = "wuj")]
#[command(version = "0.1.0")]
#[command(about = "Pack pot directories into a .ppk archive", long_about = None)]
struct Cli {
    /// Path to the owner directory to scan
    #[arg(short, long)]
    path: PathBuf,

    /// Output file path (default: <owner>.ppk)
    #[arg(short, long)]
    output: Option<PathBuf>,

    /// Enable verbose output
    #[arg(short, long)]
    verbose: bool,
}

fn main() -> Result<()> {
    let cli = Cli::parse();

    // 初始化日志
    init_logger(cli.verbose);

    info!("Scanning: {}", cli.path.display());

    // 扫描目录，获取匹配的目录列表
    let scan_result = scanner::scan(&cli.path)?;

    // 检查是否有匹配结果
    if scan_result.matched_dirs.is_empty() {
        error!("No matching directories found in: {}", cli.path.display());
        bail!("No matching directories found. Please check your pot.yml files.");
    }

    info!("Found {} matching directories", scan_result.matched_dirs.len());

    // 确定输出文件路径
    let output_path = match cli.output {
        Some(path) => path,
        None => {
            // 自动生成：<owner>.ppk
            PathBuf::from(format!("{}.ppk", scan_result.owner))
        }
    };

    // 打包匹配的目录
    let stats = packer::create_ppk(&scan_result.matched_dirs, &output_path)?;

    println!(
        "✓ Successfully created: {} ({} directories, {} files)",
        output_path.display(),
        stats.dir_count,
        stats.file_count
    );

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
