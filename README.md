# Large File Cleaner

A high-performance terminal UI (TUI) application for finding and deleting large files on your disk. Built with Rust for maximum speed and safety.

![Large File Cleaner Demo](https://via.placeholder.com/800x400?text=Large+File+Cleaner+TUI)

## Features

- **Fast Parallel Scanning**: Uses all CPU cores to quickly scan your filesystem
- **Interactive Terminal UI**: Keyboard-driven interface similar to htop
- **Safe Deletion**: Moves files to trash by default (reversible)
- **Configurable Threshold**: Set minimum file size (default: 100 MB)
- **Multiple Sort Options**: Sort by size, date, or path
- **Batch Selection**: Easily select/deselect multiple files
- **Real-time Progress**: See scanning progress as it happens
- **Human-Readable Sizes**: File sizes displayed in MiB, GiB, etc.

## Installation

### From Source

```bash
# Clone or navigate to the project
cd large-file-cleaner

# Build release binary
cargo build --release

# Install to ~/.cargo/bin
cargo install --path .
```

The binary will be available at `~/.cargo/bin/large-file-cleaner`.

## Usage

### Basic Usage

```bash
# Scan home directory for files >= 100 MB
large-file-cleaner

# Scan specific directories
large-file-cleaner --paths ~/Downloads ~/Documents

# Set custom size threshold (in MB)
large-file-cleaner --min-size 500

# Include hidden files
large-file-cleaner --include-hidden

# Permanently delete instead of using trash
large-file-cleaner --permanent
```

### Keyboard Controls

#### Navigation
- `↑/↓` or `j/k`: Move cursor up/down
- `PgUp/PgDn` or `Ctrl-u/Ctrl-d`: Page up/down
- `Home/End` or `g/G`: Jump to top/bottom

#### Selection
- `Space` or `Enter`: Toggle file selection
- `a`: Select all files
- `A` (Shift+a): Deselect all files

#### Sorting
- `s`: Sort by size (descending)
- `S` (Shift+s): Sort by size (ascending)
- `d`: Sort by date (newest first)
- `D` (Shift+d): Sort by date (oldest first)
- `p` or `n`: Sort by path (alphabetical)

#### Actions
- `x` or `Delete`: Delete selected files
- `q` or `Esc` or `Ctrl-c`: Quit

### Configuration File

Create a config file at `~/.config/large-file-cleaner/config.toml`:

```toml
# Minimum file size in bytes (100 MB)
min_size_bytes = 104857600

# Paths to scan
scan_paths = ["/Users/yourusername"]

# Patterns to exclude
exclude_patterns = [
    "**/node_modules/**",
    "**/.git/**",
    "**/target/**",
    "**/.cargo/**"
]

# Skip hidden files/directories
skip_hidden = true

# Skip system directories
skip_system_dirs = true

# Use trash instead of permanent deletion
use_trash = true
```

Load the config file:

```bash
large-file-cleaner --config path/to/config.toml
```

## Command-Line Options

```
Options:
  -m, --min-size <MIN_SIZE>  Minimum file size in MB (default: 100)
  -p, --paths <PATHS>        Paths to scan (default: home directory)
      --include-hidden       Include hidden files
  -c, --config <CONFIG>      Use config file
      --permanent            Skip trash and permanently delete files
  -h, --help                 Print help
  -V, --version              Print version
```

## Performance

- **Scan Speed**: ~100k-500k files/second (depends on disk speed)
- **Memory Usage**: Bounded by channel buffer + visible files in UI
- **Sort Speed**: <1 second for 100k files (parallel sorting)
- **UI Refresh**: 60 FPS, viewport-only rendering

## Architecture

Built with modern Rust best practices:

- **ratatui**: Terminal UI framework
- **jwalk**: Parallel directory walking
- **rayon**: Parallel sorting
- **trash**: Safe file deletion to trash
- **clap**: Command-line argument parsing
- **crossbeam**: Thread-safe channels

## Safety Features

- **Default to Trash**: Files moved to trash by default (reversible)
- **Explicit Confirmation**: Always requires confirmation before deletion
- **Error Tracking**: Tracks and displays deletion errors
- **Skip System Files**: Skips hidden/system directories by default
- **Terminal Restoration**: Always restores terminal state on exit

## Development

### Building

```bash
# Debug build
cargo build

# Release build (optimized)
cargo build --release

# Run tests
cargo test
```

### Project Structure

```
large-file-cleaner/
├── src/
│   ├── main.rs              # Entry point, event loop
│   ├── lib.rs               # Library exports
│   ├── config.rs            # Configuration management
│   ├── scanner.rs           # Parallel file scanning
│   ├── file_info.rs         # Core data structures
│   ├── sorter.rs            # Parallel sorting
│   ├── deleter.rs           # Safe deletion
│   ├── utils.rs             # Formatting helpers
│   └── ui/
│       ├── app.rs           # Application state
│       ├── render.rs        # TUI rendering
│       ├── events.rs        # Keyboard handling
│       └── mod.rs
├── Cargo.toml
└── README.md
```

## Troubleshooting

### Application doesn't start
- Make sure your terminal supports ANSI colors
- Try updating your terminal emulator

### Scan is slow
- Reduce the number of paths to scan
- Increase the minimum size threshold
- Use `--exclude` patterns for large directories you don't care about

### Permission errors
- Some system directories require elevated permissions
- The app will skip files it can't access and continue

## License

This project is built for personal use. Feel free to modify and distribute as needed.

## Contributing

Contributions are welcome! Please feel free to submit issues or pull requests.

## Future Enhancements

- Filter by file extension or regex
- Duplicate file detection (by hash)
- Export results to CSV/JSON
- Dry run mode (preview without deleting)
- Timeline view (group by age)
- Cloud storage support (S3, Google Drive)

## Author

Built with Rust by Andrew Hyte

## Acknowledgments

- **ratatui** team for the excellent TUI framework
- **jwalk** for high-performance directory traversal
- Rust community for amazing libraries and tools
