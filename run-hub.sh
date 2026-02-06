#!/bin/bash
# Run Camera Hub (Rust)

echo "Starting Camera Hub..."
echo "Admin panel: http://localhost:8080"
echo "Press Ctrl+C to stop"
echo ""

cd rust
sudo ./target/release/camera-hub
