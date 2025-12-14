use anyhow::Result;
use clap::Parser;
use crossterm::{
    event::{self, DisableMouseCapture, EnableMouseCapture, Event},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use large_file_cleaner::{
    config::Config,
    deleter::Deleter,
    scanner::{ScanEvent, Scanner},
    sorter,
    ui::{
        app::{AppPhase, AppState},
        events::{handle_key, Action},
        render,
    },
};
use ratatui::{backend::CrosstermBackend, Terminal};
use std::io;
use std::path::PathBuf;
use std::time::Duration;

#[derive(Parser)]
#[command(name = "large-file-cleaner")]
#[command(about = "Find and delete large files interactively", long_about = None)]
#[command(version)]
struct Cli {
    /// Minimum file size in MB (default: 100)
    #[arg(short, long, default_value = "100")]
    min_size: u64,

    /// Paths to scan (default: home directory)
    #[arg(short, long)]
    paths: Vec<PathBuf>,

    /// Include hidden files
    #[arg(long)]
    include_hidden: bool,

    /// Use config file
    #[arg(short, long)]
    config: Option<PathBuf>,

    /// Skip trash and permanently delete files
    #[arg(long)]
    permanent: bool,
}

fn main() -> Result<()> {
    let cli = Cli::parse();

    // Load or create config
    let mut config = if let Some(config_path) = cli.config {
        Config::load_from_file(&config_path)?
    } else {
        Config::load_or_default()
    };

    // Override with CLI args
    if !cli.paths.is_empty() {
        config.scan_paths = cli.paths;
    }
    config.min_size_bytes = cli.min_size * 1024 * 1024;
    config.skip_hidden = !cli.include_hidden;
    config.use_trash = !cli.permanent;

    // Setup terminal
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen, EnableMouseCapture)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    // Run application
    let res = run_app(&mut terminal, config);

    // Restore terminal
    disable_raw_mode()?;
    execute!(
        terminal.backend_mut(),
        LeaveAlternateScreen,
        DisableMouseCapture
    )?;
    terminal.show_cursor()?;

    if let Err(err) = res {
        eprintln!("Error: {}", err);
    }

    Ok(())
}

fn run_app<B: io::Write>(
    terminal: &mut Terminal<CrosstermBackend<B>>,
    config: Config,
) -> Result<()> {
    let mut app = AppState::new();

    // Phase 1: Scanning
    app.phase = AppPhase::Scanning;
    let scanner = Scanner::new(config.clone());
    let scan_rx = scanner.scan();

    loop {
        terminal.draw(|f| render::render(f, &mut app))?;

        match app.phase {
            AppPhase::Scanning => {
                // Non-blocking event handling during scan
                if event::poll(Duration::from_millis(50))? {
                    if let Event::Key(key) = event::read()? {
                        if let Some(Action::Quit) = handle_key(key, &app.phase) {
                            break;
                        }
                    }
                }

                // Process scan events
                match scan_rx.try_recv() {
                    Ok(ScanEvent::FileFound(file)) => {
                        app.files.push(file);
                    }
                    Ok(ScanEvent::Progress {
                        path,
                        scanned_files,
                    }) => {
                        app.current_path = Some(path);
                        app.scanned_files = scanned_files;
                    }
                    Ok(ScanEvent::Error(_)) => {
                        // Log error but continue
                    }
                    Ok(ScanEvent::Complete {
                        total_files: _,
                        total_dirs,
                    }) => {
                        app.scanned_dirs = total_dirs;
                        sorter::sort_files(&mut app.files, app.current_sort);
                        app.phase = AppPhase::Interactive;
                    }
                    Err(_) => {
                        // Channel empty, continue
                    }
                }
            }

            AppPhase::Interactive => {
                // Blocking wait for user input
                if let Event::Key(key) = event::read()? {
                    if let Some(action) = handle_key(key, &app.phase) {
                        match action {
                            Action::Quit => break,
                            Action::MoveUp => app.move_cursor_up(),
                            Action::MoveDown => app.move_cursor_down(),
                            Action::PageUp => app.page_up(),
                            Action::PageDown => app.page_down(),
                            Action::MoveToTop => app.move_to_top(),
                            Action::MoveToBottom => app.move_to_bottom(),
                            Action::ToggleSelection => {
                                app.toggle_current_selection();
                                app.move_cursor_down();
                            }
                            Action::SelectAll => app.select_all(),
                            Action::DeselectAll => app.deselect_all(),
                            Action::Sort(criteria) => {
                                app.current_sort = criteria;
                                sorter::sort_files(&mut app.files, criteria);
                                app.selected_index = 0;
                                app.scroll_offset = 0;
                            }
                            Action::Delete => {
                                if app.selected_count() > 0 {
                                    app.phase = AppPhase::Confirming;
                                }
                            }
                            _ => {}
                        }
                    }
                }
            }

            AppPhase::Confirming => {
                if let Event::Key(key) = event::read()? {
                    match handle_key(key, &app.phase) {
                        Some(Action::Confirm) => {
                            app.phase = AppPhase::Deleting;

                            // Perform deletion
                            let deleter = Deleter::new(config.use_trash);
                            let result = deleter.delete_selected(&app.files);

                            // Remove deleted files from the list
                            app.files.retain(|f| !f.selected);
                            app.selected_index = app.selected_index.min(app.files.len().saturating_sub(1));

                            app.deletion_result = Some(result);
                            app.phase = AppPhase::Completed;
                        }
                        Some(Action::Cancel) => {
                            app.phase = AppPhase::Interactive;
                        }
                        _ => {}
                    }
                }
            }

            AppPhase::Completed => {
                // Wait for any key to exit
                if event::poll(Duration::from_millis(100))? {
                    event::read()?;
                    break;
                }
            }

            _ => {}
        }

        if app.should_quit {
            break;
        }
    }

    Ok(())
}
