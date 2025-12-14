use crate::file_info::FileInfo;
use anyhow::{Context, Result};
use std::path::{Path, PathBuf};

#[derive(Default)]
pub struct DeletionResult {
    pub deleted_count: usize,
    pub deleted_bytes: u64,
    pub errors: Vec<(PathBuf, String)>,
}

pub struct Deleter {
    use_trash: bool,
}

impl Deleter {
    pub fn new(use_trash: bool) -> Self {
        Self { use_trash }
    }

    pub fn delete_file(&self, path: &Path) -> Result<()> {
        if self.use_trash {
            trash::delete(path)
                .with_context(|| format!("Failed to move to trash: {:?}", path))?;
        } else {
            std::fs::remove_file(path)
                .with_context(|| format!("Failed to delete: {:?}", path))?;
        }
        Ok(())
    }

    pub fn delete_selected(&self, files: &[FileInfo]) -> DeletionResult {
        let mut result = DeletionResult::default();

        for file in files.iter().filter(|f| f.selected) {
            match self.delete_file(&file.path) {
                Ok(()) => {
                    result.deleted_count += 1;
                    result.deleted_bytes += file.size;
                }
                Err(e) => {
                    result.errors.push((file.path.clone(), e.to_string()));
                }
            }
        }

        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Local;
    use std::fs;
    use tempfile::TempDir;

    #[test]
    fn test_delete_to_trash() {
        let temp_dir = TempDir::new().unwrap();
        let test_file = temp_dir.path().join("test.txt");
        fs::write(&test_file, b"test content").unwrap();

        assert!(test_file.exists());

        let deleter = Deleter::new(true);
        let result = deleter.delete_file(&test_file);

        assert!(result.is_ok());
        assert!(!test_file.exists());
    }

    #[test]
    fn test_delete_selected_files() {
        let temp_dir = TempDir::new().unwrap();
        let now = Local::now();

        let file1 = temp_dir.path().join("file1.txt");
        let file2 = temp_dir.path().join("file2.txt");

        fs::write(&file1, b"content1").unwrap();
        fs::write(&file2, b"content2").unwrap();

        let mut files = vec![
            FileInfo {
                path: file1.clone(),
                size: 8,
                modified: now,
                selected: true,
            },
            FileInfo {
                path: file2.clone(),
                size: 8,
                modified: now,
                selected: false,
            },
        ];

        let deleter = Deleter::new(true);
        let result = deleter.delete_selected(&files);

        assert_eq!(result.deleted_count, 1);
        assert_eq!(result.deleted_bytes, 8);
        assert!(result.errors.is_empty());
        assert!(!file1.exists());
        assert!(file2.exists());
    }
}
