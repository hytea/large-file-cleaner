use crate::config::Config;
use crate::file_info::FileInfo;
use crate::utils::system_time_to_datetime;
use crossbeam_channel::{bounded, Receiver, Sender};
use jwalk::WalkDir;
use std::path::PathBuf;
use std::thread;

#[derive(Debug)]
pub enum ScanEvent {
    FileFound(FileInfo),
    Progress { path: PathBuf, scanned_files: usize },
    Error(String),
    Complete { total_files: usize, total_dirs: usize },
}

pub struct Scanner {
    config: Config,
}

impl Scanner {
    pub fn new(config: Config) -> Self {
        Self { config }
    }

    pub fn scan(&self) -> Receiver<ScanEvent> {
        let (tx, rx) = bounded(10_000);
        let config = self.config.clone();

        thread::spawn(move || {
            Self::scan_worker(tx, config);
        });

        rx
    }

    fn scan_worker(tx: Sender<ScanEvent>, config: Config) {
        let mut total_files = 0;
        let mut total_dirs = 0;
        let mut scanned_files = 0;

        for scan_path in &config.scan_paths {
            let mut walker = WalkDir::new(scan_path)
                .skip_hidden(config.skip_hidden)
                .parallelism(jwalk::Parallelism::RayonDefaultPool {
                    busy_timeout: std::time::Duration::from_secs(1),
                });

            if let Some(max_depth) = config.max_depth {
                walker = walker.max_depth(max_depth);
            }

            for entry in walker {
                match entry {
                    Ok(entry) => {
                        let path = entry.path();

                        if entry.file_type().is_file() {
                            scanned_files += 1;

                            // Send progress updates every 100 files
                            if scanned_files % 100 == 0 {
                                if tx
                                    .send(ScanEvent::Progress {
                                        path: path.clone(),
                                        scanned_files,
                                    })
                                    .is_err()
                                {
                                    return; // Receiver dropped, stop scanning
                                }
                            }

                            match entry.metadata() {
                                Ok(metadata) => {
                                    let size = metadata.len();

                                    if size >= config.min_size_bytes {
                                        total_files += 1;

                                        let modified = metadata
                                            .modified()
                                            .map(system_time_to_datetime)
                                            .unwrap_or_else(|_| chrono::Local::now());

                                        let file_info = FileInfo::new(path, size, modified);

                                        if tx.send(ScanEvent::FileFound(file_info)).is_err() {
                                            return;
                                        }
                                    }
                                }
                                Err(e) => {
                                    let _ = tx.send(ScanEvent::Error(format!(
                                        "Could not read metadata for {:?}: {}",
                                        path, e
                                    )));
                                }
                            }
                        } else if entry.file_type().is_dir() {
                            total_dirs += 1;
                        }
                    }
                    Err(e) => {
                        let _ = tx.send(ScanEvent::Error(format!("Walk error: {}", e)));
                    }
                }
            }
        }

        let _ = tx.send(ScanEvent::Complete {
            total_files,
            total_dirs,
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::TempDir;

    #[test]
    fn test_scanner_finds_large_files() {
        let temp_dir = TempDir::new().unwrap();
        let temp_path = temp_dir.path();

        // Create a large file (2MB)
        let large_file = temp_path.join("large.bin");
        let data = vec![0u8; 2 * 1024 * 1024];
        fs::write(&large_file, data).unwrap();

        // Create a small file (1KB)
        let small_file = temp_path.join("small.txt");
        fs::write(&small_file, b"small").unwrap();

        let mut config = Config::default();
        config.scan_paths = vec![temp_path.to_path_buf()];
        config.min_size_bytes = 1024 * 1024; // 1MB threshold

        let scanner = Scanner::new(config);
        let rx = scanner.scan();

        let mut found_files = Vec::new();
        let mut completed = false;

        for event in rx {
            match event {
                ScanEvent::FileFound(file) => found_files.push(file),
                ScanEvent::Complete { .. } => {
                    completed = true;
                    break;
                }
                _ => {}
            }
        }

        assert!(completed);
        assert_eq!(found_files.len(), 1);
        assert_eq!(found_files[0].path, large_file);
    }
}
