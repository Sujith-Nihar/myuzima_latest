use crate::models::assessment::*;
use crate::models::AssessmentSeverityLevel;
use std::collections::HashMap;
use anyhow::Result;
use log::{info, warn};

pub struct AssessmentService {
    // In production, this would be a database connection
    sessions: HashMap<String, AssessmentSession>,
}

impl AssessmentService {
    pub fn new() -> Self {
        Self {
            sessions: HashMap::new(),
        }
    }

    pub fn start_assessment_session(&mut self, conversation_id: String, user_id: Option<String>) -> String {
        let session = AssessmentSession {
            id: uuid::Uuid::new_v4().to_string(),
            conversation_id,
            user_id,
            assessments: Vec::new(),
            created_at: chrono::Utc::now(),
            updated_at: chrono::Utc::now(),
            status: AssessmentStatus::InProgress,
        };

        let session_id = session.id.clone();
        self.sessions.insert(session_id.clone(), session);
        
        info!("📋 Started assessment session: {}", session_id);
        session_id
    }

    pub fn get_assessment_form(&self, assessment_type: &AssessmentType) -> Result<serde_json::Value> {
        let form = match assessment_type {
            AssessmentType::PHQ9 => {
                let assessment = PHQ9Assessment::default();
                serde_json::to_value(assessment)?
            },
            AssessmentType::GAD7 => {
                let assessment = GAD7Assessment::default();
                serde_json::to_value(assessment)?
            },
            AssessmentType::DSM5Level1 => {
                let assessment = DSM5Level1Assessment::default();
                serde_json::to_value(assessment)?
            },
            AssessmentType::PCL5 => {
                // PCL-5 would be implemented here
                serde_json::json!({
                    "message": "PCL-5 assessment not yet implemented",
                    "available_assessments": ["PHQ9", "GAD7", "DSM5Level1"]
                })
            }
        };

        Ok(form)
    }

    pub fn submit_assessment(&mut self, request: AssessmentRequest) -> Result<AssessmentResult> {
        info!("📝 Processing assessment submission: {:?}", request.assessment_type);

        let score = self.calculate_score(&request.assessment_type, &request.responses)?;
        let interpretation = self.generate_interpretation(&request.assessment_type, &score);
        let recommendations = self.generate_recommendations(&request.assessment_type, &score);
        let suggested_specialties = self.suggest_specialties(&request.assessment_type, &score);
        let urgency_level = self.determine_urgency(&request.assessment_type, &score);

        // Store the completed assessment - create session if it doesn't exist
        if !self.sessions.contains_key(&request.conversation_id) {
            self.start_assessment_session(request.conversation_id.clone(), None);
        }
        
        if let Some(session) = self.sessions.get_mut(&request.conversation_id) {
            let completed_assessment = CompletedAssessment {
                assessment_type: request.assessment_type.clone(),
                responses: request.responses,
                score: Some(score.clone()),
                completed_at: chrono::Utc::now(),
                interpretation: Some(interpretation.clone()),
            };

            session.assessments.push(completed_assessment);
            session.updated_at = chrono::Utc::now();
            session.status = AssessmentStatus::Completed;
        }

        Ok(AssessmentResult {
            assessment_type: request.assessment_type,
            score,
            interpretation,
            recommendations,
            suggested_specialties,
            urgency_level,
        })
    }

    fn calculate_score(&self, assessment_type: &AssessmentType, responses: &HashMap<String, AssessmentResponse>) -> Result<AssessmentScore> {
        match assessment_type {
            AssessmentType::PHQ9 => self.calculate_phq9_score(responses),
            AssessmentType::GAD7 => self.calculate_gad7_score(responses),
            AssessmentType::DSM5Level1 => self.calculate_dsm5_score(responses),
            AssessmentType::PCL5 => {
                // PCL-5 scoring would be implemented here
                Ok(AssessmentScore {
                    raw_score: 0,
                    max_possible: 80,
                    severity_level: AssessmentSeverityLevel::Minimal,
                    percentile: None,
                })
            }
        }
    }

