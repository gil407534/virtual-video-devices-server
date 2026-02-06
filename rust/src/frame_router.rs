use anyhow::{anyhow, Result};
use std::collections::HashMap;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

pub struct FrameRouter {
    routes: HashMap<String, Route>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Route {
    pub id: String,
    pub input: String,
    pub outputs: Vec<String>,
    pub transform: Transform,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Transform {
    None,
    Rotate90,
    Rotate180,
    Rotate270,
    FlipHorizontal,
    FlipVertical,
}

impl FrameRouter {
    pub fn new() -> Self {
        Self {
            routes: HashMap::new(),
        }
    }

    pub fn add_route(&mut self, input: String, outputs: Vec<String>) -> Result<String> {
        let route_id = Uuid::new_v4().to_string();
        
        let route = Route {
            id: route_id.clone(),
            input: input.clone(),
            outputs,
            transform: Transform::None,
        };

        self.routes.insert(route_id.clone(), route);
        Ok(route_id)
    }

    pub fn remove_route(&mut self, route_id: &str) -> Result<()> {
        self.routes
            .remove(route_id)
            .ok_or_else(|| anyhow!("Route {} not found", route_id))?;
        Ok(())
    }

    pub fn get_outputs(&self, input_id: &str) -> Option<Vec<String>> {
        let mut outputs = Vec::new();
        
        for route in self.routes.values() {
            if route.input == input_id {
                outputs.extend(route.outputs.clone());
            }
        }

        if outputs.is_empty() {
            None
        } else {
            Some(outputs)
        }
    }

    pub fn list_routes(&self) -> Vec<Route> {
        self.routes.values().cloned().collect()
    }

    pub fn get_route(&self, route_id: &str) -> Option<&Route> {
        self.routes.get(route_id)
    }
}

impl Default for Transform {
    fn default() -> Self {
        Transform::None
    }
}

impl std::str::FromStr for Transform {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> Result<Self> {
        match s.to_lowercase().as_str() {
            "none" => Ok(Transform::None),
            "rotate90" => Ok(Transform::Rotate90),
            "rotate180" => Ok(Transform::Rotate180),
            "rotate270" => Ok(Transform::Rotate270),
            "fliphorizontal" => Ok(Transform::FlipHorizontal),
            "flipvertical" => Ok(Transform::FlipVertical),
            _ => Err(anyhow!("Unknown transform: {}", s)),
        }
    }
}
