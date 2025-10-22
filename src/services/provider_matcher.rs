use crate::models::*;
use crate::models::assessment::UrgencyLevel;
use crate::services::ChicagoDataService;
use crate::utils::text_analysis::TextAnalyzer;
use std::collections::HashMap;
use log::{info, debug};
use anyhow::Result;

#[derive(Clone)]
pub struct ProviderMatcher {
    providers: Vec<MentalHealthProvider>,
    specialty_keywords: HashMap<String, Vec<String>>,
    pub chicago_data: ChicagoDataService,
}

impl ProviderMatcher {
    pub async fn new() -> Result<Self> {
        let mut chicago_data = ChicagoDataService::new();
        
        // Try to initialize database connection (use default SQLite if no URL provided)
        let database_url = std::env::var("DATABASE_URL").ok();
        if let Err(e) = chicago_data.initialize(database_url.as_deref()).await {
            info!("⚠️ Database connection failed, using fallback: {}", e);
        }

        let mut providers = chicago_data.get_all_providers().await;
        if providers.is_empty() {
            // Fallback to built-in samples to ensure matcher has data
            providers = Self::load_sample_providers();
        }
        let specialty_keywords = Self::build_specialty_keywords();

        info!("✅ Provider matcher initialized with {} providers", providers.len());

        Ok(Self {
            providers,
            specialty_keywords,
            chicago_data,
        })
    }

    pub async fn find_matches(&self, criteria: &SearchCriteria, limit: usize) -> Vec<ProviderMatch> {
        info!("🔍 Finding provider matches for criteria: {:?}", criteria);

        let mut matches: Vec<ProviderMatch> = self.providers
            .iter()
            // Hard filter by requested language when specified
            .filter(|provider| {
                if let Some(ref lang) = criteria.language {
                    Self::provider_supports_language(provider, lang)
                } else {
                    true
                }
            })
            .map(|provider| ProviderMatch::new(provider.clone(), criteria))
            .filter(|pm| pm.overall_score > 0.1) // Minimum threshold
            .collect();

        // Sort by overall score (descending)
        matches.sort_by(|a, b| b.overall_score.partial_cmp(&a.overall_score).unwrap());

        // Take top matches
        matches.truncate(limit);

        debug!("Found {} matches", matches.len());

        matches
    }

    pub async fn get_all_providers(&self) -> Vec<MentalHealthProvider> {
        // Get fresh data from Chicago data service
        let fresh_providers = self.chicago_data.get_all_providers().await;
        if !fresh_providers.is_empty() {
            fresh_providers
        } else {
            // Fallback to cached providers
            self.providers.clone()
        }
    }

