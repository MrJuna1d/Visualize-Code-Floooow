use anyhow::Result;
use std::fs;
use std::path::{Path, PathBuf};

/// File reader module for reading source files
pub struct FileReader;

impl FileReader {
    /// Read the contents of a file
    pub fn read_file(file_path: &str) -> Result<String> {
        let path = Path::new(file_path);
        fs::read_to_string(path)
            .map_err(|e| anyhow::anyhow!("Failed to read file {}: {}", file_path, e))
    }

    /// Read multiple files from a directory
    pub fn read_directory(dir_path: &str) -> Result<Vec<(PathBuf, String)>> {
        let mut files = Vec::new();
        let path = Path::new(dir_path);

        if !path.is_dir() {
            return Err(anyhow::anyhow!("Path is not a directory: {}", dir_path));
        }

        for entry in walkdir::WalkDir::new(path) {
            let entry = entry?;
            let entry_path = entry.path();

            if entry_path.is_file() {
                // Only read source files (extend as needed)
                if let Some(ext) = entry_path.extension() {
                    let ext_str = ext.to_string_lossy();
                    if matches!(ext_str.as_ref(), "js" | "ts" | "jsx" | "tsx" | "mjs") {
                        let content = fs::read_to_string(entry_path)?;
                        files.push((entry_path.to_path_buf(), content));
                    }
                }
            }
        }

        Ok(files)
    }

    /// Check if a file exists
    pub fn file_exists(file_path: &str) -> bool {
        Path::new(file_path).exists()
    }

    /// Get the absolute path of a file
    pub fn absolute_path(file_path: &str) -> Result<PathBuf> {
        let path = Path::new(file_path);
        path.canonicalize()
            .map_err(|e| anyhow::anyhow!("Failed to get absolute path: {}", e))
    }
}

