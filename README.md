# PomodoroTUI 🍅

A beautiful, terminal-based Pomodoro timer built with Rust and [Ratatui](https://github.com/ratatui-org/ratatui). Focus on your work with this elegant command-line productivity tool.

![Pomodoro Technique](https://img.shields.io/badge/Technique-Pomodoro-red)
![Rust](https://img.shields.io/badge/Language-Rust-orange)
![License](https://img.shields.io/badge/License-MIT-blue)

## Features ✨

- 🎯 **Classic Pomodoro Technique**: 25-minute work sessions with breaks
- ⏸️ **Pause/Resume**: Control your timer with simple keyboard shortcuts
- 🔄 **Auto-cycling**: Automatically switches between work and break sessions
- 📊 **Progress Tracking**: Visual progress bar and completed pomodoro counter
- 🎨 **Beautiful TUI**: Clean, modern terminal interface
- ⚡ **Lightweight**: Fast and efficient, minimal resource usage

## Installation 📦

### Prerequisites

- [Rust](https://www.rust-lang.org/tools/install) (version 1.70 or later)
- A terminal that supports ANSI escape codes (most modern terminals)

### Build from Source

1. Clone the repository:
```bash
git clone https://github.com/efeecllk/pomodorotui.git
cd pomodorotui
```

2. Build the project:
```bash
cargo build --release
```

3. Run the application:
```bash
cargo run --release
```

Or install it globally:
```bash
cargo install --path .
```

After installation, you can run it from anywhere with:
```bash
pomodrotui
```

## Usage 🚀

### Starting the Timer

Simply run the application:
```bash
cargo run --release
```

### Keyboard Controls

| Key | Action |
|-----|--------|
| `Space` | Start/Pause the timer |
| `r` | Reset the current session |
| `q` | Quit the application |

### How It Works

1. **Work Session**: 25 minutes of focused work
2. **Short Break**: 5 minutes break (after each work session, except every 4th)
3. **Long Break**: 15 minutes break (after every 4 work sessions)

The timer automatically cycles through these phases, helping you maintain a healthy work rhythm.

## Configuration ⚙️

The default configuration uses the classic Pomodoro timings:
- Work: 25 minutes
- Short Break: 5 minutes
- Long Break: 15 minutes
- Long break every: 4 pomodoros

To customize these values, edit the `Config` struct in `src/config.rs`:

```rust
impl Default for Config {
    fn default() -> Self {
        Self {
            work_duration_secs: 25 * 60,      // 25 minutes
            short_break_secs: 5 * 60,        // 5 minutes
            long_break_secs: 15 * 60,        // 15 minutes
            long_break_every: 4,             // Every 4 pomodoros
        }
    }
}
```

## Screenshots 📸

The application displays:
- Current phase (Work/Short Break/Long Break)
- Timer state (Running/Paused/Stopped)
- Time remaining in MM:SS format
- Progress bar showing completion percentage
- Completed pomodoro count
- Next phase indicator

## Project Structure 📁

```
pomodorotui/
├── Cargo.toml          # Project configuration
├── README.md           # This file
├── LICENSE             # MIT License
└── src/
    ├── main.rs         # Application entry point
    ├── app.rs          # Main application logic
    ├── config.rs       # Configuration settings
    ├── timer.rs        # Timer implementation
    └── ui.rs           # User interface rendering
```

## Development 🛠️

### Running in Development Mode

```bash
cargo run
```

### Running Tests

```bash
cargo test
```

### Building for Release

```bash
cargo build --release
```

The optimized binary will be in `target/release/pomodrotui` (or `pomodrotui.exe` on Windows).

## Requirements 📋

- **Rust**: 1.70 or later
- **Terminal**: Any terminal that supports ANSI escape codes
  - macOS: Terminal.app, iTerm2
  - Linux: GNOME Terminal, Konsole, Alacritty
  - Windows: Windows Terminal, PowerShell (with ANSI support)

## Troubleshooting 🔧

### Terminal Display Issues

If the UI doesn't render correctly:
- Ensure your terminal supports ANSI escape codes
- Try resizing your terminal window
- Check that your terminal is at least 80x24 characters

### Build Errors

If you encounter build errors:
- Ensure you have the latest stable Rust version: `rustup update stable`
- Clear the build cache: `cargo clean`
- Rebuild: `cargo build --release`

## Contributing 🤝

Contributions are welcome! Please feel free to submit a Pull Request.

1. Fork the repository
2. Create your feature branch (`git checkout -b feature/AmazingFeature`)
3. Commit your changes (`git commit -m 'Add some AmazingFeature'`)
4. Push to the branch (`git push origin feature/AmazingFeature`)
5. Open a Pull Request

## License 📄

This project is licensed under the MIT License - see the [LICENSE](LICENSE) file for details.

## Acknowledgments 🙏

- Built with [Ratatui](https://github.com/ratatui-org/ratatui) - A TUI library for Rust
- Inspired by the [Pomodoro Technique](https://en.wikipedia.org/wiki/Pomodoro_Technique) by Francesco Cirillo

## Author 👤

Efe Çelik - [@efeecllk](https://github.com/efeecllk)

---

**Happy Focusing! 🍅⏰**
