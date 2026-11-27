use std::fs;
use std::io;
use std::path::Path;

pub fn list_files(path: &Path) -> io::Result<Vec<String>> {
    let files = fs::read_dir(path)?
        .filter_map(|entry| entry.ok())
        .filter(|entry| entry.file_type().map(|t| t.is_file()).unwrap_or(false))
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .collect();
    Ok(files)
}

pub fn path_is_exists(path: &str) -> bool {
    Path::new(path).exists()
}
