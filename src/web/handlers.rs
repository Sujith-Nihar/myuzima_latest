use askama::Template;
use axum::{
    response::{Html, IntoResponse, Json},
    extract::{State, Query, Path},
    http::StatusCode,
};
use crate::models::{MentalHealthProvider, ChatRequest, AssessmentType};
use crate::models::assessment::AssessmentRequest;
use crate::AppState;
use chrono::Utc;
use std::collections::{HashMap, HashSet};
use serde_json;

#[derive(Template)]
#[template(path = "home.html")]
struct HomeTemplate {
    show_crisis_banner: bool,
}

#[derive(Template)]
#[template(path = "directory.html")]
struct DirectoryTemplate {
    providers: Vec<MentalHealthProvider>,
    current_time: String,
    show_crisis_banner: bool,
    available_languages: Vec<String>,
    available_insurance: Vec<String>,
    available_specialties: Vec<String>,
    available_genders: Vec<String>,
    available_races: Vec<String>,
}

#[derive(Template)]
#[template(path = "about.html")]
struct AboutTemplate {
    show_crisis_banner: bool,
}

#[derive(Template)]
#[template(path = "black_doctors.html")]
struct BlackDoctorsTemplate {
    show_crisis_banner: bool,
}

#[derive(Template)]
#[template(path = "assessment.html")]
struct AssessmentTemplate {
    show_crisis_banner: bool,
}

#[derive(Template)]
#[template(path = "special_populations.html")]
struct SpecialPopulationsTemplate {
    show_crisis_banner: bool,
}

#[derive(Template)]
#[template(path = "loop_integration.html")]
struct LoopIntegrationTemplate {
    show_crisis_banner: bool,
}

#[derive(Template)]
#[template(path = "university_resources.html")]
struct UniversityResourcesTemplate {
    show_crisis_banner: bool,
}

pub async fn home_page() -> impl IntoResponse {
    let template = HomeTemplate {
        show_crisis_banner: false,
    };

    match template.render() {
        Ok(html) => Html(html).into_response(),
        Err(_) => (StatusCode::INTERNAL_SERVER_ERROR, "Template error").into_response(),
    }
}

pub async fn directory_page(
    State(state): State<AppState>,
) -> impl IntoResponse {
    // Get all providers for the directory view
    let providers = state.provider_matcher.get_all_providers().await;

    // Build dynamic filter options from providers
    let mut languages_set: HashSet<String> = HashSet::new();
    let mut insurance_set: HashSet<String> = HashSet::new();
    let mut specialties_set: HashSet<String> = HashSet::new();
    let mut genders_set: HashSet<String> = HashSet::new();
    let mut races_set: HashSet<String> = HashSet::new();

    for p in &providers {
        for l in &p.languages {
            if !l.trim().is_empty() {
                languages_set.insert(l.trim().to_string());
            }
        }
        for ins in &p.insurance_accepted {
            if !ins.trim().is_empty() {
                insurance_set.insert(ins.trim().to_string());
            }
        }
        for s in &p.specialty {
            if !s.trim().is_empty() {
                specialties_set.insert(s.trim().to_string());
            }
        }
        if let Some(g) = &p.gender {
            for part in g.split(',') {
                let v = part.trim();
                if !v.is_empty() && v.to_lowercase() != "any" {
                    genders_set.insert(v.to_string());
                }
            }
        }
        if let Some(r) = &p.race {
            for part in r.split(',') {
                let v = part.trim();
                if !v.is_empty() && v.to_lowercase() != "any" {
                    races_set.insert(v.to_string());
                }
            }
        }
    }

    let mut available_languages: Vec<String> = languages_set.into_iter().collect();
    let mut available_insurance: Vec<String> = insurance_set.into_iter().collect();
    let mut available_specialties: Vec<String> = specialties_set.into_iter().collect();
    let mut available_genders: Vec<String> = genders_set.into_iter().collect();
    let mut available_races: Vec<String> = races_set.into_iter().collect();

    available_languages.sort();
    available_insurance.sort();
    available_specialties.sort();
    available_genders.sort();
    available_races.sort();

    let template = DirectoryTemplate {
        providers,
        current_time: Utc::now().format("%H:%M").to_string(),
        show_crisis_banner: false,
        available_languages,
        available_insurance,
        available_specialties,
        available_genders,
        available_races,
    };

    match template.render() {
        Ok(html) => Html(html).into_response(),
        Err(e) => {
            log::error!("Template render error: {}", e);
            (StatusCode::INTERNAL_SERVER_ERROR, "Template error").into_response()
        }
    }
}

