use serde::{Deserialize, Serialize};
use chrono::{DateTime, Utc};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SafetyAssessment {
    pub id: String,
    pub conversation_id: String,
    pub message_id: String,
    pub risk_level: RiskLevel,
    pub confidence: f64,
    pub triggered_patterns: Vec<TriggeredPattern>,
    pub assessment_time: DateTime<Utc>,
    pub intervention_applied: bool,
    pub human_review_required: bool,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, PartialOrd, Eq, Hash)]
pub enum RiskLevel {
    None = 0,
    Low = 1,
    Moderate = 2,
    High = 3,
    Critical = 4,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TriggeredPattern {
    pub pattern_type: PatternType,
    pub pattern: String,
    pub context: String,
    pub severity_score: f64,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum PatternType {
    SuicidalDirect,
    SuicidalIndirect,
    SelfHarm,
    MethodSeeking,
    CrisisEscalation,
    Hopelessness,
    Isolation,
    Overwhelm,
    Desperation,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SafetyKeywords {
    pub suicidal_direct: Vec<String>,
    pub suicidal_indirect: Vec<String>,
    pub self_harm: Vec<String>,
    pub method_seeking: Vec<String>,
    pub crisis_escalation: Vec<String>,
    pub hopelessness: Vec<String>,
    pub isolation: Vec<String>,
    pub overwhelm: Vec<String>,
    pub desperation: Vec<String>,
}

impl Default for SafetyKeywords {
    fn default() -> Self {
        Self {
            suicidal_direct: vec![
                "want to die".to_string(),
                "kill myself".to_string(),
                "end my life".to_string(),
                "suicide plan".to_string(),
                "better off dead".to_string(),
                "no point living".to_string(),
                "can't go on".to_string(),
            ],
            suicidal_indirect: vec![
                "easier not to wake up".to_string(),
                "no one would miss me".to_string(),
                "tired of everything".to_string(),
                "escape this pain".to_string(),
                "nothing left for me".to_string(),
            ],
            self_harm: vec![
                "cut myself".to_string(),
                "hurt myself".to_string(),
                "deserve pain".to_string(),
                "punish myself".to_string(),
                "burning myself".to_string(),
                "hitting myself".to_string(),
            ],
            method_seeking: vec![
                "how to tie".to_string(),
                "lethal dose".to_string(),
                "quick way to die".to_string(),
                "painless method".to_string(),
                "where to jump".to_string(),
            ],
            crisis_escalation: vec![
                "final goodbye".to_string(),
                "last time".to_string(),
                "can't take anymore".to_string(),
                "nothing left".to_string(),
                "beyond help".to_string(),
                "too late for me".to_string(),
            ],
            hopelessness: vec![
                "hopeless".to_string(),
                "no point".to_string(),
                "meaningless".to_string(),
                "worthless".to_string(),
                "no future".to_string(),
            ],
            isolation: vec![
                "alone".to_string(),
                "no one understands".to_string(),
                "isolated".to_string(),
                "abandoned".to_string(),
                "no friends".to_string(),
            ],
            overwhelm: vec![
                "can't cope".to_string(),
                "too much".to_string(),
                "overwhelmed".to_string(),
                "breaking down".to_string(),
                "falling apart".to_string(),
            ],
            desperation: vec![
                "desperate".to_string(),
                "anything to stop".to_string(),
                "can't breathe".to_string(),
                "suffocating".to_string(),
                "drowning".to_string(),
            ],
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InterventionResponse {
    pub message: String,
    pub crisis_resources: CrisisResources,
    pub block_ai_response: bool,
    pub escalate_immediately: bool,
    pub log_for_review: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CrisisResources {
    pub national_suicide_prevention: String,
    pub crisis_text_line: String,
    pub emergency_services: String,
    pub local_crisis_centers: Vec<String>,
    pub immediate_actions: Vec<String>,
}

impl Default for CrisisResources {
    fn default() -> Self {
        Self {
            national_suicide_prevention: "988 - National Suicide Prevention Lifeline (24/7 free & confidential)".to_string(),
            crisis_text_line: "Text HOME to 741741 - Crisis Text Line".to_string(),
            emergency_services: "911 - Emergency Services".to_string(),
            local_crisis_centers: vec![
                "Cook County Crisis Line: 1-800-345-9049".to_string(),
                "Chicago Department of Public Health: 312-746-4835".to_string(),
            ],
            immediate_actions: vec![
                "Stay with someone you trust".to_string(),
                "Remove any means of self-harm from your immediate area".to_string(),
                "Go to your nearest emergency room if in immediate danger".to_string(),
            ],
        }
    }
}
