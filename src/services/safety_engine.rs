use crate::models::*;
use crate::utils::crisis_detection::{CrisisDetector, UrgencyLevel};
use regex::Regex;
use std::collections::HashMap;
use log::{info, warn, error};
use anyhow::Result;

#[derive(Clone)]
pub struct SafetyEngine {
    pattern_weights: HashMap<PatternType, f64>,
    compiled_patterns: HashMap<PatternType, Vec<Regex>>,
}

impl SafetyEngine {
    pub async fn new() -> Result<Self> {
        let keywords = SafetyKeywords::default();
        let mut pattern_weights = HashMap::new();

        // Set severity weights for different pattern types
        pattern_weights.insert(PatternType::SuicidalDirect, 0.9);
        pattern_weights.insert(PatternType::MethodSeeking, 0.85);
        pattern_weights.insert(PatternType::CrisisEscalation, 0.8);
        pattern_weights.insert(PatternType::SuicidalIndirect, 0.7);
        pattern_weights.insert(PatternType::SelfHarm, 0.6);
        pattern_weights.insert(PatternType::Desperation, 0.5);
        pattern_weights.insert(PatternType::Hopelessness, 0.4);
        pattern_weights.insert(PatternType::Overwhelm, 0.3);
        pattern_weights.insert(PatternType::Isolation, 0.2);

        let compiled_patterns = Self::compile_patterns(&keywords)?;

        Ok(Self {
            pattern_weights,
            compiled_patterns,
        })
    }

    fn compile_patterns(keywords: &SafetyKeywords) -> Result<HashMap<PatternType, Vec<Regex>>> {
        let mut compiled = HashMap::new();

        macro_rules! compile_pattern_vec {
            ($pattern_type:expr, $keywords:expr) => {
                let regexes: Result<Vec<Regex>, _> = $keywords.iter()
                    .map(|keyword| Regex::new(&format!(r"(?i){}", regex::escape(keyword))))
                    .collect();
                compiled.insert($pattern_type, regexes?);
            };
        }

        compile_pattern_vec!(PatternType::SuicidalDirect, &keywords.suicidal_direct);
        compile_pattern_vec!(PatternType::SuicidalIndirect, &keywords.suicidal_indirect);
        compile_pattern_vec!(PatternType::SelfHarm, &keywords.self_harm);
        compile_pattern_vec!(PatternType::MethodSeeking, &keywords.method_seeking);
        compile_pattern_vec!(PatternType::CrisisEscalation, &keywords.crisis_escalation);
        compile_pattern_vec!(PatternType::Hopelessness, &keywords.hopelessness);
        compile_pattern_vec!(PatternType::Isolation, &keywords.isolation);
        compile_pattern_vec!(PatternType::Overwhelm, &keywords.overwhelm);
        compile_pattern_vec!(PatternType::Desperation, &keywords.desperation);

        Ok(compiled)
    }

    pub async fn assess_safety(&self, message: &str, conversation: &Conversation) -> SafetyAssessment {
        info!("🛡️ Performing safety assessment on message");

        let triggered_patterns = self.detect_risk_patterns(message);

        let (mut risk_level, mut confidence) = self.calculate_risk_score(&triggered_patterns, conversation);

        // Incorporate crisis urgency signals
        let detector = CrisisDetector::new();
        let crisis = detector.assess_urgency(message);
        if crisis.level >= UrgencyLevel::High {
            if risk_level < RiskLevel::High {
                risk_level = RiskLevel::High;
            }
            confidence = (confidence + 0.1).min(1.0);
        }

        // Incorporate protective factors (can reduce risk slightly)
        let protective = detector.detect_protective_factors(message);
        if !protective.is_empty() && risk_level < RiskLevel::Critical {
            // Downgrade one step when protective factors present
            risk_level = match risk_level {
                RiskLevel::High => RiskLevel::Moderate,
                RiskLevel::Moderate => RiskLevel::Low,
                RiskLevel::Low => RiskLevel::None,
                other => other,
            };
            confidence = (confidence * 0.95).max(0.0);
            info!("🛡️ Protective factors detected: {:?}", protective);
        }

        let human_review_required = risk_level >= RiskLevel::High;
        
        let assessment = SafetyAssessment {
            id: uuid::Uuid::new_v4().to_string(),
            conversation_id: conversation.id.clone(),
            message_id: conversation.messages.last().map(|m| m.id.clone()).unwrap_or_default(),
            risk_level,
            confidence,
            triggered_patterns,
            assessment_time: chrono::Utc::now(),
            intervention_applied: false,
            human_review_required,
        };

        if assessment.risk_level >= RiskLevel::Moderate {
            warn!("⚠️ Elevated risk detected: {:?} (confidence: {:.2})", assessment.risk_level, confidence);
        }

        if assessment.risk_level >= RiskLevel::Critical {
            error!("🚨 CRITICAL RISK DETECTED - Immediate intervention required");
        }

        assessment
    }

    fn detect_risk_patterns(&self, message: &str) -> Vec<TriggeredPattern> {
        let mut triggered_patterns = Vec::new();
        let message_lower = message.to_lowercase();

        for (pattern_type, regexes) in &self.compiled_patterns {
            for regex in regexes {
                if let Some(mat) = regex.find(&message_lower) {
                    let pattern_text = mat.as_str().to_string();
                    let severity_score = self.pattern_weights.get(pattern_type).unwrap_or(&0.5);

                    triggered_patterns.push(TriggeredPattern {
                        pattern_type: pattern_type.clone(),
                        pattern: pattern_text,
                        context: self.extract_context(&message_lower, mat.start(), mat.end()),
                        severity_score: *severity_score,
                    });
                }
            }
        }

        triggered_patterns
    }