pub async fn about_page() -> impl IntoResponse {
    let template = AboutTemplate {
        show_crisis_banner: false,
    };

    match template.render() {
        Ok(html) => Html(html).into_response(),
        Err(_) => (StatusCode::INTERNAL_SERVER_ERROR, "Template error").into_response(),
    }
}

pub async fn black_doctors_page() -> impl IntoResponse {
    let template = BlackDoctorsTemplate {
        show_crisis_banner: false,
    };

    match template.render() {
        Ok(html) => Html(html).into_response(),
        Err(e) => {
            log::error!("Black doctors template render error: {}", e);
            (StatusCode::INTERNAL_SERVER_ERROR, "Template error").into_response()
        }
    }
}

pub async fn get_black_doctors() -> impl IntoResponse {
    match std::fs::read_to_string("data/black_doctors_directory.json") {
        Ok(content) => {
            match serde_json::from_str::<serde_json::Value>(&content) {
                Ok(data) => {
                    if let Some(doctors) = data.get("black_doctors") {
                        Json(doctors).into_response()
                    } else {
                        (StatusCode::INTERNAL_SERVER_ERROR, "Invalid data format").into_response()
                    }
                }
                Err(e) => {
                    log::error!("JSON parse error: {}", e);
                    (StatusCode::INTERNAL_SERVER_ERROR, "Data parse error").into_response()
                }
            }
        }
        Err(e) => {
            log::error!("File read error: {}", e);
            (StatusCode::INTERNAL_SERVER_ERROR, "Data not found").into_response()
        }
    }
}

pub async fn get_black_doctors_organizations() -> impl IntoResponse {
    match std::fs::read_to_string("data/black_doctors_directory.json") {
        Ok(content) => {
            match serde_json::from_str::<serde_json::Value>(&content) {
                Ok(data) => {
                    if let Some(organizations) = data.get("organizations") {
                        Json(organizations).into_response()
                    } else {
                        (StatusCode::INTERNAL_SERVER_ERROR, "Invalid data format").into_response()
                    }
                }
                Err(e) => {
                    log::error!("JSON parse error: {}", e);
                    (StatusCode::INTERNAL_SERVER_ERROR, "Data parse error").into_response()
                }
            }
        }
        Err(e) => {
            log::error!("File read error: {}", e);
            (StatusCode::INTERNAL_SERVER_ERROR, "Data not found").into_response()
        }
    }
}

pub async fn get_black_doctors_educational_resources() -> impl IntoResponse {
    match std::fs::read_to_string("data/black_doctors_directory.json") {
        Ok(content) => {
            match serde_json::from_str::<serde_json::Value>(&content) {
                Ok(data) => {
                    if let Some(resources) = data.get("educational_resources") {
                        Json(resources).into_response()
                    } else {
                        (StatusCode::INTERNAL_SERVER_ERROR, "Invalid data format").into_response()
                    }
                }
                Err(e) => {
                    log::error!("JSON parse error: {}", e);
                    (StatusCode::INTERNAL_SERVER_ERROR, "Data parse error").into_response()
                }
            }
        }
        Err(e) => {
            log::error!("File read error: {}", e);
            (StatusCode::INTERNAL_SERVER_ERROR, "Data not found").into_response()
        }
    }
}

pub async fn assessment_page() -> impl IntoResponse {
    let template = AssessmentTemplate {
        show_crisis_banner: false,
    };

    match template.render() {
        Ok(html) => Html(html).into_response(),
        Err(e) => {
            log::error!("Assessment template render error: {}", e);
            (StatusCode::INTERNAL_SERVER_ERROR, "Template error").into_response()
        }
    }
}

pub async fn special_populations_page() -> impl IntoResponse {
    let template = SpecialPopulationsTemplate {
        show_crisis_banner: false,
    };

    match template.render() {
        Ok(html) => Html(html).into_response(),
        Err(e) => {
            log::error!("Special populations template render error: {}", e);
            (StatusCode::INTERNAL_SERVER_ERROR, "Template error").into_response()
        }
    }
}

