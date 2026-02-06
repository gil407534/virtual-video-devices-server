#!/usr/bin/env python3
"""
YOLO Detection Server - Enhanced with frame streaming
Supports both request/response mode and streaming mode
"""
import zmq
import pickle
import numpy as np
import cv2
import time
import requests
import json
import argparse
import signal
import sys
import os
from ultralytics import YOLO
from threading import Thread, Event
from dataclasses import dataclass, asdict
from typing import Optional, Dict, Any
import logging

logging.basicConfig(
    level=logging.INFO,
    format='%(asctime)s - %(name)s - %(levelname)s - %(message)s'
)
logger = logging.getLogger(__name__)


@dataclass
class ServerConfig:
    """Configuration for YOLO server"""
    model_path: str = 'yolov8n.pt'
    req_endpoint: str = 'ipc:///tmp/yolo_req'
    pub_endpoint: str = 'tcp://*:5555'
    sub_endpoint: str = 'tcp://localhost:5557'
    hub_api: str = 'http://localhost:8080/api'
    node_id: str = 'yolo_node_1'
    confidence: float = 0.25
    iou: float = 0.45
    mode: str = 'streaming'  # 'streaming' or 'request_response'
    input_source: str = 'rust_hub'  # 'rust_hub', 'camera', 'file'
    camera_id: int = 0
    annotate: bool = True


class YOLOServer:
    def __init__(self, config: ServerConfig):
        self.config = config
        self.running = Event()
        self.model = None
        
        # ZeroMQ context
        self.context = zmq.Context()
        
        # Sockets
        self.req_socket = None
        self.pub_socket = None
        self.sub_socket = None
        
        # Statistics
        self.stats = {
            'frames_processed': 0,
            'detections_total': 0,
            'avg_inference_time': 0.0,
            'fps': 0.0,
            'last_update': time.time()
        }
        
        logger.info(f"Initializing YOLO server: {config.node_id}")
        
    def load_model(self):
        """Load YOLO model"""
        logger.info(f"Loading YOLO model: {self.config.model_path}")
        self.model = YOLO(self.config.model_path)
        logger.info("Model loaded successfully")
        
    def setup_sockets(self):
        """Setup ZeroMQ sockets based on mode"""
        if self.config.mode == 'request_response':
            # REQ/REP for on-demand detection
            self.req_socket = self.context.socket(zmq.REP)
            self.req_socket.bind(self.config.req_endpoint)
            logger.info(f"Request/Response socket bound to: {self.config.req_endpoint}")
            
        elif self.config.mode == 'streaming':
            # PUB for streaming processed frames
            self.pub_socket = self.context.socket(zmq.PUB)
            self.pub_socket.bind(self.config.pub_endpoint)
            logger.info(f"Publisher socket bound to: {self.config.pub_endpoint}")
            
            # SUB for receiving frames from Rust hub
            if self.config.input_source == 'rust_hub':
                self.sub_socket = self.context.socket(zmq.SUB)
                self.sub_socket.connect(self.config.sub_endpoint)
                self.sub_socket.setsockopt_string(zmq.SUBSCRIBE, '')
                logger.info(f"Subscriber socket connected to: {self.config.sub_endpoint}")
    
    def register_with_hub(self):
        """Register this node with the Rust hub"""
        registration = {
            'node_id': self.config.node_id,
            'node_type': 'yolo_detector',
            'pid': os.getpid(),
            'mode': self.config.mode,
            'input_from': self.config.sub_endpoint if self.config.input_source == 'rust_hub' else None,
            'output_to': self.config.pub_endpoint,
            'capabilities': ['object_detection', 'annotation'],
            'status': 'active'
        }
        
        try:
            response = requests.post(
                f"{self.config.hub_api}/nodes/register",
                json=registration,
                timeout=5
            )
            if response.status_code == 200:
                logger.info("Successfully registered with hub")
            else:
                logger.warning(f"Registration failed: {response.status_code}")
        except Exception as e:
            logger.warning(f"Could not register with hub: {e}")
    
    def process_frame(self, frame: np.ndarray) -> tuple[np.ndarray, list]:
        """Process a single frame with YOLO"""
        start_time = time.time()
        
        # Run inference
        results = self.model(
            frame,
            conf=self.config.confidence,
            iou=self.config.iou,
            verbose=False
        )
        
        # Extract detections
        detections = []
        annotated_frame = frame.copy() if self.config.annotate else frame
        
        for result in results:
            boxes = result.boxes
            for i in range(len(boxes)):
                x1, y1, x2, y2 = boxes.xyxy[i].cpu().numpy()
                conf = float(boxes.conf[i].cpu().numpy())
                class_id = int(boxes.cls[i].cpu().numpy())
                class_name = result.names[class_id]
                
                detection = {
                    'bbox': [float(x1), float(y1), float(x2), float(y2)],
                    'confidence': conf,
                    'class_id': class_id,
                    'class_name': class_name
                }
                detections.append(detection)
                
                # Annotate frame if enabled
                if self.config.annotate:
                    color = (0, 255, 0)
                    cv2.rectangle(annotated_frame, (int(x1), int(y1)), (int(x2), int(y2)), color, 2)
                    label = f"{class_name} {conf:.2f}"
                    cv2.putText(annotated_frame, label, (int(x1), int(y1) - 10),
                              cv2.FONT_HERSHEY_SIMPLEX, 0.5, color, 2)
        
        # Update statistics
        inference_time = time.time() - start_time
        self.stats['frames_processed'] += 1
        self.stats['detections_total'] += len(detections)
        self.stats['avg_inference_time'] = (
            self.stats['avg_inference_time'] * 0.9 + inference_time * 0.1
        )
        
        return annotated_frame, detections
    
    def serve_request_response(self):
        """Request/Response mode - process on demand"""
        logger.info("Starting request/response mode")
        
        while self.running.is_set():
            try:
                # Wait for request with timeout
                if self.req_socket.poll(1000):
                    message = self.req_socket.recv()
                    request = pickle.loads(message)
                    
                    # Process
                    frame = request['image']
                    annotated_frame, detections = self.process_frame(frame)
                    
                    # Send response
                    response = {
                        'success': True,
                        'detections': detections,
                        'frame': annotated_frame if self.config.annotate else None
                    }
                    self.req_socket.send(pickle.dumps(response))
                    
            except Exception as e:
                logger.error(f"Error in request/response mode: {e}")
                if self.req_socket:
                    error_response = {'success': False, 'error': str(e)}
                    self.req_socket.send(pickle.dumps(error_response))
    
    def serve_streaming(self):
        """Streaming mode - continuous processing"""
        logger.info("Starting streaming mode")
        
        # Setup input source
        cap = None
        if self.config.input_source == 'camera':
            cap = cv2.VideoCapture(self.config.camera_id)
            logger.info(f"Opened camera {self.config.camera_id}")
        elif self.config.input_source == 'file':
            # Could be implemented for video file input
            pass
        
        fps_counter = 0
        fps_start = time.time()
        
        while self.running.is_set():
            try:
                # Get frame from appropriate source
                if self.config.input_source == 'rust_hub':
                    if self.sub_socket.poll(1000):
                        message = self.sub_socket.recv()
                        data = pickle.loads(message)
                        frame = data['frame']
                        metadata = data.get('metadata', {})
                    else:
                        continue
                        
                elif self.config.input_source == 'camera' and cap:
                    ret, frame = cap.read()
                    if not ret:
                        logger.warning("Failed to read from camera")
                        time.sleep(0.1)
                        continue
                    metadata = {}
                else:
                    time.sleep(0.1)
                    continue
                
                # Process frame
                annotated_frame, detections = self.process_frame(frame)
                
                # Prepare message
                height, width = annotated_frame.shape[:2]
                output_message = {
                    'frame': annotated_frame,
                    'width': width,
                    'height': height,
                    'detections': detections,
                    'metadata': metadata,
                    'timestamp': time.time(),
                    'node_id': self.config.node_id
                }
                
                # Publish
                self.pub_socket.send(pickle.dumps(output_message))
                
                # Update FPS
                fps_counter += 1
                if time.time() - fps_start >= 1.0:
                    self.stats['fps'] = fps_counter / (time.time() - fps_start)
                    fps_counter = 0
                    fps_start = time.time()
                    
                    # Log statistics every second
                    logger.info(
                        f"FPS: {self.stats['fps']:.1f} | "
                        f"Frames: {self.stats['frames_processed']} | "
                        f"Avg inference: {self.stats['avg_inference_time']*1000:.1f}ms | "
                        f"Detections: {self.stats['detections_total']}"
                    )
                
            except Exception as e:
                logger.error(f"Error in streaming mode: {e}")
                time.sleep(0.1)
        
        if cap:
            cap.release()
    
    def start(self):
        """Start the server"""
        self.running.set()
        self.load_model()
        self.setup_sockets()
        self.register_with_hub()
        
        logger.info("Server started. Press Ctrl+C to stop")
        
        try:
            if self.config.mode == 'request_response':
                self.serve_request_response()
            elif self.config.mode == 'streaming':
                self.serve_streaming()
        except KeyboardInterrupt:
            logger.info("Received interrupt signal")
        finally:
            self.shutdown()
    
    def shutdown(self):
        """Clean shutdown"""
        logger.info("Shutting down server...")
        self.running.clear()
        
        # Close sockets
        if self.req_socket:
            self.req_socket.close()
        if self.pub_socket:
            self.pub_socket.close()
        if self.sub_socket:
            self.sub_socket.close()
        
        self.context.term()
        logger.info("Server stopped")


