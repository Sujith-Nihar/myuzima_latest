use crate::models::health_desert::*;
use crate::models::provider::*;
use anyhow::Result;
use log::{info, warn};
use std::collections::HashMap;
use serde_json;
use serde::{Serialize, Deserialize};
use uuid::Uuid;
use chrono::{DateTime, Utc};

/// The Loop - Automated referral system with state persistence
pub struct ReferralService {
    active_sessions: HashMap<String, ReferralSession>,
    completed_sessions: HashMap<String, ReferralSession>,
}

impl ReferralService {
    pub fn new() -> Self {
        Self {
            active_sessions: HashMap::new(),
            completed_sessions: HashMap::new(),
        }
    }

    /// Start a new referral session
    pub fn start_referral_session(&mut self, conversation_id: String, user_id: Option<String>) -> String {
        let session_id = Uuid::new_v4().to_string();
        
        let session = ReferralSession {
            id: session_id.clone(),
            user_id,
            conversation_id,
            status: ReferralStatus::InProgress,
            steps: Vec::new(),
            current_step: 0,
            created_at: chrono::Utc::now(),
            updated_at: chrono::Utc::now(),
            completed_at: None,
        };

        self.active_sessions.insert(session_id.clone(), session);
        info!("🔄 Started referral session: {}", session_id);
        
        session_id
    }

    /// Add a step to the referral process
    pub fn add_referral_step(&mut self, session_id: &str, step: ReferralStep) -> Result<()> {
        if let Some(session) = self.active_sessions.get_mut(session_id) {
            let step_title = step.title.clone();
            session.steps.push(step);
            session.updated_at = chrono::Utc::now();
            info!("📋 Added step to referral session {}: {}", session_id, step_title);
            Ok(())
        } else {
            Err(anyhow::anyhow!("Referral session not found: {}", session_id))
        }
    }

    /// Complete a referral step
    pub fn complete_step(&mut self, session_id: &str, step_id: &str, result_data: serde_json::Value) -> Result<()> {
        if let Some(session) = self.active_sessions.get_mut(session_id) {
            if let Some(step) = session.steps.iter_mut().find(|s| s.id == step_id) {
                step.status = StepStatus::Completed;
                step.completed_at = Some(chrono::Utc::now());
                step.data = result_data;
                session.updated_at = chrono::Utc::now();
                
                info!("✅ Completed step {} in session {}", step_id, session_id);
                
                // Move to next step
                self.advance_to_next_step(session_id)?;
                
                Ok(())
            } else {
                Err(anyhow::anyhow!("Step not found: {}", step_id))
            }
        } else {
            Err(anyhow::anyhow!("Referral session not found: {}", session_id))
        }
    }

    /// Advance to the next step in the referral process
    fn advance_to_next_step(&mut self, session_id: &str) -> Result<()> {
        if let Some(session) = self.active_sessions.get_mut(session_id) {
            session.current_step += 1;
            
            // Check if all steps are completed
            let all_completed = session.steps.iter().all(|step| matches!(step.status, StepStatus::Completed));
            if all_completed {
                session.status = ReferralStatus::Completed;
                session.completed_at = Some(chrono::Utc::now());
                
                // Move to completed sessions
                let completed_session = session.clone();
                self.completed_sessions.insert(session_id.to_string(), completed_session);
                self.active_sessions.remove(session_id);
                
                info!("🎉 Referral session {} completed successfully", session_id);
            }
            
            Ok(())
        } else {
            Err(anyhow::anyhow!("Referral session not found: {}", session_id))
        }
    }

    /// Get current referral session status
    pub fn get_session_status(&self, session_id: &str) -> Option<&ReferralSession> {
        self.active_sessions.get(session_id)
            .or_else(|| self.completed_sessions.get(session_id))
    }

    /// Get next action for user
    pub fn get_next_action(&self, session_id: &str) -> Option<NextAction> {
        if let Some(session) = self.active_sessions.get(session_id) {
            if session.current_step < session.steps.len() {
                let current_step = &session.steps[session.current_step];
                
                Some(NextAction {
                    step_id: current_step.id.clone(),
                    title: current_step.title.clone(),
                    description: current_step.description.clone(),
                    action_type: current_step.step_type.clone(),
                    required: true,
                    data: current_step.data.clone(),
                })
            } else {
                None
            }
        } else {
            None
        }
    }

    /// Create assessment step
    pub fn create_assessment_step(&mut self, session_id: &str, assessment_type: &str) -> Result<()> {
        let step = ReferralStep {
            id: Uuid::new_v4().to_string(),
            step_type: ReferralStepType::Assessment,
            title: format!("Complete {} Assessment", assessment_type),
            description: format!("Please complete the {} assessment to help us understand your needs", assessment_type),
            status: StepStatus::Pending,
            data: serde_json::json!({
                "assessment_type": assessment_type,
                "required": true
            }),
            created_at: chrono::Utc::now(),
            completed_at: None,
        };

        self.add_referral_step(session_id, step)
    }