pub async fn loop_integration_page() -> impl IntoResponse {
    let template = LoopIntegrationTemplate {
        show_crisis_banner: false,
    };

    match template.render() {
        Ok(html) => Html(html).into_response(),
        Err(e) => {
            log::error!("Loop integration template render error: {}", e);
            (StatusCode::INTERNAL_SERVER_ERROR, "Template error").into_response()
        }
    }
}

pub async fn university_resources_page() -> impl IntoResponse {
    let template = UniversityResourcesTemplate {
        show_crisis_banner: false,
    };

    match template.render() {
        Ok(html) => Html(html).into_response(),
        Err(e) => {
            log::error!("University resources template render error: {}", e);
            (StatusCode::INTERNAL_SERVER_ERROR, "Template error").into_response()
        }
    }
}

pub async fn chat_endpoint(
    State(state): State<AppState>,
    Json(request): Json<ChatRequest>,
) -> impl IntoResponse {
    match state.chat_handler.handle_message(request).await {
        Ok(response) => Json(response).into_response(),
        Err(e) => {
            log::error!("Chat handler error: {}", e);
            (StatusCode::INTERNAL_SERVER_ERROR, "Internal server error").into_response()
        }
    }
}


pub async fn get_assessment_types() -> impl IntoResponse {
    let types = vec![
        serde_json::json!({
            "id": "PHQ9",
            "name": "PHQ-9 Depression Assessment",
            "description": "A 9-question depression screening tool",
            "icon": "😔",
            "question_count": 9,
            "estimated_duration": 5
        }),
        serde_json::json!({
            "id": "GAD7",
            "name": "GAD-7 Anxiety Assessment", 
            "description": "A 7-question anxiety screening tool",
            "icon": "😰",
            "question_count": 7,
            "estimated_duration": 4
        }),
        serde_json::json!({
            "id": "DSM5Level1",
            "name": "DSM-5 Level 1 Cross-Cutting",
            "description": "Comprehensive mental health screening",
            "icon": "🧠",
            "question_count": 23,
            "estimated_duration": 10
        })
    ];
    
    Json(types).into_response()
}

pub async fn get_assessment_form(
    State(state): State<AppState>,
    axum::extract::Path(assessment_type): axum::extract::Path<String>,
) -> impl IntoResponse {
    let assessment_type = match assessment_type.as_str() {
        "PHQ9" => AssessmentType::PHQ9,
        "GAD7" => AssessmentType::GAD7,
        "DSM5Level1" => AssessmentType::DSM5Level1,
        "PCL5" => AssessmentType::PCL5,
        _ => {
            return (StatusCode::BAD_REQUEST, Json(serde_json::json!({
                "error": "Invalid assessment type"
            }))).into_response();
        }
    };

    match state.assessment_service.read().await.get_assessment_form(&assessment_type) {
        Ok(form) => Json(form).into_response(),
        Err(e) => {
            log::error!("Assessment form error: {}", e);
            (StatusCode::INTERNAL_SERVER_ERROR, Json(serde_json::json!({
                "error": "Failed to load assessment form"
            }))).into_response()
        }
    }
}

pub async fn submit_assessment(
    State(state): State<AppState>,
    Json(request): Json<AssessmentRequest>,
) -> impl IntoResponse {
    match state.assessment_service.write().await.submit_assessment(request.clone()) {
        Ok(result) => {
            // Also compute provider matches based on assessment
            let matches = state.provider_matcher.find_matches_from_assessment(&result, 3).await;
            Json(serde_json::json!({
                "result": result,
                "matches": matches
            })).into_response()
        },
        Err(e) => {
            log::error!("Assessment submission error: {}", e);
            (StatusCode::INTERNAL_SERVER_ERROR, Json(serde_json::json!({
                "error": "Failed to submit assessment"
            }))).into_response()
        }
    }
}

// API endpoints for Chicago data service methods
pub async fn search_providers(
    State(state): State<AppState>,
    Query(filters): Query<HashMap<String, String>>,
) -> impl IntoResponse {
    let providers = state.chicago_data.search_providers(&filters).await;
    Json(providers).into_response()
}

pub async fn get_provider_stats(State(state): State<AppState>) -> impl IntoResponse {
    let stats = state.chicago_data.get_provider_stats().await;
    Json(stats).into_response()
}

