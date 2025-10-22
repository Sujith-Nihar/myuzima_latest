use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MentalHealthProvider {
    pub id: String,
    pub first_name: Option<String>,
    pub last_name: Option<String>,
    pub clinic_name: String,
    pub street_address: String,
    pub suite: Option<String>,
    pub city: String,
    pub state: String,
    pub zip: String,
    pub phone: String,
    pub email: Option<String>,
    pub website: Option<String>,
    pub specialty: Vec<String>,
    pub insurance_accepted: Vec<String>,
    pub languages: Vec<String>,
    pub age_groups: Vec<String>, // pediatric, adolescent, adult, senior
    pub credentials: Vec<String>,
    pub telehealth_available: bool,
    pub sliding_scale: bool,
    pub crisis_services: bool,
    pub availability_hours: Option<String>,
    pub race: Option<String>,
    pub gender: Option<String>,
    pub cultural_specialties: Vec<String>,
    pub date_updated: String,
}

impl MentalHealthProvider {
    pub fn matches_criteria(&self, criteria: &SearchCriteria) -> f64 {
        let mut score = 0.0;
        let mut max_score = 0.0;

        // Specialty matching (40% weight)
        if !criteria.specialties.is_empty() {
            max_score += 0.4;
            let specialty_match = self.specialty.iter()
                .any(|s| criteria.specialties.iter()
                    .any(|c| s.to_lowercase().contains(&c.to_lowercase())));
            if specialty_match {
                score += 0.4;
            }
        }

        // Insurance matching (20% weight)
        if let Some(ref insurance) = criteria.insurance {
            max_score += 0.2;
            let insurance_match = self.insurance_accepted.iter()
                .any(|i| i.to_lowercase().contains(&insurance.to_lowercase()));
            if insurance_match {
                score += 0.2;
            }
        }

        // Language matching (15% weight)
        if let Some(ref language) = criteria.language {
            max_score += 0.15;
            let language_match = self.languages.iter()
                .any(|l| l.to_lowercase().contains(&language.to_lowercase()));
            if language_match {
                score += 0.15;
            }
        }

        // Age group matching (10% weight)
        if let Some(ref age_group) = criteria.age_group {
            max_score += 0.1;
            let age_match = self.age_groups.iter()
                .any(|a| a.to_lowercase().contains(&age_group.to_lowercase()));
            if age_match {
                score += 0.1;
            }
        }

        // Gender matching (10% weight)
        if let Some(ref gender) = criteria.gender {
            max_score += 0.1;
            if let Some(ref provider_gender) = self.gender {
                if provider_gender.to_lowercase().contains(&gender.to_lowercase()) {
                    score += 0.1;
                }
            }
        }

        // Race matching (10% weight)
        if let Some(ref race) = criteria.race {
            max_score += 0.1;
            if let Some(ref provider_race) = self.race {
                if provider_race.to_lowercase().contains(&race.to_lowercase()) {
                    score += 0.1;
                }
            }
        }

        // Service options (15% weight)
        if criteria.telehealth_required {
            max_score += 0.075;
            if self.telehealth_available {
                score += 0.075;
            }
        }

        if criteria.sliding_scale_required {
            max_score += 0.075;
            if self.sliding_scale {
                score += 0.075;
            }
        }

        if max_score > 0.0 {
            score / max_score
        } else {
            0.5 // Default score if no criteria specified
        }
    }

    pub fn distance_score(&self, user_location: Option<&str>) -> f64 {
        // Simple zip code proximity scoring
        // In real implementation, would use actual geographic distance
        match user_location {
            Some(location) => {
                if self.zip == location || self.city.to_lowercase().contains(&location.to_lowercase()) {
                    1.0
                } else {
                    0.7 // Default for same city/area
                }
            }
            None => 0.8 // Default score
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchCriteria {
    pub query: Option<String>,
    pub specialties: Vec<String>,
    pub insurance: Option<String>,
    pub language: Option<String>,
    pub age_group: Option<String>,
    pub location: Option<String>,
    pub zipcode: Option<String>, // New field for precise location matching
    pub telehealth_required: bool,
    pub sliding_scale_required: bool,
    pub crisis_support_needed: bool,
    pub gender: Option<String>,
    pub race: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProviderMatch {
    pub provider: MentalHealthProvider,
    pub match_score: f64,
    pub distance_score: f64,
    pub overall_score: f64,
    pub distance_miles: Option<f64>, // Actual distance in miles
    pub match_reasons: Vec<String>,
}

impl ProviderMatch {
    pub fn new(provider: MentalHealthProvider, criteria: &SearchCriteria) -> Self {
        let match_score = provider.matches_criteria(criteria);
        let distance_score = provider.distance_score(criteria.location.as_deref());
        
        // Calculate actual distance if zipcode is provided
        let distance_miles = if let Some(ref user_zip) = criteria.zipcode {
            crate::utils::distance::distance_between_zipcodes(user_zip, &provider.zip)
        } else {
            None
        };
        
        // Adjust distance score based on actual distance if available
        let final_distance_score = if let Some(miles) = distance_miles {
            crate::utils::distance::distance_to_score(miles)
        } else {
            distance_score
        };
        
        let overall_score = (match_score * 0.7) + (final_distance_score * 0.3);
        let match_reasons = Self::calculate_match_reasons(&provider, criteria);

        Self {
            provider,
            match_score,
            distance_score: final_distance_score,
            overall_score,
            distance_miles,
            match_reasons,
        }
    }

    fn calculate_match_reasons(provider: &MentalHealthProvider, criteria: &SearchCriteria) -> Vec<String> {
        let mut reasons = Vec::new();

        // Check specialty matches
        for specialty in &criteria.specialties {
            if provider.specialty.iter().any(|s| s.to_lowercase().contains(&specialty.to_lowercase())) {
                reasons.push(format!("Specializes in {}", specialty));
            }
        }

        // Check service options
        if criteria.telehealth_required && provider.telehealth_available {
            reasons.push("Offers telehealth services".to_string());
        }

        if criteria.sliding_scale_required && provider.sliding_scale {
            reasons.push("Offers sliding scale fees".to_string());
        }

        if criteria.crisis_support_needed && provider.crisis_services {
            reasons.push("Provides crisis intervention".to_string());
        }

        // Check insurance
        if let Some(ref insurance) = criteria.insurance {
            if provider.insurance_accepted.iter().any(|i| i.to_lowercase().contains(&insurance.to_lowercase())) {
                reasons.push(format!("Accepts {} insurance", insurance));
            }
        }

        // Check language
        if let Some(ref language) = criteria.language {
            if provider.languages.iter().any(|l| l.to_lowercase().contains(&language.to_lowercase())) {
                reasons.push(format!("Speaks {}", language));
            }
        }

        // Check gender
        if let Some(ref gender) = criteria.gender {
            if let Some(ref provider_gender) = provider.gender {
                if provider_gender.to_lowercase().contains(&gender.to_lowercase()) {
                    reasons.push(format!("Gender identity: {}", provider_gender));
                }
            }
        }

        // Check race
        if let Some(ref race) = criteria.race {
            if let Some(ref provider_race) = provider.race {
                if provider_race.to_lowercase().contains(&race.to_lowercase()) {
                    reasons.push(format!("Race: {}", provider_race));
                }
            }
        }

        reasons
    }
}
