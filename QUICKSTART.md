# Camera Hub - Quick Start Guide

## 5-Minute Setup

### Prerequisites Check

```bash
# Check you have a USB camera
ls /dev/video*
# Should show /dev/video0 (or similar)

# Check Rust is installed
cargo --version
# If not: curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# Check Python 3
python3 --version
# Should be 3.8+
```

### Install

```bash
cd camera-hub
./setup.sh
```

This will:
- ✓ Load v4l2loopback kernel module
- ✓ Create Python virtual environment
- ✓ Install dependencies
- ✓ Download YOLO model
- ✓ Build Rust hub

### Run

**Terminal 1** - Start Rust Hub:
```bash
./run-hub.sh
```

You should see:
```
Camera Hub starting...
Configuration loaded
Starting USB camera: usb_0
Opening USB camera usb_0 at /dev/video0
Starting HTTP server on port 8080
```

**Terminal 2** (Optional) - Start YOLO:
```bash
./run-yolo.sh
```

You should see:
```
Loading YOLO model: yolov8n.pt
Model loaded successfully
Server listening on: tcp://*:5555
FPS: 28.3 | Frames: 142 | Avg inference: 32.1ms
```

**Browser** - Open Admin Panel:
```
http://localhost:8080
```

## What You Get

After setup, you have:

- **Input**: USB camera at `/dev/video0`
- **Output**: Virtual cameras at `/dev/video20`, `/dev/video21`
- **Admin**: Web interface at `http://localhost:8080`
- **Processing**: YOLO object detection (optional)

## Using Virtual Cameras

### In OBS Studio
1. Add Video Capture Device
2. Select `/dev/video20` (clean feed) or `/dev/video21` (YOLO annotated)
3. Done!

### In Zoom
1. Settings → Video
2. Camera: Select "VirtualCam1" or "VirtualCam2"
3. You're live!

### In Browser (Chrome/Firefox)
1. Go to any video chat site
2. Select camera: "VirtualCam1" or "VirtualCam2"
3. Works automatically!

## Testing

### Test 1: Direct Passthrough (No Python)
1. Start only `./run-hub.sh`
2. Open any app (OBS, Zoom, etc.)
3. Select `/dev/video20`
4. Should see your USB camera feed

### Test 2: With YOLO
1. Start `./run-hub.sh`
2. Start `./run-yolo.sh`
3. Open app and select `/dev/video21`
4. Should see bounding boxes around detected objects

### Test 3: Admin Panel
1. Open `http://localhost:8080`
2. Check "Input Sources" shows `usb_0`
3. Check "Virtual Cameras" shows `virtual_20` and `virtual_21`
4. Check "Processing Nodes" shows `yolo_node_1` (if YOLO running)
5. Watch stats update in real-time

## Troubleshooting

### "Permission denied" on /dev/video0
```bash
sudo usermod -a -G video $USER
# Then logout and login again
```

### No virtual cameras (/dev/video20 missing)
```bash
sudo modprobe v4l2loopback devices=4 video_nr=20,21,22,23
```

### YOLO "No module named ultralytics"
```bash
cd python
source venv/bin/activate
pip install -r requirements.txt
```

### Admin panel won't load
```bash
# Check Rust hub is running
curl http://localhost:8080/api/health
# Should return: {"status":"healthy",...}
```

### No frames showing in virtual camera
```bash
# Test if hub is writing frames
ffplay /dev/video20
# If works: issue is with the app
# If doesn't work: check hub logs for errors
```

## Common Scenarios

### Scenario 1: Just Want Virtual Cameras
```bash
# Only need Rust hub
./run-hub.sh
# Use /dev/video20 for passthrough
```

### Scenario 2: Want Object Detection
```bash
# Terminal 1
./run-hub.sh

# Terminal 2
./run-yolo.sh

# Use /dev/video21 for annotated feed
```

### Scenario 3: Custom Configuration
1. Edit `config/config.toml`
2. Change resolutions, FPS, routes
3. Restart `./run-hub.sh`

### Scenario 4: Multiple Outputs
Create routes in admin panel:
1. Go to http://localhost:8080
2. Click "+ Add Route"
3. Select input: `usb_0`
4. Select outputs: multiple cameras
5. Save

## Next Steps

### Customize YOLO
```bash
# Use different model (faster/slower)
python yolo_server.py --model yolov8s.pt

# Adjust confidence threshold
python yolo_server.py --confidence 0.5

# Disable annotations (just detect, don't draw)
python yolo_server.py --no-annotate
```

### Add More Virtual Cameras
1. Create device: `sudo modprobe v4l2loopback devices=6 video_nr=20,21,22,23,24,25`
2. In admin panel: click "+ Create Camera"
3. Enter ID and device path
4. Create route to it

### Monitor Performance
- Admin panel shows real-time FPS
- YOLO terminal shows inference time
- Check CPU/GPU usage: `htop` or `nvidia-smi`

## Help

- **Logs**: Check terminal output for errors
- **API**: `curl http://localhost:8080/api/stats` for diagnostics
- **Docs**: See `README.md` for full documentation
- **Reset**: Stop services, `./setup.sh` again

## Stopping

```bash
# In each terminal:
Ctrl+C

# Or if running in background:
killall camera-hub
pkill -f yolo_server
```

## Enjoy!

You now have a production-ready camera routing system with AI processing capabilities. Extend it, customize it, build on it!