pub async fn sync_from_api(State(state): State<AppState>) -> impl IntoResponse {
    match state.chicago_data.sync_from_api().await {
        Ok(count) => Json(serde_json::json!({
            "success": true,
            "providers_synced": count
        })).into_response(),
        Err(e) => {
            log::error!("Sync error: {}", e);
            (StatusCode::INTERNAL_SERVER_ERROR, Json(serde_json::json!({
                "error": "Sync failed"
            }))).into_response()
        }
    }
}

pub async fn health_check(State(state): State<AppState>) -> impl IntoResponse {
    let healthy = state.chicago_data.health_check().await;
    if healthy {
        Json(serde_json::json!({
            "status": "healthy",
            "service": "Mental Health Finder PoC",
            "version": "0.1.0",
            "timestamp": chrono::Utc::now().to_rfc3339()
        })).into_response()
    } else {
        (StatusCode::SERVICE_UNAVAILABLE, Json(serde_json::json!({
            "status": "unhealthy"
        }))).into_response()
    }
}

pub async fn get_all_providers(State(state): State<AppState>) -> impl IntoResponse {
    let providers = state.provider_matcher.get_all_providers().await;
    Json(providers).into_response()
}

pub async fn enrich_data(State(state): State<AppState>) -> impl IntoResponse {
    match state.chicago_data.enrich_existing_data().await {
        Ok(count) => Json(serde_json::json!({
            "success": true,
            "message": format!("Successfully enriched {} providers with phone numbers and Zocdoc data", count),
            "enriched_count": count
        })).into_response(),
        Err(e) => {
            log::error!("❌ Failed to enrich provider data: {}", e);
            (StatusCode::INTERNAL_SERVER_ERROR, Json(serde_json::json!({
                "error": "Enrichment failed"
            }))).into_response()
        }
    }
}

pub async fn refresh_contacts(State(state): State<AppState>) -> impl IntoResponse {
    match state.chicago_data.refresh_contacts_from_directories().await {
        Ok(updated) => Json(serde_json::json!({
            "success": true,
            "updated": updated
        })).into_response(),
        Err(e) => {
            log::error!("❌ Refresh failed: {}", e);
            (StatusCode::INTERNAL_SERVER_ERROR, Json(serde_json::json!({
                "error": "Refresh failed"
            }))).into_response()
        }
    }
}

pub async fn debug_providers(State(state): State<AppState>) -> impl IntoResponse {
    let providers = state.provider_matcher.get_all_providers().await;
    let total_count = providers.len();
    let with_phone = providers.iter().filter(|p| !p.phone.is_empty()).count();
    let without_phone = total_count - with_phone;
    let with_website = providers.iter().filter(|p| p.website.is_some() && !p.website.as_ref().unwrap().is_empty()).count();
    let without_website = total_count - with_website;
    let with_contact = providers.iter().filter(|p| !p.phone.is_empty() || (p.website.is_some() && !p.website.as_ref().unwrap().is_empty())).count();
    
    let no_phone_samples: Vec<_> = providers.iter()
        .filter(|p| p.phone.is_empty())
        .take(5)
        .map(|p| serde_json::json!({
            "clinic_name": p.clinic_name,
            "street_address": p.street_address,
            "phone": p.phone,
            "website": p.website
        }))
        .collect();
    
    let with_phone_samples: Vec<_> = providers.iter()
        .filter(|p| !p.phone.is_empty())
        .take(5)
        .map(|p| serde_json::json!({
            "clinic_name": p.clinic_name,
            "street_address": p.street_address,
            "phone": p.phone,
            "website": p.website
        }))
        .collect();

    let with_website_samples: Vec<_> = providers.iter()
        .filter(|p| p.website.is_some() && !p.website.as_ref().unwrap().is_empty())
        .take(5)
        .map(|p| serde_json::json!({
            "clinic_name": p.clinic_name,
            "street_address": p.street_address,
            "website": p.website
        }))
        .collect();

    Json(serde_json::json!({
        "total_providers": total_count,
        "with_phone": with_phone,
        "without_phone": without_phone,
        "with_website": with_website,
        "without_website": without_website,
        "with_any_contact": with_contact,
        "samples_without_phone": no_phone_samples,
        "samples_with_phone": with_phone_samples,
        "samples_with_website": with_website_samples
    })).into_response()
}

