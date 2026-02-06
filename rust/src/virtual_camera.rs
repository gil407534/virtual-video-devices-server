use crate::camera::{rgb_to_yuyv, FrameData, FrameFormat};
use crate::config::VirtualCameraConfig;
use anyhow::{anyhow, Result};
use log::{error, info, warn};
use std::collections::HashMap;
use std::fs::{File, OpenOptions};
use std::io::Write;
use std::os::unix::io::AsRawFd;
use std::path::Path;

pub struct VirtualCameraManager {
    cameras: HashMap<String, VirtualCamera>,
}

impl VirtualCameraManager {
    pub fn new() -> Self {
        Self {
            cameras: HashMap::new(),
        }
    }

    pub fn create_cameras(&mut self, configs: &[VirtualCameraConfig]) -> Result<()> {
        for config in configs {
            info!("Creating virtual camera: {} at {}", config.id, config.device);
            
            let camera = VirtualCamera::new(config.id.clone(), config.device.clone())?;
            self.cameras.insert(config.id.clone(), camera);
        }

        Ok(())
    }

    pub fn create_camera(&mut self, id: String, device: String) -> Result<()> {
        if self.cameras.contains_key(&id) {
            return Err(anyhow!("Camera with id {} already exists", id));
        }

        let camera = VirtualCamera::new(id.clone(), device)?;
        self.cameras.insert(id, camera);
        Ok(())
    }

    pub fn delete_camera(&mut self, id: &str) -> Result<()> {
        self.cameras
            .remove(id)
            .ok_or_else(|| anyhow!("Camera {} not found", id))?;
        Ok(())
    }

    pub fn write_frame(&mut self, id: &str, frame_data: &FrameData) -> Result<()> {
        let camera = self
            .cameras
            .get_mut(id)
            .ok_or_else(|| anyhow!("Camera {} not found", id))?;

        camera.write_frame(frame_data)
    }

    pub fn list_cameras(&self) -> Vec<CameraInfo> {
        self.cameras
            .values()
            .map(|cam| cam.get_info())
            .collect()
    }

    pub fn get_camera_info(&self, id: &str) -> Option<CameraInfo> {
        self.cameras.get(id).map(|cam| cam.get_info())
    }
}

pub struct VirtualCamera {
    pub id: String,
    pub device: String,
    file: File,
    stats: CameraStats,
}

impl VirtualCamera {
    pub fn new(id: String, device: String) -> Result<Self> {
        // Check if device exists
        if !Path::new(&device).exists() {
            warn!("Virtual device {} does not exist, attempting to create it", device);
            // In production, we'd call modprobe v4l2loopback here
            // For now, just return error
            return Err(anyhow!("Device {} does not exist. Create it with: sudo modprobe v4l2loopback", device));
        }

        let file = OpenOptions::new()
            .write(true)
            .open(&device)
            .map_err(|e| anyhow!("Failed to open {}: {}", device, e))?;

        info!("Opened virtual camera {} at {}", id, device);

        Ok(Self {
            id,
            device,
            file,
            stats: CameraStats::new(),
        })
    }

    pub fn write_frame(&mut self, frame_data: &FrameData) -> Result<()> {
        // Convert to YUYV if needed
        let data_to_write = match frame_data.format {
            FrameFormat::RGB => {
                rgb_to_yuyv(&frame_data.data, frame_data.width, frame_data.height)
            }
            FrameFormat::YUYV => frame_data.data.clone(),
            FrameFormat::MJPEG => {
                // Would need to decode MJPEG first
                warn!("MJPEG format not yet supported, skipping frame");
                return Ok(());
            }
        };

        // Write to device
        match self.file.write_all(&data_to_write) {
            Ok(_) => {
                self.stats.frames_written += 1;
                self.stats.bytes_written += data_to_write.len() as u64;
                self.stats.update_fps();
                Ok(())
            }
            Err(e) => {
                self.stats.last_error = Some(format!("Write error: {}", e));
                Err(anyhow!("Failed to write frame: {}", e))
            }
        }
    }

    pub fn get_info(&self) -> CameraInfo {
        CameraInfo {
            id: self.id.clone(),
            device: self.device.clone(),
            connected_app: self.detect_connected_app(),
            stats: self.stats.clone(),
        }
    }

    fn detect_connected_app(&self) -> Option<ConnectedApp> {
        // Read /proc to find which process has this device open
        // This is a simplified version - production would need more robust detection
        
        let fd = self.file.as_raw_fd();
        
        // In a real implementation, we'd scan /proc/*/fd/* for symlinks to our device
        // For now, return None
        None
    }
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct CameraInfo {
    pub id: String,
    pub device: String,
    pub connected_app: Option<ConnectedApp>,
    pub stats: CameraStats,
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct ConnectedApp {
    pub name: String,
    pub pid: u32,
    pub cmdline: String,
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct CameraStats {
    pub frames_written: u64,
    pub bytes_written: u64,
    pub fps: f32,
    pub last_error: Option<String>,
    fps_counter: u32,
    fps_last_check: std::time::Instant,
}

impl CameraStats {
    fn new() -> Self {
        Self {
            frames_written: 0,
            bytes_written: 0,
            fps: 0.0,
            last_error: None,
            fps_counter: 0,
            fps_last_check: std::time::Instant::now(),
        }
    }

    fn update_fps(&mut self) {
        self.fps_counter += 1;
        
        let elapsed = self.fps_last_check.elapsed().as_secs_f32();
        if elapsed >= 1.0 {
            self.fps = self.fps_counter as f32 / elapsed;
            self.fps_counter = 0;
            self.fps_last_check = std::time::Instant::now();
        }
    }
}
