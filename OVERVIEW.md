# Camera Hub - Project Overview

## What Is This?

Camera Hub is a professional video routing system that bridges USB cameras, AI processing (YOLO object detection), and virtual cameras. It's designed for use cases like:

- Stream processing for video calls (OBS, Zoom, Teams)
- AI-enhanced camera feeds
- Multi-application camera sharing
- Real-time object detection overlays

## System Components

### 1. Rust Hub (Core Router)
**File**: `rust/src/main.rs`

The central nervous system that:
- Captures from USB cameras via v4l2
- Receives processed frames from Python via ZeroMQ
- Writes to virtual cameras (v4l2loopback)
- Routes frames based on configuration
- Serves the web admin panel
- Provides REST API and WebSocket updates

**Key Modules**:
- `input_manager.rs` - Handles USB cameras and ZeroMQ subscribers
- `virtual_camera.rs` - Manages v4l2loopback devices
- `frame_router.rs` - Routes frames from inputs to outputs
- `api.rs` - HTTP/WebSocket API endpoints
- `config.rs` - Configuration management

### 2. Python YOLO Server (AI Processing)
**File**: `python/yolo_server.py`

Runs object detection with two modes:

**Streaming Mode** (default):
- Subscribes to raw frames from Rust hub
- Runs YOLO detection
- Annotates frames with bounding boxes
- Publishes back to Rust hub

**Request/Response Mode**:
- Waits for detection requests
- Processes on-demand
- Returns results

### 3. Web Admin Panel
**Files**: `static/index.html`, `static/js/*.js`, `static/css/style.css`

Beautiful, responsive admin interface showing:
- System statistics (uptime, FPS, frame counts)
- Input sources (USB cameras, ZeroMQ nodes)
- Virtual cameras (with connected apps)
- Processing nodes (Python servers)
- Routing configuration
- Real-time updates via WebSocket

## Data Flow Examples

### Simple Passthrough
```
USB Camera (/dev/video0)
    ↓
Rust Hub (capture)
    ↓
Virtual Camera (/dev/video20)
    ↓
Application (OBS, Zoom, etc.)
```

### With YOLO Processing
```
USB Camera (/dev/video0)
    ↓
Rust Hub (capture + publish to Python)
    ↓ ZeroMQ tcp://localhost:5557
Python YOLO Server (detect + annotate)
    ↓ ZeroMQ tcp://localhost:5555
Rust Hub (receive + route)
    ↓
Virtual Camera (/dev/video21)
    ↓
Application
```

### Multi-Output
```
USB Camera (/dev/video0)
    ├──→ Virtual Camera 20 (clean feed)
    │
    ├──→ Python YOLO
    │       ↓
    │   Virtual Camera 21 (annotated)
    │
    └──→ Python Face Blur
            ↓
        Virtual Camera 22 (blurred)
```

## Configuration

### Rust Hub Config (`config/config.toml`)

```toml
[server]
http_port = 8080

# Define input sources
[[inputs.usb_cameras]]
device = "/dev/video0"
id = "usb_0"
resolution = [1280, 720]
fps = 30

[[inputs.zeromq]]
endpoint = "tcp://*:5555"
id = "zmq_yolo"
protocol = "metadata"

# Define virtual camera outputs
[[outputs.virtual_cameras]]
device = "/dev/video20"
id = "virtual_20"

# Define routing rules
[[routes]]
input = "usb_0"
outputs = ["virtual_20"]

# Publish raw frames to Python
[[publishing]]
source = "usb_0"
endpoint = "tcp://*:5557"
format = "raw_rgb"
```

### Python YOLO Config (CLI args)

```bash
python yolo_server.py \
    --mode streaming \           # or request_response
    --input rust_hub \           # or camera, file
    --sub-endpoint tcp://localhost:5557 \
    --pub-endpoint tcp://*:5555 \
    --model yolov8n.pt \
    --confidence 0.25 \
    --hub-api http://localhost:8080/api
```

## Communication Protocol

### ZeroMQ Message Format (Python → Rust)

**Pickle-serialized**:
```python
{
    'frame': bytes,          # RGB image data
    'width': int,
    'height': int,
    'detections': [          # Optional
        {
            'bbox': [x1, y1, x2, y2],
            'confidence': float,
            'class_id': int,
            'class_name': str
        }
    ],
    'metadata': {},          # Optional
    'timestamp': float,
    'node_id': str
}
```

### REST API

**GET /api/sources**
```json
{
  "success": true,
  "data": {
    "sources": [
      {
        "id": "usb_0",
        "source_type": "usb_camera",
        "device": "/dev/video0",
        "status": "active"
      }
    ]
  }
}
```

**POST /api/cameras/create**
```json
{
  "id": "virtual_23",
  "device": "/dev/video23"
}
```