// Health Desert API endpoints
pub async fn check_health_desert(
    State(state): State<AppState>,
    Json(request): Json<serde_json::Value>,
) -> impl IntoResponse {
    let zip_code = request.get("zip_code")
        .and_then(|v| v.as_str())
        .unwrap_or("");
    let city = request.get("city")
        .and_then(|v| v.as_str())
        .unwrap_or("Chicago");
    let state_abbr = request.get("state")
        .and_then(|v| v.as_str())
        .unwrap_or("IL");

    match state.health_desert_service.write().await.check_health_desert(zip_code, city, state_abbr).await {
        Ok(user_location) => Json(serde_json::to_value(user_location).unwrap()).into_response(),
        Err(e) => {
            log::error!("Health desert check error: {}", e);
            (StatusCode::INTERNAL_SERVER_ERROR, Json(serde_json::json!({
                "error": "Failed to check health desert status"
            }))).into_response()
        }
    }
}

// Special Populations API endpoints
pub async fn get_special_populations(State(state): State<AppState>) -> impl IntoResponse {
    let populations = state.health_desert_service.read().await.get_all_special_populations();
    let populations_value = serde_json::to_value(&populations).unwrap();
    Json(populations_value).into_response()
}

pub async fn get_special_population(
    State(state): State<AppState>,
    Path(population_type): Path<String>,
) -> impl IntoResponse {
    match state.health_desert_service.read().await.get_special_population_resources(&population_type) {
        Some(population) => Json(serde_json::to_value(population).unwrap()).into_response(),
        None => (StatusCode::NOT_FOUND, Json(serde_json::json!({
            "error": "Special population not found"
        }))).into_response(),
    }
}

pub async fn get_university_resources(State(state): State<AppState>) -> impl IntoResponse {
    let resources = state.health_desert_service.read().await.get_university_resources(true, true);
    let resources_value = serde_json::to_value(&resources).unwrap();
    Json(resources_value).into_response()
}

// Referral System API endpoints
pub async fn start_referral_session(
    State(state): State<AppState>,
    Json(request): Json<serde_json::Value>,
) -> impl IntoResponse {
    let conversation_id = request.get("conversation_id")
        .and_then(|v| v.as_str())
        .unwrap_or("");
    let user_id = request.get("user_id")
        .and_then(|v| v.as_str())
        .map(|s| s.to_string());

    let session_id = state.referral_service.write().await.start_referral_session(
        conversation_id.to_string(),
        user_id
    );

    Json(serde_json::json!({
        "session_id": session_id,
        "status": "started"
    })).into_response()
}

pub async fn get_referral_status(
    State(state): State<AppState>,
    Path(session_id): Path<String>,
) -> impl IntoResponse {
    match state.referral_service.read().await.get_session_status(&session_id) {
        Some(session) => Json(serde_json::to_value(session).unwrap()).into_response(),
        None => (StatusCode::NOT_FOUND, Json(serde_json::json!({
            "error": "Referral session not found"
        }))).into_response(),
    }
}

pub async fn complete_referral_step(
    State(state): State<AppState>,
    Path(session_id): Path<String>,
    Json(request): Json<serde_json::Value>,
) -> impl IntoResponse {
    let step_id = request.get("step_id")
        .and_then(|v| v.as_str())
        .unwrap_or("");
    let result_data = request.get("result_data")
        .cloned()
        .unwrap_or(serde_json::Value::Null);

    match state.referral_service.write().await.complete_step(&session_id, step_id, result_data) {
        Ok(_) => Json(serde_json::json!({
            "success": true,
            "message": "Step completed successfully"
        })).into_response(),
        Err(e) => {
            log::error!("Complete referral step error: {}", e);
            (StatusCode::INTERNAL_SERVER_ERROR, Json(serde_json::json!({
                "error": "Failed to complete step"
            }))).into_response()
        }
    }
}

pub async fn get_next_referral_action(
    State(state): State<AppState>,
    Path(session_id): Path<String>,
) -> impl IntoResponse {
    match state.referral_service.read().await.get_next_action(&session_id) {
        Some(action) => Json(serde_json::to_value(action).unwrap()).into_response(),
        None => (StatusCode::NOT_FOUND, Json(serde_json::json!({
            "error": "No next action available"
        }))).into_response(),
    }
}
