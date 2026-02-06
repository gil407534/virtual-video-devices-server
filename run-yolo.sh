#!/bin/bash
# Run YOLO Detection Server

echo "Starting YOLO Detection Server..."
echo "Connecting to Rust hub at tcp://localhost:5557"
echo "Publishing to tcp://*:5555"
echo "Press Ctrl+C to stop"
echo ""

cd python
source venv/bin/activate

python yolo_server.py \
    --mode streaming \
    --input rust_hub \
    --sub-endpoint tcp://localhost:5557 \
    --pub-endpoint tcp://*:5555 \
    --model yolov8n.pt \
    --confidence 0.25 \
    --hub-api http://localhost:8080/api