    /// Create provider matching step
    pub fn create_provider_matching_step(&mut self, session_id: &str, criteria: &SearchCriteria) -> Result<()> {
        let step = ReferralStep {
            id: Uuid::new_v4().to_string(),
            step_type: ReferralStepType::ProviderMatching,
            title: "Find Matching Providers".to_string(),
            description: "We'll find mental health providers that match your specific needs and preferences".to_string(),
            status: StepStatus::Pending,
            data: serde_json::to_value(criteria)?,
            created_at: chrono::Utc::now(),
            completed_at: None,
        };

        self.add_referral_step(session_id, step)
    }

    /// Create contact attempt step
    pub fn create_contact_step(&mut self, session_id: &str, provider: &MentalHealthProvider) -> Result<()> {
        let step = ReferralStep {
            id: Uuid::new_v4().to_string(),
            step_type: ReferralStepType::ContactAttempt,
            title: format!("Contact {}", provider.clinic_name),
            description: format!("Call or visit {} to schedule an appointment", provider.clinic_name),
            status: StepStatus::Pending,
            data: serde_json::json!({
                "provider_id": provider.id,
                "clinic_name": provider.clinic_name,
                "phone": provider.phone,
                "website": provider.website,
                "address": format!("{} {}, {} {}", 
                    provider.street_address, 
                    provider.city, 
                    provider.state, 
                    provider.zip)
            }),
            created_at: chrono::Utc::now(),
            completed_at: None,
        };

        self.add_referral_step(session_id, step)
    }

    /// Create appointment scheduling step
    pub fn create_appointment_step(&mut self, session_id: &str, provider: &MentalHealthProvider) -> Result<()> {
        let step = ReferralStep {
            id: Uuid::new_v4().to_string(),
            step_type: ReferralStepType::AppointmentScheduling,
            title: "Schedule Appointment".to_string(),
            description: format!("Schedule your first appointment with {}", provider.clinic_name),
            status: StepStatus::Pending,
            data: serde_json::json!({
                "provider_id": provider.id,
                "clinic_name": provider.clinic_name,
                "contact_info": {
                    "phone": provider.phone,
                    "website": provider.website,
                    "email": provider.email
                }
            }),
            created_at: chrono::Utc::now(),
            completed_at: None,
        };

        self.add_referral_step(session_id, step)
    }

    /// Create follow-up step
    pub fn create_followup_step(&mut self, session_id: &str, days_from_now: u32) -> Result<()> {
        let followup_date = chrono::Utc::now() + chrono::Duration::days(days_from_now as i64);
        
        let step = ReferralStep {
            id: Uuid::new_v4().to_string(),
            step_type: ReferralStepType::FollowUp,
            title: "Follow-up Check-in".to_string(),
            description: format!("We'll check in with you in {} days to see how your appointment went", days_from_now),
            status: StepStatus::Pending,
            data: serde_json::json!({
                "followup_date": followup_date.to_rfc3339(),
                "days_from_now": days_from_now
            }),
            created_at: chrono::Utc::now(),
            completed_at: None,
        };

        self.add_referral_step(session_id, step)
    }

    /// Get referral progress summary
    pub fn get_progress_summary(&self, session_id: &str) -> Option<ReferralProgress> {
        if let Some(session) = self.get_session_status(session_id) {
            let total_steps = session.steps.len();
            let completed_steps = session.steps.iter()
                .filter(|step| matches!(step.status, StepStatus::Completed))
                .count();
            
            let progress_percentage = if total_steps > 0 {
                (completed_steps as f64 / total_steps as f64) * 100.0
            } else {
                0.0
            };

            Some(ReferralProgress {
                session_id: session_id.to_string(),
                status: session.status.clone(),
                total_steps,
                completed_steps,
                progress_percentage,
                current_step: session.current_step,
                created_at: session.created_at,
                updated_at: session.updated_at,
            })
        } else {
            None
        }
    }

    /// Abandon a referral session
    pub fn abandon_session(&mut self, session_id: &str, reason: Option<String>) -> Result<()> {
        if let Some(mut session) = self.active_sessions.remove(session_id) {
            session.status = ReferralStatus::Abandoned;
            session.updated_at = chrono::Utc::now();
            
            if let Some(reason) = reason {
                warn!("❌ Referral session {} abandoned: {}", session_id, reason);
            } else {
                warn!("❌ Referral session {} abandoned", session_id);
            }
            
            self.completed_sessions.insert(session_id.to_string(), session);
            Ok(())
        } else {
            Err(anyhow::anyhow!("Referral session not found: {}", session_id))
        }
    }
}

/// Next action for user in referral process
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NextAction {
    pub step_id: String,
    pub title: String,
    pub description: String,
    pub action_type: ReferralStepType,
    pub required: bool,
    pub data: serde_json::Value,
}

/// Referral progress summary
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReferralProgress {
    pub session_id: String,
    pub status: ReferralStatus,
    pub total_steps: usize,
    pub completed_steps: usize,
    pub progress_percentage: f64,
    pub current_step: usize,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}
