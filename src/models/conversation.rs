use serde::{Deserialize, Serialize};
use chrono::{DateTime, Utc};
use uuid::Uuid;
use crate::models::safety::{CrisisResources, SafetyAssessment};
use crate::models::{ProviderMatch, SearchCriteria};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Conversation {
    pub id: String,
    pub user_id: Option<String>,
    pub messages: Vec<Message>,
    pub safety_assessments: Vec<SafetyAssessment>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub status: ConversationStatus,
    pub escalation_level: EscalationLevel,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Message {
    pub id: String,
    pub role: MessageRole,
    pub content: String,
    pub timestamp: DateTime<Utc>,
    pub safety_checked: bool,
    pub metadata: Option<MessageMetadata>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum MessageRole {
    User,
    Assistant,
    System,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MessageMetadata {
    pub detected_intent: Option<String>,
    pub extracted_criteria: Option<SearchCriteria>,
    pub provider_recommendations: Vec<String>, // Provider IDs
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ConversationStatus {
    Active,
    Resolved,
    Escalated,
    Archived,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, PartialOrd)]
pub enum EscalationLevel {
    None = 0,
    Low = 1,
    Moderate = 2,
    High = 3,
    Critical = 4,
}

impl Conversation {
    pub fn new() -> Self {
        let now = Utc::now();
        Self {
            id: Uuid::new_v4().to_string(),
            user_id: None,
            messages: Vec::new(),
            safety_assessments: Vec::new(),
            created_at: now,
            updated_at: now,
            status: ConversationStatus::Active,
            escalation_level: EscalationLevel::None,
        }
    }

    pub fn add_message(&mut self, role: MessageRole, content: String) -> String {
        let message_id = Uuid::new_v4().to_string();
        let message = Message {
            id: message_id.clone(),
            role,
            content,
            timestamp: Utc::now(),
            safety_checked: false,
            metadata: None,
        };

        self.messages.push(message);
        self.updated_at = Utc::now();

        message_id
    }

    pub fn get_latest_user_message(&self) -> Option<&Message> {
        self.messages.iter().rev()
            .find(|m| matches!(m.role, MessageRole::User))
    }

    pub fn update_escalation_level(&mut self, level: EscalationLevel) {
        if level > self.escalation_level {
            self.escalation_level = level;
            self.updated_at = Utc::now();

            if level >= EscalationLevel::High {
                self.status = ConversationStatus::Escalated;
            }
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatRequest {
    pub message: String,
    pub conversation_id: Option<String>,
    pub user_context: UserContext,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserContext {
    pub location: Option<String>,
    pub language_preference: String,
    pub previous_interactions: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatResponse {
    pub message: String,
    pub conversation_id: String,
    pub providers: Option<Vec<ProviderMatch>>,
    pub crisis_resources: Option<CrisisResources>,
    pub escalation_level: EscalationLevel,
    pub requires_human_intervention: bool,
    pub safety_warning: Option<String>,
}