    pub async fn analyze_user_needs(&self, message: &str) -> SearchCriteria {
        info!("🧠 Analyzing user needs from message");

        let message_lower = message.to_lowercase();
        let mut criteria = SearchCriteria {
            query: Some(message.to_string()),
            specialties: Vec::new(),
            insurance: None,
            language: None,
            age_group: None,
            location: None,
            zipcode: None,
            telehealth_required: false,
            sliding_scale_required: false,
            crisis_support_needed: false,
            gender: None,
            race: None,
        };

        // Lightweight sentiment/keyword analysis to influence criteria
        let analyzer = TextAnalyzer::new();
        let sentiment = analyzer.analyze_sentiment(message);
        // Touch sentiment component scores to avoid unused-field warnings
        let _ = (sentiment.positive_score, sentiment.negative_score, sentiment.neutral_score);
        // Extract keywords (not strictly needed for logic yet) to drive future enhancements
        let _keywords = analyzer.extract_keywords(message);
        if sentiment.sentiment == "negative" && sentiment.confidence >= 0.6 {
            criteria.crisis_support_needed = true;
        }

        // Detect specialties from message
        for (specialty, keywords) in &self.specialty_keywords {
            for keyword in keywords {
                if message_lower.contains(keyword) {
                    criteria.specialties.push(specialty.clone());
                    break;
                }
            }
        }

        // Detect service preferences
        if message_lower.contains("online") || message_lower.contains("video") || 
           message_lower.contains("telehealth") || message_lower.contains("virtual") {
            criteria.telehealth_required = true;
        }

        if message_lower.contains("affordable") || message_lower.contains("cheap") ||
           message_lower.contains("sliding scale") || message_lower.contains("low cost") {
            criteria.sliding_scale_required = true;
        }

        if message_lower.contains("crisis") || message_lower.contains("emergency") ||
           message_lower.contains("urgent") || message_lower.contains("immediate") {
            criteria.crisis_support_needed = true;
        }

        // Detect age groups
        if message_lower.contains("teen") || message_lower.contains("adolescent") {
            criteria.age_group = Some("adolescent".to_string());
        } else if message_lower.contains("child") || message_lower.contains("kid") {
            criteria.age_group = Some("child".to_string());
        } else if message_lower.contains("senior") || message_lower.contains("elderly") {
            criteria.age_group = Some("senior".to_string());
        }

        // Detect insurance mentions
        let insurance_keywords = [
            ("blue cross", "Blue Cross Blue Shield"),
            ("bluecross", "Blue Cross Blue Shield"),
            ("bcbs", "Blue Cross Blue Shield"),
            ("anthem", "Blue Cross Blue Shield"),
            ("blueshield", "Blue Cross Blue Shield"),
            ("aetna", "Aetna"),
            ("cvs aetna", "Aetna"),
            ("cigna", "Cigna"),
            ("evernorth", "Cigna"),
            ("humana", "Humana"),
            ("medicaid", "Medicaid"),
            ("public aid", "Medicaid"),
            ("all kids", "Medicaid"),
            ("chip", "Medicaid"),
            ("medicare", "Medicare"),
            ("united", "UnitedHealthcare"),
            ("united healthcare", "UnitedHealthcare"),
            ("uhc", "UnitedHealthcare"),
            ("optum", "UnitedHealthcare"),
            ("blue precision", "Blue Cross Blue Shield"),
            ("tricare", "TRICARE"),
            ("va", "VA"),
            ("self pay", "Self-Pay"),
            ("self-pay", "Self-Pay"),
            ("cash", "Self-Pay"),
            ("no insurance", "Self-Pay"),
        ];

        for (keyword, insurance) in &insurance_keywords {
            if message_lower.contains(keyword) {
                criteria.insurance = Some(insurance.to_string());
                break;
            }
        }

        // Detect language mentions (robust aliases)
        let language_map = vec![
            (vec!["english", "inglés", "anglais", "inglês"], "English"),
            (vec!["spanish", "español", "castellano"], "Spanish"),
            (vec!["chinese", "mandarin chinese", "中文", "汉语", "漢語"], "Chinese"),
            (vec!["mandarin", "普通话", "國語", "guoyu", "putonghua"], "Mandarin"),
            (vec!["cantonese", "粤语", "粵語", "guangdonghua"], "Cantonese"),
            (vec!["polish", "polski"], "Polish"),
            (vec!["hindi", "हिंदी"], "Hindi"),
            (vec!["urdu", "اردو"], "Urdu"),
            (vec!["russian", "русский", "рус"], "Russian"),
            (vec!["tagalog", "filipino"], "Tagalog"),
            (vec!["portuguese", "português"], "Portuguese"),
            (vec!["arabic", "العربية"], "Arabic"),
            (vec!["korean", "한국어", "조선말"], "Korean"),
            (vec!["vietnamese", "tiếng việt"], "Vietnamese"),
            (vec!["french", "français"], "French"),
        ];

        for (aliases, canonical) in language_map {
            if aliases.iter().any(|a| message_lower.contains(a)) {
                criteria.language = Some(canonical.to_string());
                break;
            }
        }

        // Detect location (Chicago area defaults)
        if message_lower.contains("chicago") || message_lower.contains("cook county") {
            criteria.location = Some("Chicago".to_string());
        }

        // Detect zipcode using regex pattern
        let zipcode_regex = regex::Regex::new(r"\b(\d{5})\b").unwrap();
        if let Some(captures) = zipcode_regex.find(&message) {
            let zipcode = captures.as_str().to_string();
            // Validate it's a Chicago area zipcode (60xxx or nearby suburbs)
            if zipcode.starts_with("60") || zipcode.starts_with("80") {
                criteria.zipcode = Some(zipcode);
            }
        }

        // Detect gender preferences
        let gender_keywords = ["female", "woman", "male", "man", "non-binary"];
        for keyword in &gender_keywords {
            if message_lower.contains(keyword) {
                criteria.gender = Some(keyword.to_string());
                break;
            }
        }

        // Detect race/ethnicity preferences
        let race_keywords = [
            "black", "african american", "hispanic", "latino", "latina", "asian",
            "white", "caucasian", "native american", "indigenous"
        ];
        for keyword in &race_keywords {
            if message_lower.contains(keyword) {
                criteria.race = Some(keyword.to_string());
                break;
            }
        }

        // Remove duplicates from specialties
        criteria.specialties.sort();
        criteria.specialties.dedup();

        debug!("Analyzed criteria: {:?}", criteria);

        criteria
    }

