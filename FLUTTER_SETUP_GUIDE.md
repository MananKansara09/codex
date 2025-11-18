# Codex CLI - Flutter Integration Setup Guide

This guide explains how to run the Codex CLI project with Flutter using `flutter run`.

## Overview

The project now includes a Flutter-based GUI application that provides a modern chat interface for the Codex CLI. The Flutter app communicates with the Rust backend through FFI (Foreign Function Interface).

## Project Structure

```
codex/
├── codex-rs/              # Original Rust CLI implementation
├── codex-cli/             # Legacy TypeScript wrapper
├── codex_flutter/         # NEW: Flutter GUI application
│   ├── lib/               # Flutter UI code
│   ├── rust/              # Rust FFI bridge
│   ├── pubspec.yaml       # Flutter dependencies
│   ├── run.sh             # Helper script to run the app
│   └── README.md          # Flutter-specific documentation
└── FLUTTER_SETUP_GUIDE.md # This file
```

## Quick Start

### 1. Prerequisites

Ensure Flutter is installed and in your PATH:

```bash
export PATH="/tmp/flutter/bin:$PATH"
flutter doctor
```

For Linux, install GTK development libraries:

```bash
sudo apt install libgtk-3-dev mesa-utils
```

### 2. Navigate to Flutter App

```bash
cd codex_flutter
```

### 3. Install Dependencies

```bash
flutter pub get
```

### 4. Run the App

```bash
flutter run
```

Or use the helper script:

```bash
./run.sh
```

## Running on Different Platforms

### Linux Desktop (Recommended)

```bash
flutter run -d linux
```

### Web (Chrome)

```bash
flutter run -d chrome
```

### Check Available Devices

```bash
flutter devices
```

## Features

The Flutter app provides:

- **Modern Chat Interface**: Dark-themed UI similar to ChatGPT
- **Real-time Prompt Execution**: Send prompts and see responses
- **Status Indicators**: Connection status and model information
- **Rust FFI Integration**: Direct communication with codex-core
- **Cross-Platform**: Run on Linux, macOS, Windows, or Web

## Architecture

### Flutter UI (`codex_flutter/lib/main.dart`)
- Handles user interface and user interactions
- Displays chat messages and prompts
- Manages application state

### Rust FFI Bridge (`codex_flutter/rust/`)
- Exposes Codex functionality to Flutter
- Links to the existing `codex-core` library
- Provides C-compatible interface for FFI

### Integration Flow

```
Flutter App (Dart)
       ↓
Flutter Rust Bridge (FFI)
       ↓
Rust FFI Layer (codex_flutter_ffi)
       ↓
Codex Core (codex-rs/core)
       ↓
OpenAI API / Model Providers
```

## Development Workflow

### Making Changes

1. Edit Flutter code in `codex_flutter/lib/`
2. While running, press `r` for hot reload
3. For Rust FFI changes, rebuild with `cargo build`

### Building for Production

```bash
# Linux
flutter build linux

# Web
flutter build web

# The output will be in:
# - build/linux/x64/release/
# - build/web/
```

## Extending the Integration

### Adding New FFI Functions

1. Define functions in `codex_flutter/rust/src/lib.rs`:
   ```rust
   #[frb(sync)]
   pub fn my_new_function(param: String) -> String {
       // Implementation
   }
   ```

2. Rebuild the Rust library:
   ```bash
   cd codex_flutter/rust
   cargo build --release
   ```

3. Call from Flutter in `lib/main.dart`:
   ```dart
   final result = myNewFunction("parameter");
   ```

### Connecting to Codex Core

The FFI bridge is configured to link to `codex-rs/core`. To fully integrate:

1. Import codex-core modules in `rust/src/lib.rs`
2. Wrap core functionality in FFI-safe functions
3. Handle async operations with Tokio runtime
4. Return results to Flutter via the bridge

## Troubleshooting

### Flutter Not Found

```bash
# Add to your PATH
export PATH="/tmp/flutter/bin:$PATH"

# Or install Flutter globally
# See: https://docs.flutter.dev/get-started/install
```

### GTK Libraries Missing (Linux)

```bash
sudo apt install libgtk-3-dev libblkid-dev liblzma-dev
```

### Build Errors

```bash
cd codex_flutter
flutter clean
flutter pub get
flutter run
```

### Rust FFI Build Errors

```bash
cd codex_flutter/rust
cargo clean
cargo build --release
```

## Comparison: CLI vs Flutter

| Feature | Rust CLI (`codex-rs`) | Flutter App (`codex_flutter`) |
|---------|----------------------|-------------------------------|
| Interface | Terminal TUI | GUI Chat Interface |
| Platform | Terminal-based | Desktop/Mobile/Web |
| Execution | `cargo run --bin codex` | `flutter run` |
| Use Case | Developer workflows | User-friendly GUI |
| Integration | Direct | Via FFI Bridge |

## Next Steps

1. **Test the App**: Run `cd codex_flutter && flutter run`
2. **Explore the Code**: Check `lib/main.dart` for the UI
3. **Customize**: Modify the chat interface or add features
4. **Deploy**: Build release versions for your platform

## Documentation

- Flutter App: `codex_flutter/README.md`
- Codex Core: `docs/` directory
- Contributing: `docs/contributing.md`

## License

Apache-2.0 (same as Codex CLI)
