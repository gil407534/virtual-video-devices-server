mod api;
mod camera;
mod config;
mod frame_router;
mod input_manager;
mod stats;
mod virtual_camera;
mod zmq_handler;

use actix_files::Files;
use actix_web::{web, App, HttpServer};
use anyhow::Result;
use config::Config;
use log::{error, info};
use std::sync::Arc;
use parking_lot::RwLock;

pub type AppState = Arc<RwLock<State>>;

pub struct State {
    pub config: Config,
    pub input_manager: input_manager::InputManager,
    pub virtual_camera_manager: virtual_camera::VirtualCameraManager,
    pub frame_router: frame_router::FrameRouter,
    pub stats_collector: stats::StatsCollector,
}

#[actix_web::main]
async fn main() -> Result<()> {
    // Initialize logger
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info")).init();

    info!("Camera Hub starting...");

    // Load configuration
    let config = Config::load("config/config.toml")?;
    info!("Configuration loaded");

    // Initialize components
    let input_manager = input_manager::InputManager::new();
    let virtual_camera_manager = virtual_camera::VirtualCameraManager::new();
    let frame_router = frame_router::FrameRouter::new();
    let stats_collector = stats::StatsCollector::new();

    // Create shared state
    let state = Arc::new(RwLock::new(State {
        config: config.clone(),
        input_manager,
        virtual_camera_manager,
        frame_router,
        stats_collector,
    }));

    // Start input sources
    {
        let mut state_lock = state.write();
        state_lock.input_manager.start_usb_cameras(&config.inputs.usb_cameras)?;
        state_lock.input_manager.start_zmq_subscribers(&config.inputs.zeromq)?;
    }

    // Start virtual cameras
    {
        let mut state_lock = state.write();
        state_lock.virtual_camera_manager.create_cameras(&config.outputs.virtual_cameras)?;
    }

    // Setup routes from config
    {
        let mut state_lock = state.write();
        for route_config in &config.routes {
            state_lock.frame_router.add_route(
                route_config.input.clone(),
                route_config.outputs.clone(),
            )?;
        }
    }

    // Start frame processing loop
    let state_clone = state.clone();
    tokio::spawn(async move {
        if let Err(e) = run_frame_loop(state_clone).await {
            error!("Frame processing loop error: {}", e);
        }
    });

    // Start HTTP server
    let http_port = config.server.http_port;
    let state_for_server = state.clone();

    info!("Starting HTTP server on port {}", http_port);

    HttpServer::new(move || {
        App::new()
            .app_data(web::Data::new(state_for_server.clone()))
            // API routes
            .service(
                web::scope("/api")
                    .route("/sources", web::get().to(api::get_sources))
                    .route("/cameras", web::get().to(api::get_cameras))
                    .route("/cameras/create", web::post().to(api::create_camera))
                    .route("/cameras/{id}", web::delete().to(api::delete_camera))
                    .route("/routes", web::get().to(api::get_routes))
                    .route("/routes", web::post().to(api::create_route))
                    .route("/routes/{id}", web::delete().to(api::delete_route))
                    .route("/stats", web::get().to(api::get_stats))
                    .route("/nodes/register", web::post().to(api::register_node))
                    .route("/health", web::get().to(api::health_check)),
            )
            // WebSocket
            .route("/ws", web::get().to(api::websocket))
            // Static files
            .service(Files::new("/static", "./static"))
            // Serve index.html at root
            .route("/", web::get().to(api::serve_index))
    })
    .bind(("0.0.0.0", http_port))?
    .run()
    .await?;

    Ok(())
}

async fn run_frame_loop(state: AppState) -> Result<()> {
    info!("Starting frame processing loop");

    loop {
        // Get frames from all input sources
        let frames = {
            let state_lock = state.read();
            state_lock.input_manager.get_frames()
        };

        // Route frames to appropriate outputs
        for (source_id, frame_data) in frames {
            let outputs = {
                let state_lock = state.read();
                state_lock.frame_router.get_outputs(&source_id)
            };

            if let Some(output_ids) = outputs {
                let mut state_lock = state.write();
                for output_id in output_ids {
                    if let Err(e) = state_lock
                        .virtual_camera_manager
                        .write_frame(&output_id, &frame_data)
                    {
                        error!("Error writing to {}: {}", output_id, e);
                    }
                }
            }
        }

        // Small sleep to prevent busy loop
        tokio::time::sleep(tokio::time::Duration::from_millis(1)).await;
    }
}
