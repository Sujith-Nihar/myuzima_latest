use crate::models::health_desert::*;
use anyhow::Result;
use log::{info, warn};
use std::collections::HashMap;

/// Service for managing health desert detection and special population resources
pub struct HealthDesertService {
    deserts: Vec<HealthDesert>,
    special_populations: HashMap<String, SpecialPopulation>,
    user_locations: HashMap<String, UserLocation>,
}

impl HealthDesertService {
    pub fn new() -> Self {
        let mut service = Self {
            deserts: Vec::new(),
            special_populations: HashMap::new(),
            user_locations: HashMap::new(),
        };
        
        // Initialize with sample data
        service.load_sample_deserts();
        service.load_special_populations();
        
        service
    }

    /// Check if a user's location is in a health desert
    pub async fn check_health_desert(&mut self, zip_code: &str, city: &str, state: &str) -> Result<UserLocation> {
        info!("🏜️ Checking health desert status for {} {} {}", zip_code, city, state);
        
        // Check if we already have this location cached
        let cache_key = format!("{}-{}-{}", zip_code, city, state);
        if let Some(cached) = self.user_locations.get(&cache_key) {
            if cached.last_checked > chrono::Utc::now() - chrono::Duration::hours(24) {
                return Ok(cached.clone());
            }
        }

        // Check against known health deserts
        let mut is_in_desert = false;
        let mut desert_info = None;

        for desert in &self.deserts {
            if desert.zip_codes.contains(&zip_code.to_string()) ||
               (desert.county.to_lowercase().contains(&city.to_lowercase()) && 
                desert.state.to_lowercase() == state.to_lowercase()) {
                is_in_desert = true;
                desert_info = Some(desert.clone());
                break;
            }
        }

        let user_location = UserLocation {
            zip_code: zip_code.to_string(),
            city: city.to_string(),
            state: state.to_string(),
            coordinates: None, // Would be populated with geocoding service
            is_in_desert,
            desert_info,
            last_checked: chrono::Utc::now(),
        };

        // Cache the result
        self.user_locations.insert(cache_key, user_location.clone());

        if is_in_desert {
            warn!("⚠️ User location {} {} {} is in a health desert", zip_code, city, state);
        }

        Ok(user_location)
    }

    /// Get special population resources
    pub fn get_special_population_resources(&self, population_type: &str) -> Option<&SpecialPopulation> {
        self.special_populations.get(population_type)
    }

    /// Get all special populations
    pub fn get_all_special_populations(&self) -> Vec<SpecialPopulation> {
        self.special_populations.values().cloned().collect()
    }

    /// Get university resources for students/parents
    pub fn get_university_resources(&self, for_students: bool, for_parents: bool) -> Vec<UniversityResource> {
        let mut resources = Vec::new();
        
        for population in self.special_populations.values() {
            for resource in &population.university_resources {
                if (for_students && resource.student_specific) || 
                   (for_parents && resource.parent_specific) ||
                   (!for_students && !for_parents) {
                    resources.push(resource.clone());
                }
            }
        }
        
        resources
    }

