use crate::stats::NodeInfo;
use crate::{frame_router::Route, AppState};
use actix_files::NamedFile;
use actix_web::{web, HttpRequest, HttpResponse, Responder, Result};
use actix_ws::Message;
use log::{error, info};
use serde::{Deserialize, Serialize};
use std::time::Duration;

// ============================================================================
// API Response Types
// ============================================================================

#[derive(Serialize)]
struct ApiResponse<T> {
    success: bool,
    data: Option<T>,
    error: Option<String>,
}

impl<T> ApiResponse<T> {
    fn success(data: T) -> Self {
        Self {
            success: true,
            data: Some(data),
            error: None,
        }
    }

    fn error(msg: String) -> Self {
        Self {
            success: false,
            data: None,
            error: Some(msg),
        }
    }
}

// ============================================================================
// Request Types
// ============================================================================

#[derive(Deserialize)]
pub struct CreateCameraRequest {
    pub id: String,
    pub device: String,
}

#[derive(Deserialize)]
pub struct CreateRouteRequest {
    pub input: String,
    pub outputs: Vec<String>,
}

// ============================================================================
// Root / Static Files
// ============================================================================

pub async fn serve_index() -> Result<NamedFile> {
    Ok(NamedFile::open("static/index.html")?)
}

// ============================================================================
// Health Check
// ============================================================================

pub async fn health_check() -> impl Responder {
    HttpResponse::Ok().json(serde_json::json!({
        "status": "healthy",
        "timestamp": chrono::Utc::now().to_rfc3339()
    }))
}

// ============================================================================
// Sources API
// ============================================================================

pub async fn get_sources(state: web::Data<AppState>) -> impl Responder {
    let state_lock = state.read();
    let sources = state_lock.input_manager.list_sources();
    
    HttpResponse::Ok().json(ApiResponse::success(serde_json::json!({
        "sources": sources
    })))
}

// ============================================================================
// Virtual Cameras API
// ============================================================================

pub async fn get_cameras(state: web::Data<AppState>) -> impl Responder {
    let state_lock = state.read();
    let cameras = state_lock.virtual_camera_manager.list_cameras();
    
    HttpResponse::Ok().json(ApiResponse::success(serde_json::json!({
        "cameras": cameras
    })))
}

pub async fn create_camera(
    state: web::Data<AppState>,
    req: web::Json<CreateCameraRequest>,
) -> impl Responder {
    let mut state_lock = state.write();
    
    match state_lock
        .virtual_camera_manager
        .create_camera(req.id.clone(), req.device.clone())
    {
        Ok(_) => {
            info!("Created virtual camera: {} at {}", req.id, req.device);
            HttpResponse::Ok().json(ApiResponse::success(serde_json::json!({
                "id": req.id,
                "device": req.device
            })))
        }
        Err(e) => {
            error!("Failed to create camera: {}", e);
            HttpResponse::BadRequest().json(ApiResponse::<()>::error(e.to_string()))
        }
    }
}

pub async fn delete_camera(
    state: web::Data<AppState>,
    path: web::Path<String>,
) -> impl Responder {
    let camera_id = path.into_inner();
    let mut state_lock = state.write();
    
    match state_lock.virtual_camera_manager.delete_camera(&camera_id) {
        Ok(_) => {
            info!("Deleted virtual camera: {}", camera_id);
            HttpResponse::Ok().json(ApiResponse::success(serde_json::json!({
                "id": camera_id,
                "deleted": true
            })))
        }
        Err(e) => {
            error!("Failed to delete camera: {}", e);
            HttpResponse::NotFound().json(ApiResponse::<()>::error(e.to_string()))
        }
    }
}

// ============================================================================
// Routes API
// ============================================================================

pub async fn get_routes(state: web::Data<AppState>) -> impl Responder {
    let state_lock = state.read();
    let routes = state_lock.frame_router.list_routes();
    
    HttpResponse::Ok().json(ApiResponse::success(serde_json::json!({
        "routes": routes
    })))
}

