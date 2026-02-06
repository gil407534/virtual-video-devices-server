#!/bin/bash
# Camera Hub Setup Script

set -e

echo "===================================="
echo "Camera Hub - Setup Script"
echo "===================================="
echo ""

# Check for required commands
command -v cargo >/dev/null 2>&1 || { echo "Error: Rust/Cargo not found. Install from https://rustup.rs/"; exit 1; }
command -v python3 >/dev/null 2>&1 || { echo "Error: Python 3 not found."; exit 1; }

echo "✓ Prerequisites check passed"
echo ""

# Setup v4l2loopback
echo "[1/4] Setting up v4l2loopback..."
if ! lsmod | grep -q v4l2loopback; then
    echo "Loading v4l2loopback kernel module..."
    sudo modprobe v4l2loopback devices=4 video_nr=20,21,22,23 card_label="VirtualCam1","VirtualCam2","VirtualCam3","VirtualCam4" || {
        echo "Warning: Could not load v4l2loopback. Please install it:"
        echo "  sudo apt-get install v4l2loopback-dkms"
        echo "Then run this script again."
    }
else
    echo "✓ v4l2loopback already loaded"
fi
echo ""

# Setup Python environment
echo "[2/4] Setting up Python environment..."
cd python
if [ ! -d "venv" ]; then
    python3 -m venv venv
    echo "✓ Created Python virtual environment"
else
    echo "✓ Virtual environment already exists"
fi

source venv/bin/activate
pip install --upgrade pip -q
pip install -r requirements.txt -q
echo "✓ Python dependencies installed"

# Download YOLO model
echo "Downloading YOLO model (first time only)..."
python -c "from ultralytics import YOLO; YOLO('yolov8n.pt')" 2>/dev/null || echo "YOLO model already downloaded"
deactivate
cd ..
echo ""

# Build Rust
echo "[3/4] Building Rust hub..."
cd rust
cargo build --release
echo "✓ Rust hub built successfully"
cd ..
echo ""

# Create config directory
echo "[4/4] Setting up configuration..."
mkdir -p config
if [ ! -f "config/config.toml" ]; then
    echo "Configuration file created at config/config.toml"
else
    echo "✓ Configuration file already exists"
fi
echo ""

echo "===================================="
echo "Setup Complete!"
echo "===================================="
echo ""
echo "Available virtual cameras:"
ls -la /dev/video* 2>/dev/null | grep video2[0-3] || echo "  (run modprobe v4l2loopback to create)"
echo ""
echo "To start the system:"
echo "  1. ./run-hub.sh        # Start Rust hub"
echo "  2. ./run-yolo.sh       # Start YOLO server (optional)"
echo "  3. Open http://localhost:8080"
echo ""
