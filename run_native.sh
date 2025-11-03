#!/bin/bash
set -e

echo "Building and running native version..."
cargo run --release