**POST /api/routes**
```json
{
  "input": "usb_0",
  "outputs": ["virtual_20", "virtual_21"]
}
```

**POST /api/nodes/register** (Python auto-registers)
```json
{
  "node_id": "yolo_node_1",
  "node_type": "yolo_detector",
  "pid": 12345,
  "mode": "streaming",
  "input_from": "tcp://localhost:5557",
  "output_to": "tcp://*:5555",
  "capabilities": ["object_detection"],
  "status": "active"
}
```

### WebSocket (Real-time Updates)

**WS /ws**

Server pushes updates every second:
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

## File Structure

```
camera-hub/
├── rust/                   # Rust hub (core router)
│   ├── src/
│   │   ├── main.rs        # Entry point
│   │   ├── api.rs         # HTTP/WebSocket API
│   │   ├── camera.rs      # USB camera handling
│   │   ├── config.rs      # Configuration
│   │   ├── frame_router.rs # Routing logic
│   │   ├── input_manager.rs # Input sources
│   │   ├── virtual_camera.rs # Virtual cameras
│   │   ├── zmq_handler.rs # ZeroMQ communication
│   │   └── stats.rs       # Statistics
│   └── Cargo.toml
│
├── python/                # Python processing nodes
│   ├── yolo_server.py    # YOLO detection server
│   └── requirements.txt
│
├── static/                # Web admin panel
│   ├── index.html
│   ├── css/
│   │   └── style.css
│   └── js/
│       ├── api.js        # API client
│       ├── app.js        # Main app logic
│       ├── components.js # UI components
│       └── websocket.js  # WebSocket handler
│
├── config/
│   └── config.toml       # System configuration
│
├── setup.sh              # Setup script
├── run-hub.sh            # Run Rust hub
├── run-yolo.sh           # Run YOLO server
└── README.md             # Documentation
```

## Quick Start

1. **Setup (one time)**:
```bash
./setup.sh
```

2. **Start Rust Hub**:
```bash
./run-hub.sh
```

3. **Start YOLO (optional)**:
```bash
# In another terminal
./run-yolo.sh
```

4. **Open Admin Panel**:
```
http://localhost:8080
```

## Use Cases

### 1. Enhanced Video Calls
- USB camera → YOLO → Virtual camera → Zoom
- Shows object detection overlays during calls

### 2. Multi-App Streaming
- One USB camera feeds multiple applications
- Each application gets its own virtual camera
- Some with processing, some without

### 3. Recording Studio
- Camera → Virtual camera 1 (OBS - recording)
- Camera → YOLO → Virtual camera 2 (YouTube - live with effects)
- Camera → Virtual camera 3 (Backup recording)

### 4. Security/Monitoring
- Multiple cameras → Object detection → Alerts
- Virtual cameras for different monitoring applications

## Performance

### Latency
- USB capture: ~10ms
- YOLO inference (GPU): ~20-50ms
- Total glass-to-glass: ~50-100ms

### Throughput
- Single 1280×720@30fps camera: ~83 MB/s
- With 4 virtual outputs: ~330 MB/s write bandwidth
- YOLO processing: 25-30 FPS on modern GPU

## Extension Points

### Add New Processing Nodes

1. Create Python script
2. Subscribe to Rust hub's raw feed
3. Process frames
4. Publish results back
5. Register with hub API

Example: Face blur, OCR, background removal, filters, etc.

### Add New Input Sources

Modify Rust `input_manager.rs`:
- RTSP streams
- Video files
- Screen capture
- Network cameras

### Add New Transformations

Modify Rust `frame_router.rs`:
- Rotation
- Cropping
- Scaling
- Color adjustments

## Debugging

### Check Virtual Cameras
```bash
ls -la /dev/video*
v4l2-ctl --list-devices
```

### Monitor YOLO Performance
```bash
# YOLO logs show FPS, inference time, detection counts
python yolo_server.py --mode streaming ...
```

### Test Camera
```bash
ffplay /dev/video0      # USB camera
ffplay /dev/video20     # Virtual camera
```

### API Testing
```bash
curl http://localhost:8080/api/sources
curl http://localhost:8080/api/cameras
curl http://localhost:8080/api/stats
```

## Production Deployment

### Systemd Services
See `README.md` for systemd service files

### Docker
```bash
# Future: docker-compose up
```

### Monitoring
- Prometheus metrics (future)
- Grafana dashboards (future)
- Health checks: `GET /api/health`

## Security Considerations

- Run Rust hub with minimal privileges
- Use firewall rules for ZeroMQ ports
- Secure admin panel with authentication (future)
- Validate all user inputs

## Contributing

This is a production-ready foundation. Extend as needed:
- Additional AI models (face recognition, etc.)
- More input/output formats
- Cloud streaming
- Recording capabilities
- Advanced routing logic

## License

MIT License - Free to use and modify
