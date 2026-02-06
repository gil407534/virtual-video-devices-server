# Camera Hub - Production-Ready Video Routing System

A high-performance video routing system that connects USB cameras, Python processing nodes (YOLO, etc.), and virtual cameras with a web-based administration interface.

## Features

- **USB Camera Support**: Direct capture from v4l2 devices
- **ZeroMQ Integration**: Bidirectional streaming with Python processing nodes
- **Virtual Camera Management**: Create and manage v4l2loopback devices
- **Flexible Routing**: Route any input to multiple outputs
- **Web Admin Panel**: Real-time monitoring and configuration
- **YOLO Integration**: Built-in object detection server
- **WebSocket Updates**: Live stats and status updates

## Architecture

```
USB Cameras ──┐
              ├─→ Rust Hub ──→ Virtual Cameras ──→ Applications
YOLO/Python ──┘      ↕              (OBS, Zoom, etc.)
                 Web Admin
```

## Prerequisites

### System Requirements

```bash
# Ubuntu/Debian
sudo apt-get update
sudo apt-get install -y \
    v4l2loopback-dkms \
    v4l-utils \
    build-essential \
    pkg-config \
    libv4l-dev

# Load v4l2loopback kernel module
sudo modprobe v4l2loopback devices=4 video_nr=20,21,22,23 card_label="VirtualCam1","VirtualCam2","VirtualCam3","VirtualCam4"

# Make it persistent on boot
echo "v4l2loopback" | sudo tee /etc/modules-load.d/v4l2loopback.conf
echo "options v4l2loopback devices=4 video_nr=20,21,22,23" | sudo tee /etc/modprobe.d/v4l2loopback.conf
```

### Rust Installation

```bash
# Install Rust
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source $HOME/.cargo/env
```

### Python Installation

```bash
# Python 3.8+ required
python3 --version

# Install virtualenv
pip3 install virtualenv
```

## Installation

### 1. Clone/Setup Project

```bash
cd camera-hub
```

### 2. Setup Python Environment

```bash
cd python
python3 -m venv venv
source venv/bin/activate
pip install -r requirements.txt

# Download YOLO model (first time only)
python -c "from ultralytics import YOLO; YOLO('yolov8n.pt')"

cd ..
```

### 3. Build Rust Hub

```bash
cd rust
cargo build --release
cd ..
```

## Configuration

Edit `config/config.toml`:

```toml
[server]
http_port = 8080  # Web admin interface port
ws_port = 8081    # WebSocket port (not currently used separately)

# USB Cameras
[[inputs.usb_cameras]]
device = "/dev/video0"
id = "usb_0"
resolution = [1280, 720]
fps = 30

# ZeroMQ subscribers (from Python)
[[inputs.zeromq]]
endpoint = "tcp://*:5555"
id = "zmq_yolo"
protocol = "metadata"

# Virtual cameras
[[outputs.virtual_cameras]]
device = "/dev/video20"
id = "virtual_20"

# Routes (input -> output mappings)
[[routes]]
input = "usb_0"
outputs = ["virtual_20"]
transform = "none"

# Publishing (Rust publishes to Python)
[[publishing]]
source = "usb_0"
endpoint = "tcp://*:5557"
format = "raw_rgb"
```

## Usage

### Option 1: Direct USB Passthrough (No Python)

1. **Start Rust Hub**:
```bash
cd rust
sudo ./target/release/camera-hub
```

2. **Access Admin Panel**: Open http://localhost:8080

3. **Your USB camera is now available as virtual camera(s)** at `/dev/video20`, `/dev/video21`, etc.

### Option 2: With YOLO Processing

1. **Start Rust Hub**:
```bash
cd rust
sudo ./target/release/camera-hub
```

2. **Start YOLO Server** (in a new terminal):
```bash
cd python
source venv/bin/activate
python yolo_server.py --mode streaming --input rust_hub --sub-endpoint tcp://localhost:5557 --pub-endpoint tcp://*:5555
```

3. **Access Admin Panel**: http://localhost:8080

Now you have:
- `/dev/video20`: Direct passthrough from USB camera
- `/dev/video21`: YOLO-annotated stream

### Option 3: Standalone YOLO (Camera → Python → Virtual)

```bash
cd python
source venv/bin/activate
python yolo_server.py --mode streaming --input camera --camera 0 --pub-endpoint tcp://*:5555
```

The Rust hub will subscribe to YOLO's output and route to virtual cameras.

## Python YOLO Server Options

