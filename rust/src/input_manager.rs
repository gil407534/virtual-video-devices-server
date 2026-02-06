use crate::camera::{FrameData, UsbCamera};
use crate::config::{UsbCameraConfig, ZmqConfig};
use crate::zmq_handler::ZmqSubscriber;
use anyhow::Result;
use log::info;
use std::collections::HashMap;

pub struct InputManager {
    usb_cameras: HashMap<String, UsbCamera>,
    zmq_subscribers: HashMap<String, ZmqSubscriber>,
}

impl InputManager {
    pub fn new() -> Self {
        Self {
            usb_cameras: HashMap::new(),
            zmq_subscribers: HashMap::new(),
        }
    }

    pub fn start_usb_cameras(&mut self, configs: &[UsbCameraConfig]) -> Result<()> {
        for config in configs {
            info!("Starting USB camera: {}", config.id);
            
            let camera = UsbCamera::new(
                config.id.clone(),
                config.device.clone(),
                config.resolution.0,
                config.resolution.1,
                config.fps,
            )?;

            self.usb_cameras.insert(config.id.clone(), camera);
        }

        Ok(())
    }

    pub fn start_zmq_subscribers(&mut self, configs: &[ZmqConfig]) -> Result<()> {
        for config in configs {
            info!("Starting ZMQ subscriber: {}", config.id);
            
            let subscriber = ZmqSubscriber::new(
                config.id.clone(),
                config.endpoint.clone(),
                config.protocol.clone(),
            )?;

            self.zmq_subscribers.insert(config.id.clone(), subscriber);
        }

        Ok(())
    }

    pub fn get_frames(&self) -> Vec<(String, FrameData)> {
        let mut frames = Vec::new();

        // Get frames from USB cameras
        for (id, camera) in &self.usb_cameras {
            if let Some(frame) = camera.get_frame() {
                frames.push((id.clone(), frame));
            }
        }

        // Get frames from ZMQ subscribers
        for (id, subscriber) in &self.zmq_subscribers {
            if let Some(frame) = subscriber.get_frame() {
                frames.push((id.clone(), frame));
            }
        }

        frames
    }

    pub fn list_sources(&self) -> Vec<SourceInfo> {
        let mut sources = Vec::new();

        for (id, camera) in &self.usb_cameras {
            sources.push(SourceInfo {
                id: id.clone(),
                source_type: "usb_camera".to_string(),
                device: Some(camera.device.clone()),
                endpoint: None,
                status: "active".to_string(),
            });
        }

        for (id, subscriber) in &self.zmq_subscribers {
            sources.push(SourceInfo {
                id: id.clone(),
                source_type: "zeromq".to_string(),
                device: None,
                endpoint: Some(subscriber.endpoint.clone()),
                status: "active".to_string(),
            });
        }

        sources
    }
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct SourceInfo {
    pub id: String,
    pub source_type: String,
    pub device: Option<String>,
    pub endpoint: Option<String>,
    pub status: String,
}