    fn calculate_phq9_score(&self, responses: &HashMap<String, AssessmentResponse>) -> Result<AssessmentScore> {
        let mut total_score = 0u32;
        let max_possible = 27u32; // 9 questions × 3 max points each

        for i in 1..=9 {
            let question_id = format!("phq9_{}", i);
            if let Some(AssessmentResponse::Likert(score)) = responses.get(&question_id) {
                total_score += *score as u32;
            }
        }

        let severity_level = match total_score {
            0..=4 => AssessmentSeverityLevel::Minimal,
            5..=9 => AssessmentSeverityLevel::Mild,
            10..=14 => AssessmentSeverityLevel::Moderate,
            15..=19 => AssessmentSeverityLevel::ModeratelySevere,
            20..=27 => AssessmentSeverityLevel::Severe,
            _ => AssessmentSeverityLevel::Severe,
        };

        // Check for suicidal ideation (question 9)
        if let Some(AssessmentResponse::Likert(score)) = responses.get("phq9_9") {
            if *score > 0 {
                warn!("⚠️ PHQ-9 indicates suicidal ideation (Q9 score: {})", score);
            }
        }

        Ok(AssessmentScore {
            raw_score: total_score,
            max_possible,
            severity_level,
            percentile: Some((total_score as f64 / max_possible as f64) * 100.0),
        })
    }

    fn calculate_gad7_score(&self, responses: &HashMap<String, AssessmentResponse>) -> Result<AssessmentScore> {
        let mut total_score = 0u32;
        let max_possible = 21u32; // 7 questions × 3 max points each

        for i in 1..=7 {
            let question_id = format!("gad7_{}", i);
            if let Some(AssessmentResponse::Likert(score)) = responses.get(&question_id) {
                total_score += *score as u32;
            }
        }

        let severity_level = match total_score {
            0..=4 => AssessmentSeverityLevel::Minimal,
            5..=9 => AssessmentSeverityLevel::Mild,
            10..=14 => AssessmentSeverityLevel::Moderate,
            15..=21 => AssessmentSeverityLevel::Severe,
            _ => AssessmentSeverityLevel::Severe,
        };

        Ok(AssessmentScore {
            raw_score: total_score,
            max_possible,
            severity_level,
            percentile: Some((total_score as f64 / max_possible as f64) * 100.0),
        })
    }

    fn calculate_dsm5_score(&self, responses: &HashMap<String, AssessmentResponse>) -> Result<AssessmentScore> {
        let mut domain_scores = HashMap::new();
        let domains = vec![
            "depression", "anxiety", "anger", "mania", "psychosis", 
            "sleep", "memory", "repetitive", "dissociation", "personality", "substance"
        ];

        // Calculate scores for each domain
        for domain in &domains {
            let mut domain_score = 0u32;
            let mut question_count = 0u32;

            for (question_id, response) in responses {
                if question_id.contains(&format!("dsm5_{}", &domain[..3])) {
                    if let AssessmentResponse::Likert(score) = response {
                        domain_score += *score as u32;
                        question_count += 1;
                    }
                }
            }

            if question_count > 0 {
                domain_scores.insert((*domain).to_string(), domain_score);
            }
        }

        // Find highest scoring domain
        let max_domain_score = domain_scores.values().max().unwrap_or(&0);
        let total_score = domain_scores.values().sum::<u32>();
        let max_possible = responses.len() as u32 * 4; // Each question max 4 points

        let severity_level = match max_domain_score {
            0 => AssessmentSeverityLevel::Minimal,
            1..=2 => AssessmentSeverityLevel::Mild,
            3..=4 => AssessmentSeverityLevel::Moderate,
            5..=8 => AssessmentSeverityLevel::ModeratelySevere,
            _ => AssessmentSeverityLevel::Severe,
        };

        // Check for high-risk domains
        if let Some(&psychosis_score) = domain_scores.get("psychosis") {
            if psychosis_score >= 2 {
                warn!("⚠️ DSM-5 indicates possible psychotic symptoms (score: {})", psychosis_score);
            }
        }

        if let Some(&substance_score) = domain_scores.get("substance") {
            if substance_score >= 2 {
                warn!("⚠️ DSM-5 indicates possible substance use issues (score: {})", substance_score);
            }
        }

        Ok(AssessmentScore {
            raw_score: total_score,
            max_possible,
            severity_level,
            percentile: None, // DSM-5 doesn't use percentiles in the same way
        })
    }

