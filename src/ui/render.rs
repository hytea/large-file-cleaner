use crate::ui::app::{AppPhase, AppState};
use crate::utils::format_count;
use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style, Stylize},
    text::{Line, Span},
    widgets::{Block, Borders, List, ListItem, Paragraph, Wrap},
    Frame,
};

pub fn render(f: &mut Frame, app: &mut AppState) {
    let size = f.size();

    // Update viewport height based on actual terminal size
    let list_height = size.height.saturating_sub(8); // Reserve space for header/footer
    app.update_viewport_height(list_height as usize);

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),   // Header
            Constraint::Min(10),     // File list
            Constraint::Length(5),   // Footer (stats + help)
        ])
        .split(size);

    render_header(f, chunks[0], app);
    render_file_list(f, chunks[1], app);
    render_footer(f, chunks[2], app);
}

fn render_header(f: &mut Frame, area: Rect, app: &AppState) {
    let title = match app.phase {
        AppPhase::Scanning => {
            let path_display = app
                .current_path
                .as_ref()
                .and_then(|p| p.to_str())
                .unwrap_or("");
            format!(
                "Scanning... {} files scanned, {} large files found | {}",
                format_count(app.scanned_files),
                app.files.len(),
                path_display
            )
        }
        AppPhase::Interactive => {
            let total_size = humansize::format_size(app.total_size(), humansize::BINARY);
            format!(
                "Large File Cleaner - {} files ({}) - Sort: {}",
                app.files.len(),
                total_size,
                app.current_sort.display()
            )
        }
        AppPhase::Confirming => "Confirm Deletion".to_string(),
        AppPhase::Deleting => "Deleting Files...".to_string(),
        AppPhase::Completed => "Deletion Complete".to_string(),
    };

    let header = Paragraph::new(title)
        .block(Block::default().borders(Borders::ALL))
        .style(Style::default().fg(Color::Cyan).bold());

    f.render_widget(header, area);
}

fn render_file_list(f: &mut Frame, area: Rect, app: &AppState) {
    match app.phase {
        AppPhase::Interactive => {
            let items: Vec<ListItem> = app
                .files
                .iter()
                .skip(app.scroll_offset)
                .take(app.viewport_height)
                .enumerate()
                .map(|(i, file)| {
                    let actual_index = i + app.scroll_offset;
                    let checkbox = if file.selected { "[X]" } else { "[ ]" };
                    let is_current = actual_index == app.selected_index;

                    let style = if is_current {
                        Style::default()
                            .bg(Color::DarkGray)
                            .add_modifier(Modifier::BOLD)
                    } else {
                        Style::default()
                    };

                    // Truncate path if too long
                    let path_str = file.path.display().to_string();
                    let max_path_len = area.width.saturating_sub(40) as usize;
                    let display_path = if path_str.len() > max_path_len {
                        format!("...{}", &path_str[path_str.len() - max_path_len + 3..])
                    } else {
                        path_str
                    };

                    let line = Line::from(vec![
                        Span::raw(checkbox),
                        Span::raw(" "),
                        Span::styled(
                            format!("{:>10}", file.size_human()),
                            Style::default().fg(Color::Yellow),
                        ),
                        Span::raw("  "),
                        Span::styled(file.modified_human(), Style::default().fg(Color::Green)),
                        Span::raw("  "),
                        Span::raw(display_path),
                    ]);

                    ListItem::new(line).style(style)
                })
                .collect();

            let title = if app.files.is_empty() {
                "No large files found".to_string()
            } else {
                format!(
                    "Files ({}/{} visible)",
                    items.len(),
                    app.files.len()
                )
            };

            let list = List::new(items).block(Block::default().borders(Borders::ALL).title(title));

            f.render_widget(list, area);
        }
        AppPhase::Confirming => {
            let selected_count = app.selected_count();
            let selected_size =
                humansize::format_size(app.selected_total_size(), humansize::BINARY);

            let text = format!(
                "Are you sure you want to delete {} files ({})?\n\n\
                 Press 'y' to confirm, 'n' to cancel",
                selected_count, selected_size
            );

            let paragraph = Paragraph::new(text)
                .block(
                    Block::default()
                        .borders(Borders::ALL)
                        .title("Confirm Deletion"),
                )
                .wrap(Wrap { trim: true })
                .style(Style::default().fg(Color::Red).bold());

            f.render_widget(paragraph, area);
        }
        AppPhase::Completed => {
            if let Some(ref result) = app.deletion_result {
                let deleted_size = humansize::format_size(result.deleted_bytes, humansize::BINARY);

                let mut text = format!(
                    "Deletion complete!\n\n\
                     Deleted: {} files ({})\n",
                    result.deleted_count, deleted_size
                );

                if !result.errors.is_empty() {
                    text.push_str(&format!("\nErrors: {}\n", result.errors.len()));
                    for (path, error) in result.errors.iter().take(5) {
                        text.push_str(&format!("\n  {:?}: {}", path, error));
                    }
                    if result.errors.len() > 5 {
                        text.push_str(&format!("\n  ... and {} more", result.errors.len() - 5));
                    }
                }

                text.push_str("\n\nPress any key to exit");

                let paragraph = Paragraph::new(text)
                    .block(Block::default().borders(Borders::ALL).title("Complete"))
                    .wrap(Wrap { trim: true })
                    .style(Style::default().fg(Color::Green));

                f.render_widget(paragraph, area);
            }
        }
        _ => {}
    }
}

fn render_footer(f: &mut Frame, area: Rect, app: &AppState) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(2), Constraint::Length(3)])
        .split(area);

    // Stats
    let stats = if app.phase == AppPhase::Interactive {
        let selected_size = humansize::format_size(app.selected_total_size(), humansize::BINARY);
        format!(
            "Selected: {} files ({}) | Total: {} files ({})",
            app.selected_count(),
            selected_size,
            app.files.len(),
            humansize::format_size(app.total_size(), humansize::BINARY)
        )
    } else {
        String::new()
    };

    let stats_widget = Paragraph::new(stats).block(Block::default().borders(Borders::ALL));
    f.render_widget(stats_widget, chunks[0]);

    // Help text
    let help = match app.phase {
        AppPhase::Interactive => {
            "↑/↓/j/k: Navigate | Space: Toggle | a: Select All | A: Deselect | s/d/p: Sort | x: Delete | q: Quit"
        }
        AppPhase::Confirming => "y: Confirm | n: Cancel",
        AppPhase::Completed => "Press any key to exit",
        _ => "",
    };

    let help_widget = Paragraph::new(help).block(Block::default().borders(Borders::ALL).title("Help"));
    f.render_widget(help_widget, chunks[1]);
}
