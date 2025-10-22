use crate::models::MentalHealthProvider;
use reqwest::Client;
use log::{info, debug};
use anyhow::Result;
use regex::Regex;
use scraper::{Html, Selector};
use std::time::Duration;

#[derive(Clone)]
pub struct DataEnrichmentService {
    client: Client,
}

impl DataEnrichmentService {
    pub fn new() -> Self {
        let client = Client::builder()
            .user_agent("Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0.0.0 Safari/537.36")
            .timeout(Duration::from_secs(30))
            .build()
            .unwrap_or_default();

        Self { client }
    }

    pub async fn enrich_providers(&self, providers: &mut Vec<MentalHealthProvider>) -> Result<()> {
        info!("Starting provider data enrichment with {} providers", providers.len());

        let mut enriched_count = 0;

        for provider in providers.iter_mut() {
            debug!("Processing provider: {}", provider.clinic_name);
            
            // Check known data first
            if let Some((known_phone, known_website)) = self.get_known_provider_info(&provider.clinic_name) {
                if provider.phone.is_empty() {
                    provider.phone = known_phone;
                    debug!("Added known phone for {}", provider.clinic_name);
                }
                if provider.website.is_none() {
                    provider.website = known_website;
                    debug!("Added known website for {}", provider.clinic_name);
                }
                enriched_count += 1;
            }

            // Web search if still missing info
            if provider.phone.is_empty() || provider.website.is_none() {
                match self.search_for_contact_info(provider).await {
                    Ok((phone, website)) => {
                        if provider.phone.is_empty() && !phone.is_empty() {
                            provider.phone = phone;
                            debug!("Found phone via search for {}", provider.clinic_name);
                        }
                        if provider.website.is_none() && website.is_some() {
                            provider.website = website;
                            debug!("Found website via search for {}", provider.clinic_name);
                        }
                        enriched_count += 1;
                    }
                    Err(e) => {
                        debug!("Search failed for {}: {}", provider.clinic_name, e);
                    }
                }
                
                tokio::time::sleep(Duration::from_millis(2000)).await;
            }
        }

        info!("Enrichment complete. Enhanced {} out of {} providers", enriched_count, providers.len());
        Ok(())
    }

    fn get_known_provider_info(&self, clinic_name: &str) -> Option<(String, Option<String>)> {
        let clinic_lower = clinic_name.to_lowercase();
        
        if clinic_lower.contains("chicago department of public health") || clinic_lower.contains("cdph") {
            return Some(("(312) 747-9884".to_string(), Some("https://www.chicago.gov/city/en/depts/cdph/provdrs/behavioral_health.html".to_string())));
        }
        
        if clinic_lower.contains("northwestern medicine") || clinic_lower.contains("northwestern") {
            return Some(("(312) 926-2000".to_string(), Some("https://www.nm.org/conditions-and-care-areas/psychiatry-behavioral-sciences".to_string())));
        }
        
        if clinic_lower.contains("rush university") || clinic_lower.contains("rush medical") {
            return Some(("(312) 942-5000".to_string(), Some("https://www.rush.edu/services/psychiatry-behavioral-sciences".to_string())));
        }
        
        if clinic_lower.contains("university of chicago medicine") || clinic_lower.contains("uchicago") {
            return Some(("(773) 702-1000".to_string(), Some("https://www.uchicagomedicine.org/conditions-services/psychiatry-behavioral-health".to_string())));
        }
        
        if clinic_lower.contains("howard brown health") || clinic_lower.contains("howard brown") {
            return Some(("(773) 388-1600".to_string(), Some("https://howardbrown.org/service/mental-health-services/".to_string())));
        }
        
        if clinic_lower.contains("thresholds") {
            return Some(("(773) 728-5900".to_string(), Some("https://www.thresholds.org/".to_string())));
        }
        
        if clinic_lower.contains("nami chicago") || clinic_lower.contains("nami") {
            return Some(("(312) 563-0445".to_string(), Some("https://namichicago.org/".to_string())));
        }
        
        if clinic_lower.contains("metropolitan family services") || clinic_lower.contains("metrofamily") {
            return Some(("(312) 986-4000".to_string(), Some("https://www.metrofamily.org/services/mental-health/".to_string())));
        }
        
        if clinic_lower.contains("cook county health") || clinic_lower.contains("cookcounty") {
            return Some(("(312) 864-0200".to_string(), Some("https://cookcountyhealth.org/".to_string())));
        }
        
        if clinic_lower.contains("heartland health centers") || clinic_lower.contains("heartland") {
            return Some(("(773) 771-3500".to_string(), Some("https://www.heartlandhealth.org/".to_string())));
        }
        
        None
    }

