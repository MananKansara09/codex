#!/bin/bash

# Codex Flutter App Runner Script

set -e

# Add Flutter to PATH if it's in /tmp/flutter
if [ -d "/tmp/flutter/bin" ]; then
    export PATH="/tmp/flutter/bin:$PATH"
fi

# Check if Flutter is available
if ! command -v flutter &> /dev/null; then
    echo "Error: Flutter is not installed or not in PATH"
    echo "Please install Flutter from https://docs.flutter.dev/get-started/install"
    exit 1
fi

echo "✓ Flutter found: $(flutter --version | head -n 1)"

# Get dependencies if not already installed
if [ ! -d ".dart_tool" ]; then
    echo "Installing Flutter dependencies..."
    flutter pub get
fi

# Check platform and run
echo ""
echo "Running Codex Flutter App..."
echo "Target: Linux Desktop"
echo ""

flutter run -d linux

