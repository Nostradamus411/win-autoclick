# Win Autoclick

A simple and elegant autoclicker for Windows computers.

## Features

- Configurable click rate (1-500 clicks per second)
- Selectable mouse button (left, middle, right)
- Stationary delay before autoclicking starts (minimum 1 second)
- Automatic stop when mouse moves
- Start/stop controls

## Installation

### From Source

1. Install Rust: https://rustup.rs/
2. Clone the repository
3. Run `cargo build --release`
4. Execute `target/release/win-autoclick.exe`

### From Releases

Download the latest release from the [Releases](https://github.com/Nostradamus411/win-autoclick/releases) page.

## Usage

1. Launch the application
2. Set your desired click rate, mouse button, and delay
3. Click "Start"
4. Keep your mouse stationary for the delay period
5. Autoclicking will begin and continue until you move the mouse or click "Stop"

## Development

### Prerequisites

- Rust 1.75+
- Windows development environment

### Building

```bash
cargo build
```

### Testing

```bash
cargo test
```

### CI

The project uses GitHub Actions for continuous integration and release builds.

## License

This project is licensed under the MIT License - see the [LICENSE](LICENSE) file for details.

## Contributing

Contributions are welcome! Please feel free to submit a Pull Request.