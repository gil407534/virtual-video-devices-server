use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Arc;
use parking_lot::RwLock;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SystemStats {
    pub uptime_seconds: u64,
    pub total_frames_processed: u64,
    pub sources_active: u32,
    pub cameras_active: u32,
    pub routes_active: u32,
    pub nodes_registered: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NodeInfo {
    pub node_id: String,
    pub node_type: String,
    pub pid: u32,
    pub mode: String,
    pub input_from: Option<String>,
    pub output_to: String,
    pub capabilities: Vec<String>,
    pub status: String,
    pub registered_at: f64,
}

pub struct StatsCollector {
    start_time: std::time::Instant,
    total_frames: Arc<RwLock<u64>>,
    registered_nodes: Arc<RwLock<HashMap<String, NodeInfo>>>,
}

impl StatsCollector {
    pub fn new() -> Self {
        Self {
            start_time: std::time::Instant::now(),
            total_frames: Arc::new(RwLock::new(0)),
            registered_nodes: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    pub fn increment_frames(&self, count: u64) {
        let mut frames = self.total_frames.write();
        *frames += count;
    }

    pub fn get_system_stats(
        &self,
        sources_count: u32,
        cameras_count: u32,
        routes_count: u32,
    ) -> SystemStats {
        let uptime = self.start_time.elapsed().as_secs();
        let total_frames = *self.total_frames.read();
        let nodes_count = self.registered_nodes.read().len() as u32;

        SystemStats {
            uptime_seconds: uptime,
            total_frames_processed: total_frames,
            sources_active: sources_count,
            cameras_active: cameras_count,
            routes_active: routes_count,
            nodes_registered: nodes_count,
        }
    }

    pub fn register_node(&self, node: NodeInfo) {
        let mut nodes = self.registered_nodes.write();
        nodes.insert(node.node_id.clone(), node);
    }

    pub fn unregister_node(&self, node_id: &str) {
        let mut nodes = self.registered_nodes.write();
        nodes.remove(node_id);
    }

    pub fn get_nodes(&self) -> Vec<NodeInfo> {
        let nodes = self.registered_nodes.read();
        nodes.values().cloned().collect()
    }

    pub fn get_node(&self, node_id: &str) -> Option<NodeInfo> {
        let nodes = self.registered_nodes.read();
        nodes.get(node_id).cloned()
    }
}
