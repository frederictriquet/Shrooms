#!/bin/bash
set -e

echo "Building for WebAssembly..."
source "$HOME/.cargo/env"
cargo build --target wasm32-unknown-unknown --release

echo "Copying WASM file..."
cp target/wasm32-unknown-unknown/release/shrooms.wasm .

echo "Starting web server on http://localhost:8000"
echo "Press Ctrl+C to stop the server"
python3 -m http.server 8000
