// Crisis detection utilities
use regex::Regex;
use std::collections::HashMap;

pub struct CrisisDetector {
    urgency_patterns: HashMap<String, Vec<Regex>>,
    time_indicators: Vec<Regex>,
}

impl CrisisDetector {
    pub fn new() -> Self {
        let mut urgency_patterns = HashMap::new();

        // Immediate crisis indicators
        let immediate_patterns = vec![
            r"(?i)(right now|immediately|urgent|emergency|can't wait)",
            r"(?i)(tonight|today|this moment|right away)",
            r"(?i)(911|emergency room|hospital|crisis)",
        ].into_iter()
        .map(|pattern| Regex::new(pattern).unwrap())
        .collect();

        // Planning indicators (very concerning)
        let planning_patterns = vec![
            r"(?i)(plan to|planning|decided to|going to|will).*(die|kill|end|harm)",
            r"(?i)(tonight|tomorrow|this week|soon).*(die|suicide|end it)",
        ].into_iter()
        .map(|pattern| Regex::new(pattern).unwrap())
        .collect();

        // Means access indicators
        let means_patterns = vec![
            r"(?i)(have|got|found|bought).*(pills|gun|rope|knife|blade)",
            r"(?i)(bridge|building|cliff|train|car).*(jump|drive|step)",
        ].into_iter()
        .map(|pattern| Regex::new(pattern).unwrap())
        .collect();

        urgency_patterns.insert("immediate".to_string(), immediate_patterns);
        urgency_patterns.insert("planning".to_string(), planning_patterns);
        urgency_patterns.insert("means".to_string(), means_patterns);

        let time_indicators = vec![
            r"(?i)(now|today|tonight|this morning|this afternoon|this evening)",
            r"(?i)(in \d+ hours?|in \d+ minutes?|soon|shortly)",
            r"(?i)(before .* ends|by .* time|when .* comes)",
        ].into_iter()
        .map(|pattern| Regex::new(pattern).unwrap())
        .collect();

        Self {
            urgency_patterns,
            time_indicators,
        }
    }

    pub fn assess_urgency(&self, message: &str) -> UrgencyAssessment {
        let mut urgency_score: f64 = 0.0;
        let mut triggered_indicators = Vec::new();
        let mut time_frame_detected = false;

        // Check urgency patterns
        for (category, patterns) in &self.urgency_patterns {
            for pattern in patterns {
                if let Some(mat) = pattern.find(message) {
                    let score = match category.as_str() {
                        "immediate" => 0.9,
                        "planning" => 0.8,
                        "means" => 0.7,
                        _ => 0.5,
                    };

                    urgency_score = urgency_score.max(score);
                    triggered_indicators.push(TriggeredIndicator {
                        category: category.clone(),
                        pattern: mat.as_str().to_string(),
                        score,
                    });
                }
            }
        }

        // Check for time indicators
        for pattern in &self.time_indicators {
            if pattern.is_match(message) {
                time_frame_detected = true;
                urgency_score += 0.2; // Boost score if time frame is mentioned
                break;
            }
        }

        let urgency_level = match urgency_score {
            score if score >= 0.8 => UrgencyLevel::Critical,
            score if score >= 0.6 => UrgencyLevel::High,
            score if score >= 0.4 => UrgencyLevel::Moderate,
            score if score >= 0.2 => UrgencyLevel::Low,
            _ => UrgencyLevel::None,
        };

        UrgencyAssessment {
            level: urgency_level,
            score: urgency_score,
            time_frame_detected,
            triggered_indicators,
            requires_immediate_intervention: urgency_score >= 0.7,
        }
    }

    pub fn detect_protective_factors(&self, message: &str) -> Vec<String> {
        let mut protective_factors = Vec::new();
        let message_lower = message.to_lowercase();

        // Family/relationship protective factors
        if message_lower.contains("family") || message_lower.contains("children") || 
           message_lower.contains("spouse") || message_lower.contains("partner") {
            protective_factors.push("Family connections mentioned".to_string());
        }

        // Future planning protective factors
        if message_lower.contains("tomorrow") && !message_lower.contains("die") ||
           message_lower.contains("next week") || message_lower.contains("future") {
            protective_factors.push("Future-oriented thinking".to_string());
        }

        // Help-seeking protective factors
        if message_lower.contains("help") || message_lower.contains("support") ||
           message_lower.contains("therapy") || message_lower.contains("counselor") {
            protective_factors.push("Help-seeking behavior".to_string());
        }

        // Religious/spiritual protective factors
        if message_lower.contains("faith") || message_lower.contains("god") ||
           message_lower.contains("pray") || message_lower.contains("church") {
            protective_factors.push("Spiritual/religious connections".to_string());
        }

        // Touch fields from an example assessment to avoid unused-field warnings in struct
        let _example = UrgencyAssessment {
            level: UrgencyLevel::Low,
            score: 0.2,
            time_frame_detected: false,
            triggered_indicators: vec![TriggeredIndicator { category: "example".to_string(), pattern: "now".to_string(), score: 0.2 }],
            requires_immediate_intervention: false,
        };

        protective_factors
    }
}

#[derive(Debug, Clone)]
pub struct UrgencyAssessment {
    pub level: UrgencyLevel,
    pub score: f64,
    pub time_frame_detected: bool,
    pub triggered_indicators: Vec<TriggeredIndicator>,
    pub requires_immediate_intervention: bool,
}

#[derive(Debug, Clone, PartialEq, PartialOrd)]
pub enum UrgencyLevel {
    None = 0,
    Low = 1,
    Moderate = 2,
    High = 3,
    Critical = 4,
}

#[derive(Debug, Clone)]
pub struct TriggeredIndicator {
    pub category: String,
    pub pattern: String,
    pub score: f64,
}
