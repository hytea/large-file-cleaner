use chrono::{DateTime, Local};
use std::path::PathBuf;

#[derive(Debug, Clone)]
pub struct FileInfo {
    pub path: PathBuf,
    pub size: u64,
    pub modified: DateTime<Local>,
    pub selected: bool,
}

impl FileInfo {
    pub fn new(path: PathBuf, size: u64, modified: DateTime<Local>) -> Self {
        Self {
            path,
            size,
            modified,
            selected: false,
        }
    }

    pub fn size_human(&self) -> String {
        humansize::format_size(self.size, humansize::BINARY)
    }

    pub fn modified_human(&self) -> String {
        self.modified.format("%Y-%m-%d %H:%M").to_string()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SortCriteria {
    SizeDescending,
    SizeAscending,
    DateNewest,
    DateOldest,
    PathAlpha,
}

impl SortCriteria {
    pub fn display(&self) -> &'static str {
        match self {
            SortCriteria::SizeDescending => "Size ↓",
            SortCriteria::SizeAscending => "Size ↑",
            SortCriteria::DateNewest => "Date ↓",
            SortCriteria::DateOldest => "Date ↑",
            SortCriteria::PathAlpha => "Path A-Z",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    #[test]
    fn test_file_info_creation() {
        let path = PathBuf::from("/test/file.txt");
        let size = 1024 * 1024 * 150; // 150 MB
        let modified = Local::now();

        let file_info = FileInfo::new(path.clone(), size, modified);

        assert_eq!(file_info.path, path);
        assert_eq!(file_info.size, size);
        assert_eq!(file_info.selected, false);
    }

    #[test]
    fn test_size_human() {
        let file_info = FileInfo::new(
            PathBuf::from("/test/file.txt"),
            1024 * 1024 * 150,
            Local::now(),
        );

        assert_eq!(file_info.size_human(), "150 MiB");
    }

    #[test]
    fn test_modified_human() {
        let file_info = FileInfo::new(
            PathBuf::from("/test/file.txt"),
            1024 * 1024,
            Local::now(),
        );

        let formatted = file_info.modified_human();
        assert!(formatted.contains("-"));
        assert!(formatted.contains(":"));
    }
}
