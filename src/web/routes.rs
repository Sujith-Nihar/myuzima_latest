// Routes are now handled in main.rs using Axum
// This file contains route configuration for the web application

use axum::{
    routing::{get, post},
    Router,
};
use tower_http::services::ServeDir;
use crate::{web::handlers, AppState};

pub fn create_routes() -> Router<AppState> {
    Router::new()
        // Web routes
        .route("/", get(handlers::home_page))
        .route("/directory", get(handlers::directory_page))
        .route("/black-doctors", get(handlers::black_doctors_page))
        .route("/assessment", get(handlers::assessment_page))
        .route("/special-populations", get(handlers::special_populations_page))
        .route("/loop", get(handlers::loop_integration_page))
        .route("/university-resources", get(handlers::university_resources_page))
        .route("/about", get(handlers::about_page))
        
        // API routes
        .route("/api/chat", post(handlers::chat_endpoint))
        .route("/api/health", get(handlers::health_check))
        .route("/api/providers", get(handlers::get_all_providers))
        .route("/api/providers/search", get(handlers::search_providers))
        .route("/api/providers/stats", get(handlers::get_provider_stats))
        .route("/api/providers/sync", post(handlers::sync_from_api))
        .route("/api/enrich", post(handlers::enrich_data))
        .route("/api/refresh-contacts", post(handlers::refresh_contacts))
        .route("/api/debug/providers", get(handlers::debug_providers))
        .route("/api/assessment/types", get(handlers::get_assessment_types))
        .route("/api/assessment/form/:assessment_type", get(handlers::get_assessment_form))
        .route("/api/assessment/submit", post(handlers::submit_assessment))
        
        // New API routes for enhanced features
        .route("/api/health-desert/check", post(handlers::check_health_desert))
        .route("/api/special-populations", get(handlers::get_special_populations))
        .route("/api/special-populations/:population_type", get(handlers::get_special_population))
        
        // Black Doctors API routes
        .route("/api/black-doctors", get(handlers::get_black_doctors))
        .route("/api/black-doctors/organizations", get(handlers::get_black_doctors_organizations))
        .route("/api/black-doctors/educational-resources", get(handlers::get_black_doctors_educational_resources))
        .route("/api/university-resources", get(handlers::get_university_resources))
        .route("/api/referral/start", post(handlers::start_referral_session))
        .route("/api/referral/:session_id/status", get(handlers::get_referral_status))
        .route("/api/referral/:session_id/complete-step", post(handlers::complete_referral_step))
        .route("/api/referral/:session_id/next-action", get(handlers::get_next_referral_action))
        
        // Static files
        .nest_service("/static", ServeDir::new("static"))
}
