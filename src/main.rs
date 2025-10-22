use std::net::SocketAddr;
use std::sync::Arc;
use tower_http::cors::{CorsLayer, Any};
use log::{info, error};

mod models;
mod services;
mod web;
mod utils;
mod app_state;

use services::{SafetyEngine, ProviderMatcher, ChatHandler, HealthDesertService, ReferralService};
use app_state::AppState;

#[tokio::main]
async fn main() {
    env_logger::init();
    dotenv::dotenv().ok();

    info!("🚀 Mental Health Finder PoC Starting with Axum...");

    // Initialize services
    let safety_engine = SafetyEngine::new().await.expect("Failed to initialize safety engine");
    let provider_matcher = ProviderMatcher::new().await.expect("Failed to initialize provider matcher");
    
    // Extract chicago_data from provider_matcher for shared access
    let chicago_data = provider_matcher.chicago_data.clone();

    let chat_handler = ChatHandler::new(safety_engine.clone(), provider_matcher.clone());

    let assessment_service = crate::services::AssessmentService::new();
    let health_desert_service = HealthDesertService::new();
    let referral_service = ReferralService::new();
    
    let app_state = AppState {
        chat_handler: Arc::new(chat_handler),
        provider_matcher: Arc::new(provider_matcher),
        chicago_data: Arc::new(chicago_data),
        assessment_service: Arc::new(tokio::sync::RwLock::new(assessment_service)),
        health_desert_service: Arc::new(tokio::sync::RwLock::new(health_desert_service)),
        referral_service: Arc::new(tokio::sync::RwLock::new(referral_service)),
    };

    info!("✅ Services initialized");

    // Build the Axum app using centralized routes
    let refresh_state = app_state.clone();
    let initial_state = app_state.clone();
    let app = web::routes::create_routes()
        // Add CORS middleware
        .layer(
            CorsLayer::new()
                .allow_origin(Any)
                .allow_methods(Any)
                .allow_headers(Any)
        )
        .with_state(app_state);

    let addr = SocketAddr::from(([0, 0, 0, 0], 3000));
    info!("🌐 Server starting on http://localhost:3000");
    info!("📱 Directory available at http://directory.localhost:3000");
    info!("🔗 Or access directly at http://localhost:3000/directory");

    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    
    // Background refresh scheduler (daily)
    tokio::spawn(async move {
        let mut interval = tokio::time::interval(std::time::Duration::from_secs(24 * 60 * 60));
        loop {
            interval.tick().await;
            info!("🗓️ Running scheduled contact refresh...");
            if let Err(e) = refresh_state.chicago_data.refresh_contacts_from_directories().await {
                error!("Scheduled refresh failed: {}", e);
            }
            // Periodic cleanup of old conversations
            refresh_state.chat_handler.cleanup_old_conversations().await;
        }
    });

    // One-shot initial refresh shortly after startup (non-blocking)
    tokio::spawn(async move {
        tokio::time::sleep(std::time::Duration::from_secs(5)).await;
        info!("🚀 Initial contact refresh after startup...");
        if let Err(e) = initial_state.chicago_data.refresh_contacts_from_directories().await {
            error!("Initial refresh failed: {}", e);
        }
    });

    axum::serve(listener, app).await.unwrap();
}

