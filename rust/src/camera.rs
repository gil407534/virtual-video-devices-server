use anyhow::{anyhow, Result};
use log::{error, info};
use rscam::{Camera, Config as CamConfig};
use std::sync::{Arc, Mutex};
use std::thread;
use crossbeam_channel::{bounded, Receiver, Sender};

#[derive(Clone)]
pub struct FrameData {
    pub data: Vec<u8>,
    pub width: u32,
    pub height: u32,
    pub format: FrameFormat,
    pub timestamp: f64,
}

#[derive(Clone, Copy, Debug)]
pub enum FrameFormat {
    RGB,
    YUYV,
    MJPEG,
}

pub struct UsbCamera {
    pub id: String,
    pub device: String,
    frame_receiver: Arc<Mutex<Receiver<FrameData>>>,
    handle: Option<thread::JoinHandle<()>>,
}

impl UsbCamera {
    pub fn new(
        id: String,
        device: String,
        width: u32,
        height: u32,
        fps: u32,
    ) -> Result<Self> {
        info!("Opening USB camera {} at {}", id, device);

        let (tx, rx) = bounded::<FrameData>(10);

        // Spawn capture thread
        let device_clone = device.clone();
        let id_clone = id.clone();
        
        let handle = thread::spawn(move || {
            if let Err(e) = Self::capture_loop(&id_clone, &device_clone, width, height, fps, tx) {
                error!("Camera {} capture error: {}", id_clone, e);
            }
        });

        Ok(Self {
            id,
            device,
            frame_receiver: Arc::new(Mutex::new(rx)),
            handle: Some(handle),
        })
    }

    fn capture_loop(
        id: &str,
        device: &str,
        width: u32,
        height: u32,
        fps: u32,
        sender: Sender<FrameData>,
    ) -> Result<()> {
        let mut camera = Camera::new(device)?;

        camera.start(&CamConfig {
            interval: (1, fps),
            resolution: (width, height),
            format: b"YUYV",
            ..Default::default()
        })?;

        info!("Camera {} started at {}x{} @ {}fps", id, width, height, fps);

        loop {
            let frame = camera.capture()?;
            
            let frame_data = FrameData {
                data: frame.to_vec(),
                width,
                height,
                format: FrameFormat::YUYV,
                timestamp: std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap()
                    .as_secs_f64(),
            };

            // Send frame, drop if buffer full (non-blocking)
            let _ = sender.try_send(frame_data);
        }
    }

    pub fn get_frame(&self) -> Option<FrameData> {
        let receiver = self.frame_receiver.lock().unwrap();
        receiver.try_recv().ok()
    }
}

impl Drop for UsbCamera {
    fn drop(&mut self) {
        info!("Closing camera {}", self.id);
        // Thread will terminate when sender is dropped
    }
}

// Helper to convert YUYV to RGB
pub fn yuyv_to_rgb(yuyv: &[u8], width: u32, height: u32) -> Vec<u8> {
    let mut rgb = vec![0u8; (width * height * 3) as usize];
    
    for y in 0..height {
        for x in 0..(width / 2) {
            let yuyv_idx = ((y * width + x * 2) * 2) as usize;
            let rgb_idx = ((y * width + x * 2) * 3) as usize;
            
            if yuyv_idx + 3 >= yuyv.len() {
                break;
            }
            
            let y0 = yuyv[yuyv_idx] as i32;
            let u = yuyv[yuyv_idx + 1] as i32 - 128;
            let y1 = yuyv[yuyv_idx + 2] as i32;
            let v = yuyv[yuyv_idx + 3] as i32 - 128;
            
            // Pixel 0
            let r0 = (y0 + (1.370705 * v as f32) as i32).clamp(0, 255) as u8;
            let g0 = (y0 - (0.337633 * u as f32) as i32 - (0.698001 * v as f32) as i32).clamp(0, 255) as u8;
            let b0 = (y0 + (1.732446 * u as f32) as i32).clamp(0, 255) as u8;
            
            rgb[rgb_idx] = r0;
            rgb[rgb_idx + 1] = g0;
            rgb[rgb_idx + 2] = b0;
            
            // Pixel 1
            if rgb_idx + 3 < rgb.len() {
                let r1 = (y1 + (1.370705 * v as f32) as i32).clamp(0, 255) as u8;
                let g1 = (y1 - (0.337633 * u as f32) as i32 - (0.698001 * v as f32) as i32).clamp(0, 255) as u8;
                let b1 = (y1 + (1.732446 * u as f32) as i32).clamp(0, 255) as u8;
                
                rgb[rgb_idx + 3] = r1;
                rgb[rgb_idx + 4] = g1;
                rgb[rgb_idx + 5] = b1;
            }
        }
    }
    
    rgb
}

// Helper to convert RGB to YUYV
pub fn rgb_to_yuyv(rgb: &[u8], width: u32, height: u32) -> Vec<u8> {
    let mut yuyv = vec![0u8; (width * height * 2) as usize];
    
    for y in 0..height {
        for x in 0..(width / 2) {
            let rgb_idx = ((y * width + x * 2) * 3) as usize;
            let yuyv_idx = ((y * width + x * 2) * 2) as usize;
            
            if rgb_idx + 5 >= rgb.len() || yuyv_idx + 3 >= yuyv.len() {
                break;
            }
            
            // Pixel 0
            let r0 = rgb[rgb_idx] as f32;
            let g0 = rgb[rgb_idx + 1] as f32;
            let b0 = rgb[rgb_idx + 2] as f32;
            
            // Pixel 1
            let r1 = rgb[rgb_idx + 3] as f32;
            let g1 = rgb[rgb_idx + 4] as f32;
            let b1 = rgb[rgb_idx + 5] as f32;
            
            let y0 = (0.299 * r0 + 0.587 * g0 + 0.114 * b0) as u8;
            let y1 = (0.299 * r1 + 0.587 * g1 + 0.114 * b1) as u8;
            
            let u = ((-0.147 * r0 - 0.289 * g0 + 0.436 * b0) + 128.0) as u8;
            let v = ((0.615 * r0 - 0.515 * g0 - 0.100 * b0) + 128.0) as u8;
            
            yuyv[yuyv_idx] = y0;
            yuyv[yuyv_idx + 1] = u;
            yuyv[yuyv_idx + 2] = y1;
            yuyv[yuyv_idx + 3] = v;
        }
    }
    
    yuyv
}
