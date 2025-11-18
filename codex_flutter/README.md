# Codex Flutter App

A Flutter-based GUI for the Codex CLI tool, featuring a modern chat interface and Rust FFI integration.

## Features

- Modern dark-themed chat interface
- Real-time prompt execution
- Rust FFI bridge to codex-core
- Cross-platform support (Linux, macOS, Windows, Web)

## Prerequisites

- Flutter SDK 3.38.1 or later
- Rust toolchain (for FFI bridge)
- Linux: GTK 3.0 development libraries

### Linux Setup

```bash
sudo apt install libgtk-3-dev mesa-utils
```

## Getting Started

### 1. Install Dependencies

```bash
flutter pub get
```

### 2. Build Rust FFI Bridge (Optional for now)

```bash
cd rust
cargo build --release
cd ..
```

### 3. Run the App

```bash
flutter run
```

Or use the helper script:

```bash
./run.sh
```

## Available Platforms

- **Linux Desktop**: `flutter run -d linux`
- **Web**: `flutter run -d chrome` (requires Chrome)
- **Android**: `flutter run -d <device-id>` (requires Android SDK)

## Project Structure

```
codex_flutter/
├── lib/
│   └── main.dart          # Flutter UI (chat interface)
├── rust/
│   ├── src/
│   │   └── lib.rs        # Rust FFI bridge
│   └── Cargo.toml        # Rust dependencies
├── pubspec.yaml          # Flutter dependencies
└── README.md
```

## Development

### Hot Reload

While the app is running, press `r` to hot reload changes.

### Debug Mode

```bash
flutter run --debug
```

### Release Build

```bash
flutter build linux
# or
flutter build web
```

## Connecting to Codex Core

The Rust FFI bridge in `rust/src/lib.rs` provides these functions:

- `init_codex()` - Initialize Codex engine
- `get_version()` - Get version info
- `execute_prompt(prompt)` - Execute a prompt
- `is_configured()` - Check configuration
- `get_config_status()` - Get config details

To fully integrate with codex-core, uncomment and implement the FFI calls in `lib/main.dart`.

## Troubleshooting

### Flutter not found

Make sure Flutter is in your PATH:

```bash
export PATH="/tmp/flutter/bin:$PATH"
```

Or install Flutter globally:

```bash
# Follow instructions at https://docs.flutter.dev/get-started/install
```

### GTK libraries missing (Linux)

```bash
sudo apt install libgtk-3-dev
```

### Build errors

Clean and rebuild:

```bash
flutter clean
flutter pub get
flutter run
```

## License

Apache-2.0 (same as Codex CLI)
