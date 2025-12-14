use crate::deleter::DeletionResult;
use crate::file_info::{FileInfo, SortCriteria};
use std::path::PathBuf;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AppPhase {
    Scanning,
    Interactive,
    Confirming,
    Deleting,
    Completed,
}

pub struct AppState {
    pub phase: AppPhase,
    pub files: Vec<FileInfo>,
    pub current_sort: SortCriteria,

    // UI State
    pub selected_index: usize,
    pub scroll_offset: usize,
    pub viewport_height: usize,

    // Scanning progress
    pub scanned_files: usize,
    pub scanned_dirs: usize,
    pub current_path: Option<PathBuf>,

    // Deletion progress
    pub deletion_result: Option<DeletionResult>,

    pub should_quit: bool,
}

impl Default for AppState {
    fn default() -> Self {
        Self {
            phase: AppPhase::Scanning,
            files: Vec::new(),
            current_sort: SortCriteria::SizeDescending,
            selected_index: 0,
            scroll_offset: 0,
            viewport_height: 20,
            scanned_files: 0,
            scanned_dirs: 0,
            current_path: None,
            deletion_result: None,
            should_quit: false,
        }
    }
}

impl AppState {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn selected_count(&self) -> usize {
        self.files.iter().filter(|f| f.selected).count()
    }

    pub fn selected_total_size(&self) -> u64 {
        self.files.iter().filter(|f| f.selected).map(|f| f.size).sum()
    }

    pub fn total_size(&self) -> u64 {
        self.files.iter().map(|f| f.size).sum()
    }

    pub fn toggle_current_selection(&mut self) {
        if let Some(file) = self.files.get_mut(self.selected_index) {
            file.selected = !file.selected;
        }
    }

    pub fn select_all(&mut self) {
        for file in &mut self.files {
            file.selected = true;
        }
    }

    pub fn deselect_all(&mut self) {
        for file in &mut self.files {
            file.selected = false;
        }
    }

    pub fn move_cursor_up(&mut self) {
        if self.selected_index > 0 {
            self.selected_index -= 1;
            self.adjust_scroll();
        }
    }

    pub fn move_cursor_down(&mut self) {
        if self.selected_index < self.files.len().saturating_sub(1) {
            self.selected_index += 1;
            self.adjust_scroll();
        }
    }

    pub fn page_up(&mut self) {
        self.selected_index = self.selected_index.saturating_sub(self.viewport_height);
        self.adjust_scroll();
    }

    pub fn page_down(&mut self) {
        self.selected_index = (self.selected_index + self.viewport_height)
            .min(self.files.len().saturating_sub(1));
        self.adjust_scroll();
    }

    pub fn move_to_top(&mut self) {
        self.selected_index = 0;
        self.adjust_scroll();
    }

    pub fn move_to_bottom(&mut self) {
        self.selected_index = self.files.len().saturating_sub(1);
        self.adjust_scroll();
    }

    fn adjust_scroll(&mut self) {
        if self.selected_index < self.scroll_offset {
            self.scroll_offset = self.selected_index;
        } else if self.selected_index >= self.scroll_offset + self.viewport_height {
            self.scroll_offset = self.selected_index - self.viewport_height + 1;
        }
    }

    pub fn update_viewport_height(&mut self, height: usize) {
        self.viewport_height = height;
        self.adjust_scroll();
    }

    pub fn visible_files(&self) -> &[FileInfo] {
        let start = self.scroll_offset;
        let end = (start + self.viewport_height).min(self.files.len());
        &self.files[start..end]
    }
}
