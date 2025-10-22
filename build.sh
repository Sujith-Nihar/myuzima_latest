#!/bin/bash
# Build script for Mental Health Finder PoC

echo "🏗️  Building Mental Health Finder PoC..."

# Check if Rust is installed
if ! command -v cargo &> /dev/null; then
    echo "❌ Rust/Cargo not found. Please install Rust first:"
    echo "   curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh"
    exit 1
fi

# Build the project
echo "📦 Building Rust project..."
cargo build --release

if [ $? -eq 0 ]; then
    echo "✅ Build successful!"
    echo ""
    echo "🚀 To run the application:"
    echo "   cargo run"
    echo ""
    echo "🌐 Then visit:"
    echo "   http://localhost:3000"
    echo "   http://localhost:3000/directory"
    echo ""
else
    echo "❌ Build failed. Please check the errors above."
    exit 1
fi