    fn provider_supports_language(provider: &MentalHealthProvider, requested: &str) -> bool {
        let req = requested.to_lowercase();
        let aliases: Vec<&str> = match req.as_str() {
            "chinese" => vec!["chinese", "mandarin", "cantonese"],
            "mandarin" => vec!["mandarin", "chinese"],
            "cantonese" => vec!["cantonese", "chinese"],
            "spanish" => vec!["spanish", "español"],
            other => vec![other],
        };
        provider.languages.iter().any(|l| {
            let ll = l.to_lowercase();
            aliases.iter().any(|a| ll.contains(a))
        })
    }

    fn build_specialty_keywords() -> HashMap<String, Vec<String>> {
        let mut keywords = HashMap::new();

        keywords.insert("Anxiety Disorders".to_string(), vec![
            "anxiety".to_string(),
            "anxious".to_string(),
            "panic".to_string(),
            "worry".to_string(),
            "nervous".to_string(),
            "stress".to_string(),
            "phobia".to_string(),
            "social anxiety".to_string(),
            "agoraphobia".to_string(),
        ]);

        keywords.insert("Depression".to_string(), vec![
            "depression".to_string(),
            "depressed".to_string(),
            "sad".to_string(),
            "hopeless".to_string(),
            "empty".to_string(),
            "mood".to_string(),
            "bipolar".to_string(),
        ]);

        keywords.insert("Trauma & PTSD".to_string(), vec![
            "trauma".to_string(),
            "ptsd".to_string(),
            "flashbacks".to_string(),
            "abuse".to_string(),
            "assault".to_string(),
            "violence".to_string(),
            "accident".to_string(),
        ]);

        keywords.insert("Couples Therapy".to_string(), vec![
            "couples".to_string(),
            "relationship".to_string(),
            "marriage".to_string(),
            "partner".to_string(),
            "communication".to_string(),
        ]);

        keywords.insert("Family Therapy".to_string(), vec![
            "family".to_string(),
            "parenting".to_string(),
            "children".to_string(),
            "teen".to_string(),
            "adolescent".to_string(),
        ]);

        keywords.insert("Addiction & Substance Abuse".to_string(), vec![
            "addiction".to_string(),
            "substance".to_string(),
            "alcohol".to_string(),
            "drugs".to_string(),
            "recovery".to_string(),
            "sober".to_string(),
        ]);

        keywords.insert("Eating Disorders".to_string(), vec![
            "eating".to_string(),
            "anorexia".to_string(),
            "bulimia".to_string(),
            "binge".to_string(),
            "food".to_string(),
        ]);

        keywords.insert("Grief & Loss".to_string(), vec![
            "grief".to_string(),
            "loss".to_string(),
            "death".to_string(),
            "mourning".to_string(),
            "bereavement".to_string(),
        ]);

        keywords.insert("ADHD".to_string(), vec![
            "adhd".to_string(),
            "attention".to_string(),
            "focus".to_string(),
            "hyperactive".to_string(),
            "concentration".to_string(),
        ]);

        keywords
    }