    fn generate_interpretation(&self, assessment_type: &AssessmentType, score: &AssessmentScore) -> String {
        match assessment_type {
            AssessmentType::PHQ9 => {
                match score.severity_level {
                    AssessmentSeverityLevel::Minimal => "Your responses suggest minimal depression symptoms. This is within the normal range.".to_string(),
                    AssessmentSeverityLevel::Mild => "Your responses suggest mild depression symptoms. You may benefit from counseling or lifestyle changes.".to_string(),
                    AssessmentSeverityLevel::Moderate => "Your responses suggest moderate depression symptoms. Professional treatment is recommended.".to_string(),
                    AssessmentSeverityLevel::ModeratelySevere => "Your responses suggest moderately severe depression symptoms. Professional treatment is strongly recommended.".to_string(),
                    AssessmentSeverityLevel::Severe => "Your responses suggest severe depression symptoms. Immediate professional treatment is recommended.".to_string(),
                    AssessmentSeverityLevel::VeryHigh => "Your responses suggest severe depression symptoms. Immediate professional treatment is recommended.".to_string(),
                }
            },
            AssessmentType::GAD7 => {
                match score.severity_level {
                    AssessmentSeverityLevel::Minimal => "Your responses suggest minimal anxiety symptoms. This is within the normal range.".to_string(),
                    AssessmentSeverityLevel::Mild => "Your responses suggest mild anxiety symptoms. You may benefit from stress management techniques or counseling.".to_string(),
                    AssessmentSeverityLevel::Moderate => "Your responses suggest moderate anxiety symptoms. Professional treatment may be helpful.".to_string(),
                    AssessmentSeverityLevel::Severe => "Your responses suggest severe anxiety symptoms. Professional treatment is recommended.".to_string(),
                    _ => "Your responses suggest significant anxiety symptoms. Professional evaluation is recommended.".to_string(),
                }
            },
            AssessmentType::DSM5Level1 => {
                match score.severity_level {
                    AssessmentSeverityLevel::Minimal => "Your responses suggest minimal symptoms across mental health domains.".to_string(),
                    AssessmentSeverityLevel::Mild => "Your responses suggest mild symptoms in one or more areas. Consider discussing these with a mental health professional.".to_string(),
                    AssessmentSeverityLevel::Moderate => "Your responses suggest moderate symptoms that may benefit from professional evaluation and treatment.".to_string(),
                    AssessmentSeverityLevel::ModeratelySevere => "Your responses suggest significant symptoms across multiple areas. Professional treatment is recommended.".to_string(),
                    AssessmentSeverityLevel::Severe => "Your responses suggest severe symptoms that require immediate professional attention.".to_string(),
                    AssessmentSeverityLevel::VeryHigh => "Your responses suggest very severe symptoms that require immediate professional attention.".to_string(),
                }
            },
            AssessmentType::PCL5 => "PCL-5 assessment interpretation not yet implemented.".to_string(),
        }
    }

    fn generate_recommendations(&self, assessment_type: &AssessmentType, score: &AssessmentScore) -> Vec<String> {
        let mut recommendations = Vec::new();

        match assessment_type {
            AssessmentType::PHQ9 => {
                match score.severity_level {
                    AssessmentSeverityLevel::Minimal => {
                        recommendations.push("Continue with healthy lifestyle practices".to_string());
                        recommendations.push("Regular exercise and good sleep hygiene".to_string());
                    },
                    AssessmentSeverityLevel::Mild => {
                        recommendations.push("Consider counseling or therapy".to_string());
                        recommendations.push("Practice stress management techniques".to_string());
                        recommendations.push("Maintain social connections".to_string());
                    },
                    AssessmentSeverityLevel::Moderate | AssessmentSeverityLevel::ModeratelySevere => {
                        recommendations.push("Seek professional mental health treatment".to_string());
                        recommendations.push("Consider both therapy and medication evaluation".to_string());
                        recommendations.push("Develop a safety plan if needed".to_string());
                    },
                    AssessmentSeverityLevel::Severe => {
                        recommendations.push("Seek immediate professional treatment".to_string());
                        recommendations.push("Contact a mental health professional today".to_string());
                        recommendations.push("Consider intensive outpatient or inpatient treatment".to_string());
                        recommendations.push("Develop a comprehensive safety plan".to_string());
                    },
                    AssessmentSeverityLevel::VeryHigh => {
                        recommendations.push("Seek immediate professional treatment".to_string());
                        recommendations.push("Contact crisis services if needed".to_string());
                    },
                }
            },
            AssessmentType::GAD7 => {
                match score.severity_level {
                    AssessmentSeverityLevel::Minimal => {
                        recommendations.push("Continue with stress management practices".to_string());
                        recommendations.push("Regular relaxation and mindfulness".to_string());
                    },
                    AssessmentSeverityLevel::Mild => {
                        recommendations.push("Learn anxiety management techniques".to_string());
                        recommendations.push("Consider counseling for coping strategies".to_string());
                    },
                    AssessmentSeverityLevel::Moderate | AssessmentSeverityLevel::Severe => {
                        recommendations.push("Seek professional treatment for anxiety".to_string());
                        recommendations.push("Consider cognitive-behavioral therapy (CBT)".to_string());
                        recommendations.push("Medication evaluation may be helpful".to_string());
                    },
                    _ => {
                        recommendations.push("Seek professional evaluation".to_string());
                    },
                }
            },
            AssessmentType::DSM5Level1 => {
                recommendations.push("Discuss results with a mental health professional".to_string());
                recommendations.push("Consider comprehensive mental health evaluation".to_string());
                if score.raw_score > 10 {
                    recommendations.push("Multiple areas of concern identified - comprehensive treatment recommended".to_string());
                }
            },
            AssessmentType::PCL5 => {
                recommendations.push("PCL-5 recommendations not yet implemented".to_string());
            },
        }

        recommendations
    }

