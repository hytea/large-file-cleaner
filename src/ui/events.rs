use crate::file_info::SortCriteria;
use crate::ui::app::AppPhase;
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

#[derive(Debug)]
pub enum Action {
    MoveUp,
    MoveDown,
    PageUp,
    PageDown,
    MoveToTop,
    MoveToBottom,
    ToggleSelection,
    SelectAll,
    DeselectAll,
    Sort(SortCriteria),
    Delete,
    Confirm,
    Cancel,
    Quit,
}

pub fn handle_key(key: KeyEvent, phase: &AppPhase) -> Option<Action> {
    match phase {
        AppPhase::Interactive => match (key.code, key.modifiers) {
            // Quit
            (KeyCode::Char('q'), _) | (KeyCode::Char('c'), KeyModifiers::CONTROL) => {
                Some(Action::Quit)
            }
            (KeyCode::Esc, _) => Some(Action::Quit),

            // Navigation - Vim style
            (KeyCode::Char('k'), _) => Some(Action::MoveUp),
            (KeyCode::Char('j'), _) => Some(Action::MoveDown),
            (KeyCode::Char('u'), KeyModifiers::CONTROL) => Some(Action::PageUp),
            (KeyCode::Char('d'), KeyModifiers::CONTROL) => Some(Action::PageDown),
            (KeyCode::Char('g'), _) => Some(Action::MoveToTop),
            (KeyCode::Char('G'), KeyModifiers::SHIFT) => Some(Action::MoveToBottom),

            // Navigation - Arrow keys
            (KeyCode::Up, _) => Some(Action::MoveUp),
            (KeyCode::Down, _) => Some(Action::MoveDown),
            (KeyCode::PageUp, _) => Some(Action::PageUp),
            (KeyCode::PageDown, _) => Some(Action::PageDown),
            (KeyCode::Home, _) => Some(Action::MoveToTop),
            (KeyCode::End, _) => Some(Action::MoveToBottom),

            // Selection
            (KeyCode::Char(' '), _) | (KeyCode::Enter, _) => Some(Action::ToggleSelection),
            (KeyCode::Char('a'), _) => Some(Action::SelectAll),
            (KeyCode::Char('A'), KeyModifiers::SHIFT) => Some(Action::DeselectAll),

            // Sorting
            (KeyCode::Char('s'), _) => Some(Action::Sort(SortCriteria::SizeDescending)),
            (KeyCode::Char('S'), KeyModifiers::SHIFT) => {
                Some(Action::Sort(SortCriteria::SizeAscending))
            }
            (KeyCode::Char('d'), _) => Some(Action::Sort(SortCriteria::DateNewest)),
            (KeyCode::Char('D'), KeyModifiers::SHIFT) => {
                Some(Action::Sort(SortCriteria::DateOldest))
            }
            (KeyCode::Char('p'), _) | (KeyCode::Char('n'), _) => {
                Some(Action::Sort(SortCriteria::PathAlpha))
            }

            // Delete
            (KeyCode::Char('x'), _) | (KeyCode::Delete, _) => Some(Action::Delete),

            _ => None,
        },

        AppPhase::Confirming => match key.code {
            KeyCode::Char('y') | KeyCode::Char('Y') => Some(Action::Confirm),
            KeyCode::Char('n') | KeyCode::Char('N') | KeyCode::Esc => Some(Action::Cancel),
            _ => None,
        },

        AppPhase::Completed => match key.code {
            _ => Some(Action::Quit),
        },

        _ => None,
    }
}