    fn load_sample_providers() -> Vec<MentalHealthProvider> {
        vec![
            MentalHealthProvider {
                id: "1".to_string(),
                first_name: Some("Dr. Sarah".to_string()),
                last_name: Some("Johnson".to_string()),
                clinic_name: "Chicago Mental Health Center".to_string(),
                street_address: "123 N Michigan Ave".to_string(),
                suite: Some("Suite 200".to_string()),
                city: "Chicago".to_string(),
                state: "IL".to_string(),
                zip: "60601".to_string(),
                phone: "(312) 555-0101".to_string(),
                email: Some("info@cmhc.org".to_string()),
                website: Some("https://cmhc.org".to_string()),
                specialty: vec!["Anxiety Disorders".to_string(), "Depression".to_string()],
                insurance_accepted: vec!["Blue Cross Blue Shield".to_string(), "Aetna".to_string(), "Medicaid".to_string()],
                languages: vec!["English".to_string(), "Spanish".to_string()],
                age_groups: vec!["adult".to_string()],
                credentials: vec!["PhD".to_string(), "Licensed Psychologist".to_string()],
                telehealth_available: true,
                sliding_scale: true,
                crisis_services: false,
                availability_hours: Some("Mon-Fri 9am-6pm".to_string()),
                race: Some("White".to_string()),
                gender: Some("Female".to_string()),
                cultural_specialties: vec!["LGBTQ+ Affirming".to_string()],
                date_updated: "2025-09-15".to_string(),
            },
            MentalHealthProvider {
                id: "2".to_string(),
                first_name: Some("Dr. Marcus".to_string()),
                last_name: Some("Williams".to_string()),
                clinic_name: "South Side Community Mental Health".to_string(),
                street_address: "456 S State St".to_string(),
                suite: None,
                city: "Chicago".to_string(),
                state: "IL".to_string(),
                zip: "60605".to_string(),
                phone: "(773) 555-0202".to_string(),
                email: Some("contact@sscmh.org".to_string()),
                website: Some("https://sscmh.org".to_string()),
                specialty: vec!["Trauma & PTSD".to_string(), "Depression".to_string(), "Cultural Issues".to_string()],
                insurance_accepted: vec!["Medicaid".to_string(), "Medicare".to_string(), "Cigna".to_string()],
                languages: vec!["English".to_string()],
                age_groups: vec!["adult".to_string(), "adolescent".to_string()],
                credentials: vec!["LCSW".to_string(), "Licensed Clinical Social Worker".to_string()],
                telehealth_available: true,
                sliding_scale: true,
                crisis_services: true,
                availability_hours: Some("Mon-Sat 8am-8pm".to_string()),
                race: Some("Black".to_string()),
                gender: Some("Male".to_string()),
                cultural_specialties: vec!["African American Community".to_string(), "Urban Trauma".to_string()],
                date_updated: "2025-09-15".to_string(),
            },
            MentalHealthProvider {
                id: "3".to_string(),
                first_name: Some("Dr. Maria".to_string()),
                last_name: Some("Rodriguez".to_string()),
                clinic_name: "Bilingual Mental Health Services".to_string(),
                street_address: "789 W 26th St".to_string(),
                suite: Some("Floor 3".to_string()),
                city: "Chicago".to_string(),
                state: "IL".to_string(),
                zip: "60608".to_string(),
                phone: "(312) 555-0303".to_string(),
                email: Some("info@bmhs.org".to_string()),
                website: None,
                specialty: vec!["Family Therapy".to_string(), "Couples Therapy".to_string(), "Anxiety Disorders".to_string()],
                insurance_accepted: vec!["Blue Cross Blue Shield".to_string(), "UnitedHealthcare".to_string(), "Humana".to_string()],
                languages: vec!["Spanish".to_string(), "English".to_string()],
                age_groups: vec!["adult".to_string(), "child".to_string(), "adolescent".to_string()],
                credentials: vec!["LMFT".to_string(), "Licensed Marriage and Family Therapist".to_string()],
                telehealth_available: false,
                sliding_scale: true,
                crisis_services: false,
                availability_hours: Some("Tue-Thu 10am-7pm, Sat 9am-3pm".to_string()),
                race: Some("Hispanic/Latino".to_string()),
                gender: Some("Female".to_string()),
                cultural_specialties: vec!["Latino/Hispanic Community".to_string(), "Immigration Issues".to_string()],
                date_updated: "2025-09-15".to_string(),
            },
            MentalHealthProvider {
                id: "4".to_string(),
                first_name: Some("Dr. James".to_string()),
                last_name: Some("Chen".to_string()),
                clinic_name: "Cook County Crisis Center".to_string(),
                street_address: "321 N Clark St".to_string(),
                suite: Some("Emergency Services".to_string()),
                city: "Chicago".to_string(),
                state: "IL".to_string(),
                zip: "60654".to_string(),
                phone: "(312) 555-0404".to_string(),
                email: Some("crisis@cookcounty.org".to_string()),
                website: Some("https://cookcounty.org/crisis".to_string()),
                specialty: vec!["Crisis Intervention".to_string(), "Emergency Psychiatry".to_string(), "Suicidal Ideation".to_string()],
                insurance_accepted: vec!["All Insurance Accepted".to_string(), "Medicaid".to_string(), "Uninsured".to_string()],
                languages: vec!["English".to_string(), "Mandarin".to_string(), "Cantonese".to_string()],
                age_groups: vec!["adult".to_string(), "adolescent".to_string()],
                credentials: vec!["MD".to_string(), "Psychiatrist".to_string(), "Board Certified".to_string()],
                telehealth_available: true,
                sliding_scale: true,
                crisis_services: true,
                availability_hours: Some("24/7 Emergency Services".to_string()),
                race: Some("Asian".to_string()),
                gender: Some("Male".to_string()),
                cultural_specialties: vec!["Asian American Community".to_string(), "Crisis Intervention".to_string()],
                date_updated: "2025-09-15".to_string(),
            },
            MentalHealthProvider {
                id: "5".to_string(),
                first_name: Some("Dr. Jennifer".to_string()),
                last_name: Some("Thompson".to_string()),
                clinic_name: "North Side Therapy Group".to_string(),
                street_address: "654 N Broadway".to_string(),
                suite: Some("Suite 12A".to_string()),
                city: "Chicago".to_string(),
                state: "IL".to_string(),
                zip: "60660".to_string(),
                phone: "(773) 555-0505".to_string(),
                email: Some("therapy@nstg.com".to_string()),
                website: Some("https://nstg.com".to_string()),
                specialty: vec!["ADHD".to_string(), "Eating Disorders".to_string(), "Anxiety Disorders".to_string()],
                insurance_accepted: vec!["Aetna".to_string(), "Cigna".to_string(), "Blue Cross Blue Shield".to_string()],
                languages: vec!["English".to_string()],
                age_groups: vec!["child".to_string(), "adolescent".to_string(), "adult".to_string()],
                credentials: vec!["PhD".to_string(), "Licensed Clinical Psychologist".to_string()],
                telehealth_available: true,
                sliding_scale: false,
                crisis_services: false,
                availability_hours: Some("Mon-Fri 8am-5pm".to_string()),
                race: Some("White".to_string()),
                gender: Some("Female".to_string()),
                cultural_specialties: vec!["LGBTQ+ Youth".to_string(), "Neurodiversity Affirming".to_string()],
                date_updated: "2025-09-15".to_string(),
            },
        ]
    }

