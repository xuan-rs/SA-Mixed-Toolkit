// Small filesystem helpers used by the save scanner.
// 存档扫描使用的小型文件系统工具。

use std::fs;
use std::io;
use std::path::Path;

// Lists regular file names inside a directory.
// 列出目录中的普通文件名。
pub fn list_files(path: &Path) -> io::Result<Vec<String>> {
    let files = fs::read_dir(path)?
        .filter_map(|entry| entry.ok())
        .filter(|entry| entry.file_type().map(|t| t.is_file()).unwrap_or(false))
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .collect();
    Ok(files)
}

// Checks whether a path currently exists.
// 检查指定路径当前是否存在。
pub fn path_is_exists(path: &str) -> bool {
    Path::new(path).exists()
}