    async fn search_for_contact_info(&self, provider: &MentalHealthProvider) -> Result<(String, Option<String>)> {
        let search_queries = vec![
            format!("\"{}\" chicago phone contact", provider.clinic_name),
            format!("{} chicago mental health contact", provider.clinic_name),
        ];

        for query in search_queries {
            debug!("Searching: {}", query);
            
            match self.perform_search(&query).await {
                Ok(html) => {
                    let phone = self.extract_chicago_phone(&html);
                    let website = self.extract_website(&html);
                    
                    if !phone.is_empty() || website.is_some() {
                        return Ok((phone, website));
                    }
                }
                Err(e) => {
                    debug!("Search failed: {}", e);
                }
            }
            
            tokio::time::sleep(Duration::from_millis(1500)).await;
        }

        Ok((String::new(), None))
    }

    async fn perform_search(&self, query: &str) -> Result<String> {
        let search_url = format!("https://www.google.com/search?q={}", urlencoding::encode(query));
        
        let response = self.client
            .get(&search_url)
            .header("Accept", "text/html,application/xhtml+xml,application/xml;q=0.9,*/*;q=0.8")
            .header("Accept-Language", "en-US,en;q=0.5")
            .send()
            .await?;

        if !response.status().is_success() {
            return Err(anyhow::anyhow!("Search failed with status: {}", response.status()));
        }

        Ok(response.text().await?)
    }

    fn extract_chicago_phone(&self, html: &str) -> String {
        let phone_patterns = vec![
            Regex::new(r"\((\d{3})\)\s*(\d{3})-(\d{4})").unwrap(),
            Regex::new(r"(\d{3})-(\d{3})-(\d{4})").unwrap(),
            Regex::new(r"(\d{3})\.(\d{3})\.(\d{4})").unwrap(),
            Regex::new(r"(\d{3})\s+(\d{3})\s+(\d{4})").unwrap(),
        ];

        for pattern in phone_patterns {
            for capture in pattern.captures_iter(html) {
                let phone_text = capture.get(0).unwrap().as_str();
                let digits: String = phone_text.chars().filter(|c| c.is_ascii_digit()).collect();
                
                if digits.len() >= 10 {
                    let area_code = &digits[0..3];
                    if ["312", "773", "872", "464", "708", "847"].contains(&area_code) {
                        let formatted = self.format_phone(&digits);
                        debug!("Found Chicago phone: {}", formatted);
                        return formatted;
                    }
                }
            }
        }
        
        String::new()
    }

    fn extract_website(&self, html: &str) -> Option<String> {
        let document = Html::parse_document(html);
        
        if let Ok(cite_selector) = Selector::parse("cite") {
            for element in document.select(&cite_selector) {
                let cite_text = element.inner_html();
                if let Some(url) = self.extract_url_from_text(&cite_text) {
                    if self.is_valid_website(&url) {
                        let formatted_url = if url.starts_with("http") { 
                            url 
                        } else { 
                            format!("https://{}", url) 
                        };
                        debug!("Found website: {}", formatted_url);
                        return Some(formatted_url);
                    }
                }
            }
        }
        
        let url_pattern = Regex::new(r"https?://[a-zA-Z0-9.-]+\.[a-zA-Z]{2,}(?:/[^\s<>]*)?").unwrap();
        for url_match in url_pattern.find_iter(html) {
            let url = url_match.as_str();
            if self.is_valid_website(url) {
                debug!("Found website from regex: {}", url);
                return Some(url.to_string());
            }
        }
        
        None
    }

    fn extract_url_from_text(&self, text: &str) -> Option<String> {
        let url_pattern = Regex::new(r"https?://[a-zA-Z0-9.-]+\.[a-zA-Z]{2,}(?:/[^\s<>]*)?").unwrap();
        if let Some(url_match) = url_pattern.find(text) {
            return Some(url_match.as_str().to_string());
        }
        
        let www_pattern = Regex::new(r"www\.[a-zA-Z0-9.-]+\.[a-zA-Z]{2,}(?:/[^\s<>]*)?").unwrap();
        if let Some(url_match) = www_pattern.find(text) {
            return Some(url_match.as_str().to_string());
        }
        
        None
    }

    fn is_valid_website(&self, url: &str) -> bool {
        let url_lower = url.to_lowercase();
        
        let blocked_domains = ["google", "youtube", "facebook", "twitter", "instagram", "linkedin", "yelp"];
        for blocked in blocked_domains {
            if url_lower.contains(blocked) {
                return false;
            }
        }
        
        let good_indicators = ["health", "mental", "therapy", "psychology", "medical", "clinic", "center", "hospital"];
        for indicator in good_indicators {
            if url_lower.contains(indicator) {
                return true;
            }
        }
        
        if url_lower.contains(".org") || url_lower.contains(".edu") || url_lower.contains(".gov") {
            return true;
        }
        
        let healthcare_systems = ["northwestern", "rush", "uchicago", "advocatehealth", "loyola", "cookcounty", "thresholds", "howardbrown", "metrofamily"];
        for system in healthcare_systems {
            if url_lower.contains(system) {
                return true;
            }
        }
        
        false
    }

    fn format_phone(&self, digits: &str) -> String {
        if digits.len() >= 10 {
            let area = &digits[0..3];
            let exchange = &digits[3..6];
            let number = &digits[6..10];
            format!("({}) {}-{}", area, exchange, number)
        } else {
            digits.to_string()
        }
    }
}