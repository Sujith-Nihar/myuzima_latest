use regex::Regex;
use std::collections::HashMap;

pub struct TextAnalyzer {
    sentiment_patterns: HashMap<String, Vec<Regex>>,
}

impl TextAnalyzer {
    pub fn new() -> Self {
        let mut sentiment_patterns = HashMap::new();

        // Positive sentiment patterns
        let positive_patterns = vec![
            r"(?i)(better|good|hope|help|support|positive|glad|happy|relieved)",
            r"(?i)(improving|healing|recovery|progress|optimistic)",
        ].into_iter()
        .map(|pattern| Regex::new(pattern).unwrap())
        .collect();

        // Negative sentiment patterns
        let negative_patterns = vec![
            r"(?i)(bad|worse|terrible|awful|horrible|depressed|anxious)",
            r"(?i)(hopeless|helpless|worthless|useless|broken|lost)",
        ].into_iter()
        .map(|pattern| Regex::new(pattern).unwrap())
        .collect();

        // Neutral patterns
        let neutral_patterns = vec![
            r"(?i)(okay|fine|alright|normal|usual|same)",
        ].into_iter()
        .map(|pattern| Regex::new(pattern).unwrap())
        .collect();

        sentiment_patterns.insert("positive".to_string(), positive_patterns);
        sentiment_patterns.insert("negative".to_string(), negative_patterns);
        sentiment_patterns.insert("neutral".to_string(), neutral_patterns);

        Self {
            sentiment_patterns,
        }
    }

    pub fn analyze_sentiment(&self, text: &str) -> SentimentResult {
        let mut positive_score = 0;
        let mut negative_score = 0;
        let mut neutral_score = 0;

        // Count matches for each sentiment type
        if let Some(patterns) = self.sentiment_patterns.get("positive") {
            for pattern in patterns {
                positive_score += pattern.find_iter(text).count();
            }
        }

        if let Some(patterns) = self.sentiment_patterns.get("negative") {
            for pattern in patterns {
                negative_score += pattern.find_iter(text).count();
            }
        }

        if let Some(patterns) = self.sentiment_patterns.get("neutral") {
            for pattern in patterns {
                neutral_score += pattern.find_iter(text).count();
            }
        }

        let total_matches = positive_score + negative_score + neutral_score;

        if total_matches == 0 {
            return SentimentResult {
                sentiment: "neutral".to_string(),
                confidence: 0.5,
                positive_score: 0.0,
                negative_score: 0.0,
                neutral_score: 1.0,
            };
        }

        let pos_ratio = positive_score as f64 / total_matches as f64;
        let neg_ratio = negative_score as f64 / total_matches as f64;
        let neut_ratio = neutral_score as f64 / total_matches as f64;

        let (sentiment, confidence) = if neg_ratio > pos_ratio && neg_ratio > neut_ratio {
            ("negative".to_string(), neg_ratio)
        } else if pos_ratio > neut_ratio {
            ("positive".to_string(), pos_ratio)
        } else {
            ("neutral".to_string(), neut_ratio)
        };

        SentimentResult {
            sentiment,
            confidence,
            positive_score: pos_ratio,
            negative_score: neg_ratio,
            neutral_score: neut_ratio,
        }
    }

    pub fn extract_keywords(&self, text: &str) -> Vec<String> {
        // Simple keyword extraction - split on whitespace and filter
        let words: Vec<String> = text
            .to_lowercase()
            .split_whitespace()
            .filter(|word| word.len() > 3) // Filter short words
            .filter(|word| !self.is_stopword(word))
            .map(|word| word.trim_matches(|c: char| !c.is_alphabetic()).to_string())
            .filter(|word| !word.is_empty())
            .collect();

        // Remove duplicates
        let mut unique_words = words;
        unique_words.sort();
        unique_words.dedup();

        unique_words
    }

    fn is_stopword(&self, word: &str) -> bool {
        let stopwords = [
            "the", "a", "an", "and", "or", "but", "in", "on", "at", "to", "for",
            "of", "with", "by", "from", "up", "about", "into", "through", "during",
            "before", "after", "above", "below", "over", "under", "again", "further",
            "then", "once", "here", "there", "when", "where", "why", "how", "all",
            "any", "both", "each", "few", "more", "most", "other", "some", "such",
            "no", "nor", "not", "only", "own", "same", "so", "than", "too", "very",
            "can", "will", "just", "should", "now", "also", "been", "have", "has",
            "had", "do", "does", "did", "will", "would", "could", "should", "may",
            "might", "must", "shall", "am", "is", "are", "was", "were", "be", "been",
            "being", "have", "has", "had", "having", "do", "does", "did", "doing",
        ];

        stopwords.contains(&word.to_lowercase().as_str())
    }
}

#[derive(Debug, Clone)]
pub struct SentimentResult {
    pub sentiment: String,
    pub confidence: f64,
    pub positive_score: f64,
    pub negative_score: f64,
    pub neutral_score: f64,
}