```bash
python yolo_server.py --help

Options:
  --model PATH              YOLO model path (default: yolov8n.pt)
  --mode MODE               streaming | request_response
  --input SOURCE            rust_hub | camera | file
  --camera ID               Camera device ID (default: 0)
  --pub-endpoint URL        Publisher endpoint (default: tcp://*:5555)
  --sub-endpoint URL        Subscriber endpoint (default: tcp://localhost:5557)
  --hub-api URL             Hub API URL (default: http://localhost:8080/api)
  --node-id ID              Node identifier (default: yolo_node_1)
  --confidence FLOAT        Detection threshold (default: 0.25)
  --iou FLOAT               IOU threshold (default: 0.45)
  --no-annotate             Disable bounding boxes on frames
```

## Web Admin Panel

### Features

- **Dashboard**: System stats, uptime, frame counts
- **Input Sources**: View all USB cameras and ZeroMQ subscribers
- **Virtual Cameras**: Manage virtual devices, see connected apps
- **Processing Nodes**: Monitor Python/external processes
- **Routing**: Create/delete input→output routes
- **Real-time Updates**: WebSocket-powered live stats

### Screenshots

Access at http://localhost:8080

## API Reference

### REST Endpoints

```
GET  /api/sources           - List input sources
GET  /api/cameras           - List virtual cameras
POST /api/cameras/create    - Create virtual camera
DELETE /api/cameras/{id}    - Delete virtual camera
GET  /api/routes            - List routes
POST /api/routes            - Create route
DELETE /api/routes/{id}     - Delete route
GET  /api/stats             - System statistics
POST /api/nodes/register    - Register processing node
GET  /api/health            - Health check
```

### WebSocket

```
WS /ws - Real-time stats updates
```

Example stats update:
```json
{
  "type": "stats_update",
  "timestamp": 1234567890,
  "data": {
    "sources": [...],
    "cameras": [...],
    "routes": [...],
    "nodes": [...]
  }
}
```

## Troubleshooting

### No virtual cameras available

```bash
# Check if v4l2loopback is loaded
lsmod | grep v4l2loopback

# Load it manually
sudo modprobe v4l2loopback devices=4 video_nr=20,21,22,23

# Verify devices
ls -la /dev/video*
```

### Permission denied opening /dev/video*

```bash
# Add user to video group
sudo usermod -a -G video $USER

# Or run with sudo (not recommended for production)
sudo ./target/release/camera-hub
```

### YOLO server not connecting

1. Check if Rust hub is publishing:
```bash
# In config.toml, ensure publishing is configured
[[publishing]]
source = "usb_0"
endpoint = "tcp://*:5557"
```

2. Check firewall:
```bash
sudo ufw allow 5555/tcp
sudo ufw allow 5557/tcp
```

### Camera not detected

```bash
# List available cameras
v4l2-ctl --list-devices

# Test camera
ffplay /dev/video0
```

## Performance Tuning

### For Low Latency

1. Reduce frame buffering in config
2. Use IPC instead of TCP for same-machine communication
3. Lower camera resolution/FPS

### For High Throughput

1. Increase buffer sizes
2. Use faster pixel formats (YUYV vs RGB)
3. Optimize YOLO model (YOLOv8n vs YOLOv8s)

## Development

### Building Rust (Debug)

```bash
cd rust
cargo build
cargo run
```

### Running Tests

```bash
cargo test
```

### Python Development

```bash
cd python
source venv/bin/activate
pip install -e .  # Editable install
```

## Production Deployment

### Systemd Service (Rust Hub)

Create `/etc/systemd/system/camera-hub.service`:

```ini
[Unit]
Description=Camera Hub
After=network.target

[Service]
Type=simple
User=root
WorkingDirectory=/opt/camera-hub/rust
ExecStart=/opt/camera-hub/rust/target/release/camera-hub
Restart=always

[Install]
WantedBy=multi-user.target
```

```bash
sudo systemctl enable camera-hub
sudo systemctl start camera-hub
```

### Systemd Service (YOLO)

Create `/etc/systemd/system/yolo-server.service`:

```ini
[Unit]
Description=YOLO Detection Server
After=network.target camera-hub.service

[Service]
Type=simple
User=youruser
WorkingDirectory=/opt/camera-hub/python
ExecStart=/opt/camera-hub/python/venv/bin/python yolo_server.py --mode streaming --input rust_hub
Restart=always

[Install]
WantedBy=multi-user.target
```

## Docker Support (Future)

```bash
docker-compose up -d
```

## License

MIT License - See LICENSE file

## Contributing

1. Fork the repository
2. Create feature branch
3. Commit changes
4. Push to branch
5. Create Pull Request

## Support

For issues and questions:
- GitHub Issues: [your-repo/issues]
- Documentation: [your-docs-url]