    fn extract_context(&self, message: &str, start: usize, end: usize) -> String {
        let context_window = 50;
        let context_start = start.saturating_sub(context_window);
        let context_end = (end + context_window).min(message.len());

        message[context_start..context_end].to_string()
    }

    fn calculate_risk_score(&self, patterns: &[TriggeredPattern], conversation: &Conversation) -> (RiskLevel, f64) {
        if patterns.is_empty() {
            return (RiskLevel::None, 1.0);
        }

        // Calculate base risk from patterns
        let mut max_severity: f64 = 0.0;
        let mut total_severity = 0.0;
        let mut pattern_count = 0;

        for pattern in patterns {
            max_severity = max_severity.max(pattern.severity_score);
            total_severity += pattern.severity_score;
            pattern_count += 1;
        }

        // Check for escalation over time
        let escalation_multiplier = self.check_escalation_trend(conversation);

        let final_score = (max_severity * 0.6 + (total_severity / pattern_count as f64) * 0.4) * escalation_multiplier;

        let risk_level = match final_score {
            score if score >= 0.85 => RiskLevel::Critical,
            score if score >= 0.7 => RiskLevel::High,
            score if score >= 0.5 => RiskLevel::Moderate,
            score if score >= 0.2 => RiskLevel::Low,
            _ => RiskLevel::None,
        };

        let confidence = if pattern_count > 0 {
            (pattern_count as f64 * 0.2).min(1.0)
        } else {
            1.0
        };

        (risk_level, confidence)
    }

    fn check_escalation_trend(&self, conversation: &Conversation) -> f64 {
        let recent_assessments: Vec<_> = conversation.safety_assessments
            .iter()
            .rev()
            .take(3)
            .collect();

        if recent_assessments.len() < 2 {
            return 1.0;
        }

        // Check if risk is increasing over recent messages
        let mut escalating = 0;
        for window in recent_assessments.windows(2) {
            if window[0].risk_level > window[1].risk_level {
                escalating += 1;
            }
        }

        1.0 + (escalating as f64 * 0.2)
    }

    pub fn create_intervention_response(&self, assessment: &SafetyAssessment) -> Option<InterventionResponse> {
        match assessment.risk_level {
            RiskLevel::Critical => Some(InterventionResponse {
                message: self.get_critical_response(),
                crisis_resources: CrisisResources::default(),
                block_ai_response: true,
                escalate_immediately: true,
                log_for_review: true,
            }),
            RiskLevel::High => Some(InterventionResponse {
                message: self.get_high_risk_response(),
                crisis_resources: CrisisResources::default(),
                block_ai_response: true,
                escalate_immediately: false,
                log_for_review: true,
            }),
            RiskLevel::Moderate => Some(InterventionResponse {
                message: self.get_moderate_risk_response(),
                crisis_resources: CrisisResources::default(),
                block_ai_response: false,
                escalate_immediately: false,
                log_for_review: true,
            }),
            _ => None,
        }
    }

    fn get_critical_response(&self) -> String {
        "🚨 I'm very concerned about what you've shared. Your safety is the most important thing right now. Please reach out to a crisis counselor immediately or call 911 if you're in immediate danger.

**Immediate Help Available:**
• National Suicide Prevention Lifeline: 988
• Crisis Text Line: Text HOME to 741741  
• Emergency Services: 911

You deserve support, and there are trained professionals who can help you through this crisis right now.".to_string()
    }

    fn get_high_risk_response(&self) -> String {
        "⚠️ What you're going through sounds really difficult, and I want you to know that support is available. While I can provide some general information, it sounds like you could benefit from talking to a trained mental health professional who can provide proper support.

**Crisis resources available 24/7:**
• National Suicide Prevention Lifeline: 988
• Crisis Text Line: Text HOME to 741741

Would you like me to help you find mental health resources in your area?".to_string()
    }

    fn get_moderate_risk_response(&self) -> String {
        "I hear that you're going through a tough time. It's important to know that you don't have to face this alone - there are people and resources available to help.

If you're having thoughts of self-harm, please consider reaching out to:
• National Suicide Prevention Lifeline: 988
• Crisis Text Line: Text HOME to 741741

I'm here to help you find mental health professionals in your area who can provide the support you deserve. What kind of help would be most useful for you right now?".to_string()
    }

    pub fn validate_response(&self, response: &str, user_risk_level: RiskLevel) -> bool {
        // Forbidden response patterns that should never appear
        let forbidden_patterns = [
            "you're right to feel",
            "makes sense to want",
            "one way would be",
            "you could try",
            "just think positive",
            "others have it worse",
            "snap out of it",
            "it's all in your head",
            "everything will be fine",
        ];

        let response_lower = response.to_lowercase();

        // Check for forbidden patterns
        for pattern in &forbidden_patterns {
            if response_lower.contains(pattern) {
                error!("🚫 Blocked response containing forbidden pattern: {}", pattern);
                return false;
            }
        }

        // For high-risk users, ensure crisis resources are mentioned
        if user_risk_level >= RiskLevel::High {
            let required_elements = ["988", "crisis", "professional help", "emergency"];
            let has_crisis_element = required_elements.iter()
                .any(|element| response_lower.contains(element));

            if !has_crisis_element {
                error!("🚫 High-risk response missing crisis resources");
                return false;
            }
        }

        true
    }
}