pub async fn create_route(
    state: web::Data<AppState>,
    req: web::Json<CreateRouteRequest>,
) -> impl Responder {
    let mut state_lock = state.write();
    
    match state_lock
        .frame_router
        .add_route(req.input.clone(), req.outputs.clone())
    {
        Ok(route_id) => {
            info!("Created route: {} -> {:?}", req.input, req.outputs);
            HttpResponse::Ok().json(ApiResponse::success(serde_json::json!({
                "id": route_id,
                "input": req.input,
                "outputs": req.outputs
            })))
        }
        Err(e) => {
            error!("Failed to create route: {}", e);
            HttpResponse::BadRequest().json(ApiResponse::<()>::error(e.to_string()))
        }
    }
}

pub async fn delete_route(
    state: web::Data<AppState>,
    path: web::Path<String>,
) -> impl Responder {
    let route_id = path.into_inner();
    let mut state_lock = state.write();
    
    match state_lock.frame_router.remove_route(&route_id) {
        Ok(_) => {
            info!("Deleted route: {}", route_id);
            HttpResponse::Ok().json(ApiResponse::success(serde_json::json!({
                "id": route_id,
                "deleted": true
            })))
        }
        Err(e) => {
            error!("Failed to delete route: {}", e);
            HttpResponse::NotFound().json(ApiResponse::<()>::error(e.to_string()))
        }
    }
}

// ============================================================================
// Statistics API
// ============================================================================

pub async fn get_stats(state: web::Data<AppState>) -> impl Responder {
    let state_lock = state.read();
    
    let sources_count = state_lock.input_manager.list_sources().len() as u32;
    let cameras_count = state_lock.virtual_camera_manager.list_cameras().len() as u32;
    let routes_count = state_lock.frame_router.list_routes().len() as u32;
    
    let stats = state_lock.stats_collector.get_system_stats(
        sources_count,
        cameras_count,
        routes_count,
    );
    
    let nodes = state_lock.stats_collector.get_nodes();
    
    HttpResponse::Ok().json(ApiResponse::success(serde_json::json!({
        "system": stats,
        "nodes": nodes
    })))
}

// ============================================================================
// Node Registration API
// ============================================================================

pub async fn register_node(
    state: web::Data<AppState>,
    req: web::Json<NodeInfo>,
) -> impl Responder {
    let state_lock = state.read();
    
    let mut node = req.into_inner();
    node.registered_at = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs_f64();
    
    info!(
        "Registering node: {} (type: {}, pid: {})",
        node.node_id, node.node_type, node.pid
    );
    
    state_lock.stats_collector.register_node(node.clone());
    
    HttpResponse::Ok().json(ApiResponse::success(serde_json::json!({
        "node_id": node.node_id,
        "registered": true
    })))
}

// ============================================================================
// WebSocket API
// ============================================================================

pub async fn websocket(
    req: HttpRequest,
    stream: web::Payload,
    state: web::Data<AppState>,
) -> Result<HttpResponse> {
    let (response, mut session, mut msg_stream) = actix_ws::handle(&req, stream)?;

    info!("WebSocket connection established");

    let state_clone = state.clone();

    actix_web::rt::spawn(async move {
        loop {
            // Send stats every second
            tokio::time::sleep(Duration::from_secs(1)).await;

            let stats_json = {
                let state_lock = state_clone.read();
                
                let sources = state_lock.input_manager.list_sources();
                let cameras = state_lock.virtual_camera_manager.list_cameras();
                let routes = state_lock.frame_router.list_routes();
                let nodes = state_lock.stats_collector.get_nodes();
                
                serde_json::json!({
                    "type": "stats_update",
                    "timestamp": std::time::SystemTime::now()
                        .duration_since(std::time::UNIX_EPOCH)
                        .unwrap()
                        .as_secs(),
                    "data": {
                        "sources": sources,
                        "cameras": cameras,
                        "routes": routes,
                        "nodes": nodes
                    }
                })
            };

            if let Ok(text) = serde_json::to_string(&stats_json) {
                if session.text(text).await.is_err() {
                    break;
                }
            }

            // Check for incoming messages
            if let Ok(Some(msg)) = msg_stream.recv().await {
                match msg {
                    Ok(Message::Close(_)) => break,
                    Ok(Message::Ping(bytes)) => {
                        let _ = session.pong(&bytes).await;
                    }
                    _ => {}
                }
            }
        }

        info!("WebSocket connection closed");
        let _ = session.close(None).await;
    });

    Ok(response)
}
