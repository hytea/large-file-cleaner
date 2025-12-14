use crate::file_info::{FileInfo, SortCriteria};
use rayon::prelude::*;

pub fn sort_files(files: &mut Vec<FileInfo>, criteria: SortCriteria) {
    match criteria {
        SortCriteria::SizeDescending => {
            files.par_sort_unstable_by(|a, b| b.size.cmp(&a.size));
        }
        SortCriteria::SizeAscending => {
            files.par_sort_unstable_by(|a, b| a.size.cmp(&b.size));
        }
        SortCriteria::DateNewest => {
            files.par_sort_unstable_by(|a, b| b.modified.cmp(&a.modified));
        }
        SortCriteria::DateOldest => {
            files.par_sort_unstable_by(|a, b| a.modified.cmp(&b.modified));
        }
        SortCriteria::PathAlpha => {
            files.par_sort_unstable_by(|a, b| a.path.cmp(&b.path));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::{Duration, Local};
    use std::path::PathBuf;

    #[test]
    fn test_sort_by_size_descending() {
        let now = Local::now();
        let mut files = vec![
            FileInfo::new(PathBuf::from("/a"), 100, now),
            FileInfo::new(PathBuf::from("/b"), 500, now),
            FileInfo::new(PathBuf::from("/c"), 200, now),
        ];

        sort_files(&mut files, SortCriteria::SizeDescending);

        assert_eq!(files[0].size, 500);
        assert_eq!(files[1].size, 200);
        assert_eq!(files[2].size, 100);
    }

    #[test]
    fn test_sort_by_size_ascending() {
        let now = Local::now();
        let mut files = vec![
            FileInfo::new(PathBuf::from("/a"), 100, now),
            FileInfo::new(PathBuf::from("/b"), 500, now),
            FileInfo::new(PathBuf::from("/c"), 200, now),
        ];

        sort_files(&mut files, SortCriteria::SizeAscending);

        assert_eq!(files[0].size, 100);
        assert_eq!(files[1].size, 200);
        assert_eq!(files[2].size, 500);
    }

    #[test]
    fn test_sort_by_date() {
        let now = Local::now();
        let mut files = vec![
            FileInfo::new(PathBuf::from("/a"), 100, now - Duration::days(2)),
            FileInfo::new(PathBuf::from("/b"), 200, now),
            FileInfo::new(PathBuf::from("/c"), 300, now - Duration::days(1)),
        ];

        sort_files(&mut files, SortCriteria::DateNewest);

        assert_eq!(files[0].path, PathBuf::from("/b"));
        assert_eq!(files[2].path, PathBuf::from("/a"));
    }

    #[test]
    fn test_sort_by_path() {
        let now = Local::now();
        let mut files = vec![
            FileInfo::new(PathBuf::from("/z"), 100, now),
            FileInfo::new(PathBuf::from("/a"), 200, now),
            FileInfo::new(PathBuf::from("/m"), 300, now),
        ];

        sort_files(&mut files, SortCriteria::PathAlpha);

        assert_eq!(files[0].path, PathBuf::from("/a"));
        assert_eq!(files[1].path, PathBuf::from("/m"));
        assert_eq!(files[2].path, PathBuf::from("/z"));
    }
}
