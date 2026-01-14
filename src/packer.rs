//! ZIP 打包模块

use crate::scanner::MatchedDir;
use anyhow::{Context, Result};
use log::{debug, info};
use std::fs::File;
use std::io::{Read, Write};
use std::path::Path;
use walkdir::WalkDir;
use zip::write::SimpleFileOptions;
use zip::ZipWriter;

/// 打包统计信息
pub struct PackStats {
    pub dir_count: usize,
    pub file_count: usize,
}

/// 将匹配的目录打包成 .ppk 文件
pub fn create_ppk(dirs: &[MatchedDir], output: &Path) -> Result<PackStats> {
    let file = File::create(output)
        .with_context(|| format!("Failed to create output file: {}", output.display()))?;

    let mut zip = ZipWriter::new(file);
    let options = SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated)
        .unix_permissions(0o644);

    let mut file_count = 0;

    for dir in dirs {
        debug!("Packing directory: {}/{}", dir.owner, dir.potname);

        for entry in WalkDir::new(&dir.path) {
            let entry = entry.with_context(|| {
                format!("Failed to walk directory: {}", dir.path.display())
            })?;

            let entry_path = entry.path();

            // 获取文件/目录名
            let name = match entry_path.file_name().and_then(|n| n.to_str()) {
                Some(name) => name,
                None => continue,
            };

            // 跳过隐藏文件和目录
            if name.starts_with('.') {
                debug!("Skip hidden: {}", entry_path.display());
                continue;
            }

            // 计算相对于二级目录的路径
            let relative_path = entry_path
                .strip_prefix(&dir.path)
                .with_context(|| "Failed to strip prefix")?;

            // 构建 zip 内的路径: owner/potname/...
            let zip_path = if relative_path.as_os_str().is_empty() {
                // 这是二级目录本身
                format!("{}/{}", dir.owner, dir.potname)
            } else {
                format!(
                    "{}/{}/{}",
                    dir.owner,
                    dir.potname,
                    relative_path.to_string_lossy()
                )
            };

            if entry.file_type().is_dir() {
                // 添加目录
                let dir_path = format!("{}/", zip_path);
                zip.add_directory(&dir_path, options)
                    .with_context(|| format!("Failed to add directory: {}", dir_path))?;
                debug!("Added directory: {}", dir_path);
            } else if entry.file_type().is_file() {
                // 添加文件
                zip.start_file(&zip_path, options)
                    .with_context(|| format!("Failed to start file: {}", zip_path))?;

                let mut file = File::open(entry_path)
                    .with_context(|| format!("Failed to open file: {}", entry_path.display()))?;

                let mut buffer = Vec::new();
                file.read_to_end(&mut buffer)
                    .with_context(|| format!("Failed to read file: {}", entry_path.display()))?;

                zip.write_all(&buffer)
                    .with_context(|| format!("Failed to write file: {}", zip_path))?;

                debug!("Added file: {}", zip_path);
                file_count += 1;
            }
        }
    }

    zip.finish().with_context(|| "Failed to finish zip file")?;

    info!(
        "Created: {} ({} directories, {} files)",
        output.display(),
        dirs.len(),
        file_count
    );

    Ok(PackStats {
        dir_count: dirs.len(),
        file_count,
    })
}