    /// Load sample health desert data (in production, this would come from HRSA API)
    fn load_sample_deserts(&mut self) {
        self.deserts = vec![
            HealthDesert {
                id: "chicago-south-side".to_string(),
                name: "South Side Chicago Mental Health Shortage".to_string(),
                state: "IL".to_string(),
                county: "Cook".to_string(),
                zip_codes: vec![
                    "60619".to_string(), "60620".to_string(), "60621".to_string(),
                    "60628".to_string(), "60629".to_string(), "60636".to_string(),
                    "60637".to_string(), "60643".to_string(), "60649".to_string(),
                ],
                shortage_type: ShortageType::MentalHealth,
                designation_type: DesignationType::Geographic,
                population: Some(450000),
                shortage_score: Some(0.85),
                last_updated: chrono::Utc::now(),
                coordinates: Some(Coordinates {
                    latitude: 41.8781,
                    longitude: -87.6298,
                }),
            },
            HealthDesert {
                id: "west-side-chicago".to_string(),
                name: "West Side Chicago Primary Care Shortage".to_string(),
                state: "IL".to_string(),
                county: "Cook".to_string(),
                zip_codes: vec![
                    "60612".to_string(), "60622".to_string(), "60623".to_string(),
                    "60624".to_string(), "60639".to_string(), "60644".to_string(),
                    "60647".to_string(), "60651".to_string(),
                ],
                shortage_type: ShortageType::PrimaryCare,
                designation_type: DesignationType::Geographic,
                population: Some(320000),
                shortage_score: Some(0.72),
                last_updated: chrono::Utc::now(),
                coordinates: Some(Coordinates {
                    latitude: 41.8781,
                    longitude: -87.6962,
                }),
            },
            HealthDesert {
                id: "suburban-cook".to_string(),
                name: "Suburban Cook County Mental Health Shortage".to_string(),
                state: "IL".to_string(),
                county: "Cook".to_string(),
                zip_codes: vec![
                    "60402".to_string(), "60409".to_string(), "60411".to_string(),
                    "60419".to_string(), "60425".to_string(), "60426".to_string(),
                    "60428".to_string(), "60429".to_string(), "60430".to_string(),
                ],
                shortage_type: ShortageType::MentalHealth,
                designation_type: DesignationType::Geographic,
                population: Some(180000),
                shortage_score: Some(0.68),
                last_updated: chrono::Utc::now(),
                coordinates: Some(Coordinates {
                    latitude: 41.8781,
                    longitude: -87.6298,
                }),
            },
        ];

        info!("✅ Loaded {} health desert areas", self.deserts.len());
    }