    fn suggest_specialties(&self, assessment_type: &AssessmentType, score: &AssessmentScore) -> Vec<String> {
        let mut specialties = Vec::new();

        match assessment_type {
            AssessmentType::PHQ9 => {
                specialties.push("Depression".to_string());
                specialties.push("Mood Disorders".to_string());
                if matches!(score.severity_level, AssessmentSeverityLevel::ModeratelySevere | AssessmentSeverityLevel::Severe) {
                    specialties.push("Psychiatric Medication Management".to_string());
                }
            },
            AssessmentType::GAD7 => {
                specialties.push("Anxiety Disorders".to_string());
                specialties.push("Cognitive Behavioral Therapy".to_string());
                specialties.push("Stress Management".to_string());
            },
            AssessmentType::DSM5Level1 => {
                specialties.push("General Mental Health".to_string());
                specialties.push("Comprehensive Psychological Evaluation".to_string());
                // Would add specific specialties based on highest scoring domains
            },
            AssessmentType::PCL5 => {
                specialties.push("Trauma and PTSD".to_string());
                specialties.push("EMDR Therapy".to_string());
            },
        }

        specialties
    }

    fn determine_urgency(&self, assessment_type: &AssessmentType, score: &AssessmentScore) -> UrgencyLevel {
        match assessment_type {
            AssessmentType::PHQ9 => {
                match score.severity_level {
                    AssessmentSeverityLevel::Minimal => UrgencyLevel::Routine,
                    AssessmentSeverityLevel::Mild => UrgencyLevel::Routine,
                    AssessmentSeverityLevel::Moderate => UrgencyLevel::Priority,
                    AssessmentSeverityLevel::ModeratelySevere => UrgencyLevel::Urgent,
                    AssessmentSeverityLevel::Severe => UrgencyLevel::Emergency,
                    AssessmentSeverityLevel::VeryHigh => UrgencyLevel::Emergency,
                }
            },
            AssessmentType::GAD7 => {
                match score.severity_level {
                    AssessmentSeverityLevel::Minimal => UrgencyLevel::Routine,
                    AssessmentSeverityLevel::Mild => UrgencyLevel::Routine,
                    AssessmentSeverityLevel::Moderate => UrgencyLevel::Priority,
                    AssessmentSeverityLevel::Severe => UrgencyLevel::Urgent,
                    _ => UrgencyLevel::Priority,
                }
            },
            AssessmentType::DSM5Level1 => {
                match score.severity_level {
                    AssessmentSeverityLevel::Minimal => UrgencyLevel::Routine,
                    AssessmentSeverityLevel::Mild => UrgencyLevel::Routine,
                    AssessmentSeverityLevel::Moderate => UrgencyLevel::Priority,
                    AssessmentSeverityLevel::ModeratelySevere => UrgencyLevel::Urgent,
                    AssessmentSeverityLevel::Severe => UrgencyLevel::Emergency,
                    AssessmentSeverityLevel::VeryHigh => UrgencyLevel::Emergency,
                }
            },
            AssessmentType::PCL5 => UrgencyLevel::Priority,
        }
    }

    pub fn get_session(&self, session_id: &str) -> Option<&AssessmentSession> {
        self.sessions.get(session_id)
    }

    pub fn get_assessment_history(&self, conversation_id: &str) -> Vec<&CompletedAssessment> {
        self.sessions
            .values()
            .filter(|session| session.conversation_id == conversation_id)
            .flat_map(|session| &session.assessments)
            .collect()
    }
}
