use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::fs;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub server: ServerConfig,
    pub inputs: InputsConfig,
    pub outputs: OutputsConfig,
    pub routes: Vec<RouteConfig>,
    #[serde(default)]
    pub publishing: Vec<PublishConfig>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServerConfig {
    pub http_port: u16,
    #[serde(default = "default_ws_port")]
    pub ws_port: u16,
}

fn default_ws_port() -> u16 {
    8081
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InputsConfig {
    #[serde(default)]
    pub usb_cameras: Vec<UsbCameraConfig>,
    #[serde(default)]
    pub zeromq: Vec<ZmqConfig>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UsbCameraConfig {
    pub device: String,
    pub id: String,
    pub resolution: (u32, u32),
    pub fps: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ZmqConfig {
    pub endpoint: String,
    pub id: String,
    pub protocol: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OutputsConfig {
    pub virtual_cameras: Vec<VirtualCameraConfig>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VirtualCameraConfig {
    pub device: String,
    pub id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RouteConfig {
    pub input: String,
    pub outputs: Vec<String>,
    #[serde(default)]
    pub transform: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PublishConfig {
    pub source: String,
    pub endpoint: String,
    pub format: String,
}

impl Config {
    pub fn load(path: &str) -> Result<Self> {
        let contents = fs::read_to_string(path)
            .unwrap_or_else(|_| Self::default_config_string());
        
        let config: Config = toml::from_str(&contents)?;
        Ok(config)
    }

    fn default_config_string() -> String {
        r#"
[server]
http_port = 8080
ws_port = 8081

[[inputs.usb_cameras]]
device = "/dev/video0"
id = "usb_0"
resolution = [1280, 720]
fps = 30

[[inputs.zeromq]]
endpoint = "tcp://*:5555"
id = "zmq_yolo"
protocol = "simple"

[[outputs.virtual_cameras]]
device = "/dev/video20"
id = "virtual_20"

[[outputs.virtual_cameras]]
device = "/dev/video21"
id = "virtual_21"

[[routes]]
input = "usb_0"
outputs = ["virtual_20"]
transform = "none"

[[routes]]
input = "zmq_yolo"
outputs = ["virtual_21"]
transform = "none"
"#
        .to_string()
    }

    pub fn save(&self, path: &str) -> Result<()> {
        let contents = toml::to_string_pretty(self)?;
        fs::write(path, contents)?;
        Ok(())
    }
}