    /// Load special population resources
    fn load_special_populations(&mut self) {
        // LGBTQ+ Resources
        self.special_populations.insert("lgbtq".to_string(), SpecialPopulation {
            id: "lgbtq".to_string(),
            name: "LGBTQ+ Community".to_string(),
            description: "Resources and support for LGBTQ+ individuals".to_string(),
            resources: vec![
                SpecialPopulationResource {
                    id: "howard-brown".to_string(),
                    name: "Howard Brown Health".to_string(),
                    description: "Comprehensive LGBTQ+ healthcare including mental health services".to_string(),
                    contact_info: ContactInfo {
                        phone: Some("773-388-1600".to_string()),
                        email: Some("info@howardbrown.org".to_string()),
                        website: Some("https://howardbrown.org".to_string()),
                        address: Some("4025 N Sheridan Rd, Chicago, IL 60613".to_string()),
                    },
                    services: vec![
                        "Mental Health Counseling".to_string(),
                        "HIV/AIDS Services".to_string(),
                        "Primary Care".to_string(),
                        "Transgender Health".to_string(),
                        "Youth Services".to_string(),
                    ],
                    eligibility: vec!["LGBTQ+ individuals".to_string(), "All ages".to_string()],
                    hours: Some("Mon-Fri 8am-8pm, Sat 9am-5pm".to_string()),
                },
                SpecialPopulationResource {
                    id: "center-on-halsted".to_string(),
                    name: "Center on Halsted".to_string(),
                    description: "Community center providing mental health and support services".to_string(),
                    contact_info: ContactInfo {
                        phone: Some("773-472-6469".to_string()),
                        email: Some("info@centeronhalsted.org".to_string()),
                        website: Some("https://centeronhalsted.org".to_string()),
                        address: Some("3656 N Halsted St, Chicago, IL 60613".to_string()),
                    },
                    services: vec![
                        "Mental Health Counseling".to_string(),
                        "Support Groups".to_string(),
                        "Youth Programs".to_string(),
                        "Senior Services".to_string(),
                        "Community Events".to_string(),
                    ],
                    eligibility: vec!["LGBTQ+ individuals".to_string(), "All ages".to_string()],
                    hours: Some("Mon-Fri 8am-10pm, Sat-Sun 9am-9pm".to_string()),
                },
            ],
            crisis_contacts: vec![
                CrisisContact {
                    name: "LGBT National Hotline".to_string(),
                    phone: "1-888-843-4564".to_string(),
                    text: Some("Text START to 678678".to_string()),
                    website: Some("https://www.glbthotline.org".to_string()),
                    description: "24/7 crisis support for LGBTQ+ individuals".to_string(),
                    available_24_7: true,
                },
                CrisisContact {
                    name: "Trans Lifeline".to_string(),
                    phone: "877-565-8860".to_string(),
                    text: None,
                    website: Some("https://www.translifeline.org".to_string()),
                    description: "Crisis support specifically for transgender individuals".to_string(),
                    available_24_7: true,
                },
            ],
            university_resources: vec![
                UniversityResource {
                    id: "uic-lgbtq".to_string(),
                    university_name: "University of Illinois Chicago".to_string(),
                    resource_name: "LGBTQ Resource Center".to_string(),
                    description: "Support services and counseling for LGBTQ+ students".to_string(),
                    contact_info: ContactInfo {
                        phone: Some("312-413-8619".to_string()),
                        email: Some("lgbtq@uic.edu".to_string()),
                        website: Some("https://lgbtq.uic.edu".to_string()),
                        address: Some("1200 W Harrison St, Chicago, IL 60607".to_string()),
                    },
                    services: vec![
                        "Counseling Services".to_string(),
                        "Support Groups".to_string(),
                        "Advocacy".to_string(),
                        "Educational Programs".to_string(),
                    ],
                    student_specific: true,
                    parent_specific: false,
                },
            ],
        });

        // Veterans Resources
        self.special_populations.insert("veterans".to_string(), SpecialPopulation {
            id: "veterans".to_string(),
            name: "Veterans".to_string(),
            description: "Resources and support for military veterans".to_string(),
            resources: vec![
                SpecialPopulationResource {
                    id: "va-chicago".to_string(),
                    name: "Jesse Brown VA Medical Center".to_string(),
                    description: "Comprehensive healthcare including mental health services for veterans".to_string(),
                    contact_info: ContactInfo {
                        phone: Some("312-569-8387".to_string()),
                        email: None,
                        website: Some("https://www.va.gov/chicago-health-care".to_string()),
                        address: Some("820 S Damen Ave, Chicago, IL 60612".to_string()),
                    },
                    services: vec![
                        "Mental Health Services".to_string(),
                        "PTSD Treatment".to_string(),
                        "Substance Abuse Treatment".to_string(),
                        "Primary Care".to_string(),
                        "Crisis Intervention".to_string(),
                    ],
                    eligibility: vec!["Veterans".to_string(), "Active duty".to_string()],
                    hours: Some("24/7 Emergency Services".to_string()),
                },
            ],
            crisis_contacts: vec![
                CrisisContact {
                    name: "Veterans Crisis Line".to_string(),
                    phone: "1-800-273-8255".to_string(),
                    text: Some("Text 838255".to_string()),
                    website: Some("https://www.veteranscrisisline.net".to_string()),
                    description: "24/7 crisis support for veterans and their families".to_string(),
                    available_24_7: true,
                },
            ],
            university_resources: vec![],
        });

        // Homeless/Housing Insecure Resources
        self.special_populations.insert("homeless".to_string(), SpecialPopulation {
            id: "homeless".to_string(),
            name: "People Experiencing Homelessness".to_string(),
            description: "Resources for individuals experiencing homelessness or housing insecurity".to_string(),
            resources: vec![
                SpecialPopulationResource {
                    id: "thresholds".to_string(),
                    name: "Thresholds".to_string(),
                    description: "Mental health services with housing support".to_string(),
                    contact_info: ContactInfo {
                        phone: Some("773-728-5900".to_string()),
                        email: Some("info@thresholds.org".to_string()),
                        website: Some("https://www.thresholds.org".to_string()),
                        address: Some("2001 N Clybourn Ave, Chicago, IL 60614".to_string()),
                    },
                    services: vec![
                        "Mental Health Treatment".to_string(),
                        "Housing Support".to_string(),
                        "Employment Services".to_string(),
                        "Crisis Intervention".to_string(),
                        "Case Management".to_string(),
                    ],
                    eligibility: vec!["Adults with mental illness".to_string()],
                    hours: Some("Mon-Fri 8am-5pm".to_string()),
                },
            ],
            crisis_contacts: vec![
                CrisisContact {
                    name: "Chicago Homeless Outreach".to_string(),
                    phone: "311".to_string(),
                    text: None,
                    website: Some("https://www.chicago.gov/city/en/depts/fss/supp_info/homeless_services.html".to_string()),
                    description: "City services for people experiencing homelessness".to_string(),
                    available_24_7: true,
                },
            ],
            university_resources: vec![],
        });

        // Student Parents Resources
        self.special_populations.insert("student_parents".to_string(), SpecialPopulation {
            id: "student_parents".to_string(),
            name: "Student Parents".to_string(),
            description: "Resources for students who are also parents".to_string(),
            resources: vec![],
            crisis_contacts: vec![],
            university_resources: vec![
                UniversityResource {
                    id: "uic-childcare".to_string(),
                    university_name: "University of Illinois Chicago".to_string(),
                    resource_name: "Child Care Center".to_string(),
                    description: "Affordable childcare services for student parents".to_string(),
                    contact_info: ContactInfo {
                        phone: Some("312-996-2070".to_string()),
                        email: Some("childcare@uic.edu".to_string()),
                        website: Some("https://childcare.uic.edu".to_string()),
                        address: Some("1200 W Harrison St, Chicago, IL 60607".to_string()),
                    },
                    services: vec![
                        "Childcare Services".to_string(),
                        "Parent Support Groups".to_string(),
                        "Financial Assistance".to_string(),
                        "Academic Support".to_string(),
                    ],
                    student_specific: true,
                    parent_specific: true,
                },
                UniversityResource {
                    id: "depaul-family".to_string(),
                    university_name: "DePaul University".to_string(),
                    resource_name: "Family Support Services".to_string(),
                    description: "Comprehensive support for student families".to_string(),
                    contact_info: ContactInfo {
                        phone: Some("773-325-4000".to_string()),
                        email: Some("familysupport@depaul.edu".to_string()),
                        website: Some("https://offices.depaul.edu/student-life/Pages/family-support.aspx".to_string()),
                        address: Some("1 E Jackson Blvd, Chicago, IL 60604".to_string()),
                    },
                    services: vec![
                        "Family Counseling".to_string(),
                        "Childcare Referrals".to_string(),
                        "Financial Aid Counseling".to_string(),
                        "Housing Assistance".to_string(),
                    ],
                    student_specific: true,
                    parent_specific: true,
                },
            ],
        });

        info!("✅ Loaded {} special population resource categories", self.special_populations.len());
    }

    /// Get health desert notification message
    pub fn get_desert_notification(&self, user_location: &UserLocation) -> Option<String> {
        if user_location.is_in_desert {
            if let Some(ref desert) = user_location.desert_info {
                Some(format!(
                    "⚠️ You are located in a Health Professional Shortage Area (HPSA). \
                    {} has been designated as a {} shortage area. \
                    We'll prioritize providers with telehealth options and crisis services for you.",
                    desert.name,
                    match desert.shortage_type {
                        ShortageType::PrimaryCare => "primary care",
                        ShortageType::MentalHealth => "mental health",
                        ShortageType::Dental => "dental",
                        ShortageType::All => "healthcare",
                    }
                ))
            } else {
                Some("⚠️ You are located in a Health Professional Shortage Area. We'll help you find the best available resources.".to_string())
            }
        } else {
            None
        }
    }
}
