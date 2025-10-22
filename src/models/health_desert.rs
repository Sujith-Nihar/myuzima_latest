use serde::{Deserialize, Serialize};
use chrono::{DateTime, Utc};

/// Health Professional Shortage Area (HPSA) data from HRSA
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HealthDesert {
    pub id: String,
    pub name: String,
    pub state: String,
    pub county: String,
    pub zip_codes: Vec<String>,
    pub shortage_type: ShortageType,
    pub designation_type: DesignationType,
    pub population: Option<u32>,
    pub shortage_score: Option<f64>,
    pub last_updated: DateTime<Utc>,
    pub coordinates: Option<Coordinates>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ShortageType {
    PrimaryCare,
    MentalHealth,
    Dental,
    All,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum DesignationType {
    Geographic, // Entire area is shortage
    Population, // Specific population group
    Facility,   // Specific facility
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Coordinates {
    pub latitude: f64,
    pub longitude: f64,
}

/// User location and desert detection
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserLocation {
    pub zip_code: String,
    pub city: String,
    pub state: String,
    pub coordinates: Option<Coordinates>,
    pub is_in_desert: bool,
    pub desert_info: Option<HealthDesert>,
    pub last_checked: DateTime<Utc>,
}

/// Special population support data
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SpecialPopulation {
    pub id: String,
    pub name: String,
    pub description: String,
    pub resources: Vec<SpecialPopulationResource>,
    pub crisis_contacts: Vec<CrisisContact>,
    pub university_resources: Vec<UniversityResource>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SpecialPopulationResource {
    pub id: String,
    pub name: String,
    pub description: String,
    pub contact_info: ContactInfo,
    pub services: Vec<String>,
    pub eligibility: Vec<String>,
    pub hours: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CrisisContact {
    pub name: String,
    pub phone: String,
    pub text: Option<String>,
    pub website: Option<String>,
    pub description: String,
    pub available_24_7: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UniversityResource {
    pub id: String,
    pub university_name: String,
    pub resource_name: String,
    pub description: String,
    pub contact_info: ContactInfo,
    pub services: Vec<String>,
    pub student_specific: bool,
    pub parent_specific: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContactInfo {
    pub phone: Option<String>,
    pub email: Option<String>,
    pub website: Option<String>,
    pub address: Option<String>,
}

/// Provider ratings and reviews
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProviderRating {
    pub id: String,
    pub provider_id: String,
    pub user_id: Option<String>,
    pub rating: u8, // 1-5 stars
    pub review_text: Option<String>,
    pub categories: Vec<RatingCategory>,
    pub created_at: DateTime<Utc>,
    pub verified: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RatingCategory {
    pub category: String, // "communication", "accessibility", "effectiveness", etc.
    pub score: u8, // 1-5
}

/// Automated referral system (The Loop)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReferralSession {
    pub id: String,
    pub user_id: Option<String>,
    pub conversation_id: String,
    pub status: ReferralStatus,
    pub steps: Vec<ReferralStep>,
    pub current_step: usize,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub completed_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ReferralStatus {
    InProgress,
    WaitingForUser,
    Completed,
    Abandoned,
    Escalated,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReferralStep {
    pub id: String,
    pub step_type: ReferralStepType,
    pub title: String,
    pub description: String,
    pub status: StepStatus,
    pub data: serde_json::Value,
    pub created_at: DateTime<Utc>,
    pub completed_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ReferralStepType {
    Assessment,
    ProviderMatching,
    ContactAttempt,
    AppointmentScheduling,
    FollowUp,
    ResourceConnection,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum StepStatus {
    Pending,
    InProgress,
    Completed,
    Failed,
    Skipped,
}

/// Symptom severity tracking
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SymptomSeverity {
    pub condition: String,
    pub severity: SeverityLevel,
    pub color_code: String, // Hex color for UI
    pub description: String,
    pub recommended_action: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum SeverityLevel {
    Minimal,    // Yellow
    Mild,       // Light Orange
    Moderate,   // Orange
    Severe,     // Red
    Critical,   // Dark Red
}

impl SymptomSeverity {
    pub fn get_color_code(&self) -> &str {
        match self.severity {
            SeverityLevel::Minimal => "#FEF3C7", // Yellow
            SeverityLevel::Mild => "#FED7AA",    // Light Orange
            SeverityLevel::Moderate => "#FB923C", // Orange
            SeverityLevel::Severe => "#EF4444",   // Red
            SeverityLevel::Critical => "#DC2626", // Dark Red
        }
    }
}