    pub async fn find_matches_from_assessment(&self, assessment_result: &AssessmentResult, limit: usize) -> Vec<ProviderMatch> {
        info!("🔍 Finding provider matches based on assessment results");

        // Create search criteria from assessment results
        let mut criteria = SearchCriteria {
            query: Some(format!("Assessment-based search for {:?} (severity: {:?})", 
                assessment_result.assessment_type, 
                assessment_result.score.severity_level)),
            specialties: assessment_result.suggested_specialties.clone(),
            insurance: None,
            language: None,
            age_group: None,
            location: None,
            zipcode: None,
            telehealth_required: false,
            sliding_scale_required: false,
            crisis_support_needed: matches!(assessment_result.urgency_level, UrgencyLevel::Emergency),
            gender: None,
            race: None,
        };

        // Adjust criteria based on urgency level
        match assessment_result.urgency_level {
            UrgencyLevel::Emergency => {
                criteria.crisis_support_needed = true;
                criteria.specialties.push("Crisis Intervention".to_string());
            },
            UrgencyLevel::Urgent => {
                criteria.specialties.push("Immediate Care".to_string());
            },
            _ => {}
        }

        // Find matches with enhanced scoring for assessment-based searches
        let mut matches: Vec<ProviderMatch> = self.providers
            .iter()
            .map(|provider| {
                let mut match_score = provider.matches_criteria(&criteria);
                let distance_score = provider.distance_score(criteria.location.as_deref());
                
                // Boost score for providers with relevant specialties
                for specialty in &assessment_result.suggested_specialties {
                    if provider.specialty.iter().any(|s| s.to_lowercase().contains(&specialty.to_lowercase())) {
                        match_score += 0.2;
                    }
                }

                // Boost score for crisis services if needed
                if matches!(assessment_result.urgency_level, UrgencyLevel::Emergency) && provider.crisis_services {
                    match_score += 0.3;
                }

                let overall_score = (match_score * 0.8) + (distance_score * 0.2);
                let match_reasons = self.generate_assessment_match_reasons(provider, assessment_result);

                ProviderMatch {
                    provider: provider.clone(),
                    match_score,
                    distance_score,
                    overall_score,
                    distance_miles: None, // Assessment matches don't include distance calculation
                    match_reasons,
                }
            })
            .filter(|pm| pm.overall_score > 0.1) // Lower threshold for assessment-based matches
            .collect();

        // Sort by overall score (highest first)
        matches.sort_by(|a, b| b.overall_score.partial_cmp(&a.overall_score).unwrap());
        matches.truncate(limit);

        info!("✅ Found {} assessment-based provider matches", matches.len());
        matches
    }

    fn generate_assessment_match_reasons(&self, provider: &MentalHealthProvider, assessment_result: &AssessmentResult) -> Vec<String> {
        let mut reasons = Vec::new();

        // Check for specialty matches
        for specialty in &assessment_result.suggested_specialties {
            if provider.specialty.iter().any(|s| s.to_lowercase().contains(&specialty.to_lowercase())) {
                reasons.push(format!("Specializes in {}", specialty));
            }
        }

        // Check urgency-related features
        match assessment_result.urgency_level {
            UrgencyLevel::Emergency => {
                if provider.crisis_services {
                    reasons.push("Provides crisis services".to_string());
                }
            },
            UrgencyLevel::Urgent => {
                if provider.telehealth_available {
                    reasons.push("Offers telehealth for quick access".to_string());
                }
            },
            _ => {}
        }

        // Check for accessibility features
        if provider.sliding_scale {
            reasons.push("Offers sliding scale fees".to_string());
        }

        if provider.telehealth_available {
            reasons.push("Telehealth available".to_string());
        }

        reasons
    }
}