def main():
    parser = argparse.ArgumentParser(description='YOLO Detection Server')
    parser.add_argument('--model', default='yolov8n.pt', help='Path to YOLO model')
    parser.add_argument('--mode', choices=['streaming', 'request_response'], 
                       default='streaming', help='Operating mode')
    parser.add_argument('--input', choices=['rust_hub', 'camera', 'file'],
                       default='rust_hub', help='Input source')
    parser.add_argument('--camera', type=int, default=0, help='Camera device ID')
    parser.add_argument('--pub-endpoint', default='tcp://*:5555', help='Publisher endpoint')
    parser.add_argument('--sub-endpoint', default='tcp://localhost:5557', help='Subscriber endpoint')
    parser.add_argument('--req-endpoint', default='ipc:///tmp/yolo_req', help='Request endpoint')
    parser.add_argument('--hub-api', default='http://localhost:8080/api', help='Hub API URL')
    parser.add_argument('--node-id', default='yolo_node_1', help='Node identifier')
    parser.add_argument('--confidence', type=float, default=0.25, help='Detection confidence threshold')
    parser.add_argument('--iou', type=float, default=0.45, help='IOU threshold')
    parser.add_argument('--no-annotate', action='store_true', help='Disable frame annotation')
    
    args = parser.parse_args()
    
    config = ServerConfig(
        model_path=args.model,
        mode=args.mode,
        input_source=args.input,
        camera_id=args.camera,
        pub_endpoint=args.pub_endpoint,
        sub_endpoint=args.sub_endpoint,
        req_endpoint=args.req_endpoint,
        hub_api=args.hub_api,
        node_id=args.node_id,
        confidence=args.confidence,
        iou=args.iou,
        annotate=not args.no_annotate
    )
    
    server = YOLOServer(config)
    server.start()


if __name__ == '__main__':
    main()
