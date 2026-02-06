use crate::camera::{FrameData, FrameFormat};
use anyhow::Result;
use log::{error, info};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::thread;
use crossbeam_channel::{bounded, Receiver, Sender};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ZmqMessage {
    pub frame: Vec<u8>,
    pub width: u32,
    pub height: u32,
    #[serde(default)]
    pub detections: Vec<Detection>,
    #[serde(default)]
    pub metadata: HashMap<String, String>,
    #[serde(default)]
    pub timestamp: f64,
    #[serde(default)]
    pub node_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Detection {
    pub bbox: Vec<f32>,
    pub confidence: f32,
    pub class_id: i32,
    pub class_name: String,
}

pub struct ZmqSubscriber {
    pub id: String,
    pub endpoint: String,
    frame_receiver: Arc<Mutex<Receiver<FrameData>>>,
    handle: Option<thread::JoinHandle<()>>,
}

impl ZmqSubscriber {
    pub fn new(id: String, endpoint: String, protocol: String) -> Result<Self> {
        info!("Starting ZMQ subscriber {} at {}", id, endpoint);

        let (tx, rx) = bounded::<FrameData>(10);

        let endpoint_clone = endpoint.clone();
        let id_clone = id.clone();

        let handle = thread::spawn(move || {
            if let Err(e) = Self::receive_loop(&id_clone, &endpoint_clone, &protocol, tx) {
                error!("ZMQ subscriber {} error: {}", id_clone, e);
            }
        });

        Ok(Self {
            id,
            endpoint,
            frame_receiver: Arc::new(Mutex::new(rx)),
            handle: Some(handle),
        })
    }

    fn receive_loop(
        id: &str,
        endpoint: &str,
        protocol: &str,
        sender: Sender<FrameData>,
    ) -> Result<()> {
        let context = zmq::Context::new();
        let socket = context.socket(zmq::SUB)?;
        socket.connect(endpoint)?;
        socket.set_subscribe(b"")?;
        
        info!("ZMQ subscriber {} connected", id);

        loop {
            let msg = socket.recv_bytes(0)?;

            let frame_data = match protocol {
                "simple" => Self::parse_simple(&msg)?,
                "metadata" | _ => Self::parse_metadata(&msg)?,
            };

            let _ = sender.try_send(frame_data);
        }
    }

    fn parse_simple(data: &[u8]) -> Result<FrameData> {
        // Simple format: [width:4][height:4][rgb_data]
        if data.len() < 8 {
            return Err(anyhow::anyhow!("Invalid simple message format"));
        }

        let width = u32::from_le_bytes([data[0], data[1], data[2], data[3]]);
        let height = u32::from_le_bytes([data[4], data[5], data[6], data[7]]);
        let frame = data[8..].to_vec();

        Ok(FrameData {
            data: frame,
            width,
            height,
            format: FrameFormat::RGB,
            timestamp: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_secs_f64(),
        })
    }

    fn parse_metadata(data: &[u8]) -> Result<FrameData> {
        // Pickle format from Python
        let message: ZmqMessage = serde_pickle::from_slice(data, Default::default())
            .map_err(|e| anyhow::anyhow!("Failed to deserialize: {}", e))?;

        Ok(FrameData {
            data: message.frame,
            width: message.width,
            height: message.height,
            format: FrameFormat::RGB,
            timestamp: if message.timestamp > 0.0 {
                message.timestamp
            } else {
                std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap()
                    .as_secs_f64()
            },
        })
    }

    pub fn get_frame(&self) -> Option<FrameData> {
        let receiver = self.frame_receiver.lock().unwrap();
        receiver.try_recv().ok()
    }
}

impl Drop for ZmqSubscriber {
    fn drop(&mut self) {
        info!("Closing ZMQ subscriber {}", self.id);
    }
}

pub struct ZmqPublisher {
    pub id: String,
    socket: Arc<Mutex<zmq::Socket>>,
}

impl ZmqPublisher {
    pub fn new(id: String, endpoint: String) -> Result<Self> {
        let context = zmq::Context::new();
        let socket = context.socket(zmq::PUB)?;
        socket.bind(&endpoint)?;

        info!("ZMQ publisher {} bound to {}", id, endpoint);

        Ok(Self {
            id,
            socket: Arc::new(Mutex::new(socket)),
        })
    }

    pub fn publish_frame(&self, frame: &FrameData) -> Result<()> {
        let mut data = Vec::new();
        data.extend_from_slice(&frame.width.to_le_bytes());
        data.extend_from_slice(&frame.height.to_le_bytes());
        data.extend_from_slice(&frame.data);

        let socket = self.socket.lock().unwrap();
        socket.send(&data, 0)?;

        Ok(())
    }
}
