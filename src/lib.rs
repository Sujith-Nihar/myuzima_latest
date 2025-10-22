pub mod models;
pub mod services;
pub mod utils;
pub mod web;
pub mod app_state;

pub use models::{MentalHealthProvider, ChatRequest, ChatResponse, AssessmentResult, AssessmentType};
pub use models::assessment::{AssessmentRequest, AssessmentScore};
pub use models::{AssessmentSeverityLevel, HealthDesertSeverityLevel};
pub use models::assessment::UrgencyLevel as AssessmentUrgencyLevel;
pub use services::*;
pub use utils::{distance, text_analysis};
pub use utils::crisis_detection::{UrgencyLevel as CrisisUrgencyLevel, CrisisDetector, UrgencyAssessment};
pub use app_state::AppState;
