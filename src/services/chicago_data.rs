use crate::models::MentalHealthProvider;
use crate::services::DataEnrichmentService;
use sqlx::{SqlitePool, Row};
use std::collections::HashMap;
use log::{info, error, warn, debug};
use anyhow::Result;
use reqwest;
use serde_json;
use std::fs;
use scraper::{Html, Selector};
use regex::Regex;
use std::time::Duration;

#[derive(Clone)]
pub struct ChicagoDataService {
    pool: Option<SqlitePool>,
}

impl ChicagoDataService {
    pub fn new() -> Self {
        Self { pool: None }
    }

    pub async fn initialize(&mut self, database_url: Option<&str>) -> Result<()> {
        info!("🔗 Connecting to Chicago provider database");
        
        // Use SQLite database file, create if it doesn't exist in a dedicated directory
        let db_dir = std::env::current_dir()?.join("database");
        fs::create_dir_all(&db_dir)?;
        let db_path = db_dir.join("mental_health.db");

        let db_url = database_url.map(ToString::to_string).unwrap_or_else(|| format!("sqlite:{}?mode=rwc", db_path.to_str().unwrap()));
        
        debug!("Connecting to database at: {}", db_url);
        let pool = SqlitePool::connect(&db_url).await?;
        
        // Test the connection with a simple query first
        sqlx::query("SELECT 1").fetch_one(&pool).await?;
        info!("✅ Database connection established");
        
        // Optional full resync: controlled via RESYNC_ON_START env ("1"/"true")
        let resync = std::env::var("RESYNC_ON_START").unwrap_or_default();
        if resync == "1" || resync.to_lowercase() == "true" {
            info!("🗑️ RESYNC_ON_START enabled: dropping existing provider table for fresh sync...");
            sqlx::query("DROP TABLE IF EXISTS mental_health_providers")
                .execute(&pool)
                .await?;
        }

        // Re-create schema and populate with data
        self.create_schema_if_needed(&pool).await?;
        info!("📥 Populating with Chicago data...");
        self.populate_with_chicago_data(&pool).await?;
        
        self.pool = Some(pool);
        Ok(())
    }

    pub async fn get_all_providers(&self) -> Vec<MentalHealthProvider> {
        if let Some(ref pool) = self.pool {
            match self.fetch_providers_from_db(pool).await {
                Ok(providers) => providers,
                Err(e) => {
                    error!("❌ Failed to fetch providers from database: {}", e);
                    self.get_fallback_providers()
                }
            }
        } else {
            warn!("⚠️ Database not initialized, using fallback providers");
            self.get_fallback_providers()
        }
    }

    async fn fetch_providers_from_db(&self, pool: &SqlitePool) -> Result<Vec<MentalHealthProvider>> {
        let rows = sqlx::query(
            r#"
            SELECT 
                id, first_name, last_name, clinic_name, street_address, suite,
                city, state, zip, phone, email, website, specialty, insurance_accepted,
                languages, age_groups, credentials, telehealth_available, sliding_scale,
                crisis_services, availability_hours, race, gender, cultural_specialties,
                date_updated
            FROM mental_health_providers
            ORDER BY clinic_name
            "#
        )
        .fetch_all(pool)
        .await?;

        let mut providers = Vec::new();

        for row in rows {
            let specialty_json: Option<String> = row.get("specialty");
            let specialty: Vec<String> = specialty_json.and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default();
            
            let insurance_json: Option<String> = row.get("insurance_accepted");
            let insurance_accepted: Vec<String> = insurance_json.and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default();
            
            let languages_json: Option<String> = row.get("languages");
            let languages: Vec<String> = languages_json.and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default();
            
            let age_groups_json: Option<String> = row.get("age_groups");
            let age_groups: Vec<String> = age_groups_json.and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default();
            
            let credentials_json: Option<String> = row.get("credentials");
            let credentials: Vec<String> = credentials_json.and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default();
            
            let cultural_specialties_json: Option<String> = row.get("cultural_specialties");
            let cultural_specialties: Vec<String> = cultural_specialties_json.and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default();

            let provider = MentalHealthProvider {
                id: row.get("id"),
                first_name: row.get("first_name"),
                last_name: row.get("last_name"),
                clinic_name: row.get("clinic_name"),
                street_address: row.get("street_address"),
                suite: row.get("suite"),
                city: row.get("city"),
                state: row.get("state"),
                zip: row.get("zip"),
                phone: row.get("phone"),
                email: row.get("email"),
                website: row.get("website"),
                specialty,
                insurance_accepted,
                languages,
                age_groups,
                credentials,
                telehealth_available: row.get("telehealth_available"),
                sliding_scale: row.get("sliding_scale"),
                crisis_services: row.get("crisis_services"),
                availability_hours: row.get("availability_hours"),
                race: row.get("race"),
                gender: row.get("gender"),
                cultural_specialties,
                date_updated: row.get("date_updated"),
            };
            providers.push(provider);
        }

        info!("✅ Loaded {} providers from database", providers.len());
        Ok(providers)
    }

    pub async fn search_providers(&self, filters: &HashMap<String, String>) -> Vec<MentalHealthProvider> {
        if let Some(ref pool) = self.pool {
            match self.search_providers_db(pool, filters).await {
                Ok(providers) => providers,
                Err(e) => {
                    error!("❌ Database search failed: {}", e);
                    self.get_fallback_providers()
                }
            }
        } else {
            self.get_fallback_providers()
        }
    }

    async fn search_providers_db(&self, pool: &SqlitePool, filters: &HashMap<String, String>) -> Result<Vec<MentalHealthProvider>> {
        let mut query = String::from(
            r#"
            SELECT 
                id, first_name, last_name, clinic_name, street_address, suite,
                city, state, zip, phone, email, website, specialty, insurance_accepted,
                languages, age_groups, credentials, telehealth_available, sliding_scale,
                crisis_services, availability_hours, race, gender, cultural_specialties,
                date_updated
            FROM mental_health_providers
            WHERE (city = 'Chicago' OR city = 'CHICAGO')
            "#
        );

        let mut conditions = Vec::new();
        
        // Add search conditions based on filters
        if let Some(specialty) = filters.get("specialty") {
            conditions.push(format!("'{}' = ANY(specialty)", specialty));
        }
        
        if let Some(insurance) = filters.get("insurance") {
            conditions.push(format!("'{}' = ANY(insurance_accepted)", insurance));
        }
        
        if let Some(language) = filters.get("language") {
            conditions.push(format!("'{}' = ANY(languages)", language));
        }
        
        if let Some(zip) = filters.get("zip") {
            conditions.push(format!("zip = '{}'", zip));
        }
        
        if filters.get("telehealth").map(|v| v == "true").unwrap_or(false) {
            conditions.push("telehealth_available = true".to_string());
        }
        
        if filters.get("sliding_scale").map(|v| v == "true").unwrap_or(false) {
            conditions.push("sliding_scale = true".to_string());
        }
        
        if filters.get("crisis_services").map(|v| v == "true").unwrap_or(false) {
            conditions.push("crisis_services = true".to_string());
        }

        if !conditions.is_empty() {
            query.push_str(" AND ");
            query.push_str(&conditions.join(" AND "));
        }

        query.push_str(" ORDER BY clinic_name LIMIT 50");

        let rows = sqlx::query(&query).fetch_all(pool).await?;
        
        let mut providers = Vec::new();
        for row in rows {
            let specialty_json: Option<String> = row.get("specialty");
            let specialty: Vec<String> = specialty_json.and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default();
            
            let insurance_json: Option<String> = row.get("insurance_accepted");
            let insurance_accepted: Vec<String> = insurance_json.and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default();
            
            let languages_json: Option<String> = row.get("languages");
            let languages: Vec<String> = languages_json.and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default();
            
            let age_groups_json: Option<String> = row.get("age_groups");
            let age_groups: Vec<String> = age_groups_json.and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default();
            
            let credentials_json: Option<String> = row.get("credentials");
            let credentials: Vec<String> = credentials_json.and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default();
            
            let cultural_specialties_json: Option<String> = row.get("cultural_specialties");
            let cultural_specialties: Vec<String> = cultural_specialties_json.and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default();
            
            let provider = MentalHealthProvider {
                id: row.get("id"),
                first_name: row.get("first_name"),
                last_name: row.get("last_name"),
                clinic_name: row.get("clinic_name"),
                street_address: row.get("street_address"),
                suite: row.get("suite"),
                city: row.get("city"),
                state: row.get("state"),
                zip: row.get("zip"),
                phone: row.get("phone"),
                email: row.get("email"),
                website: row.get("website"),
                specialty,
                insurance_accepted,
                languages,
                age_groups,
                credentials,
                telehealth_available: row.get("telehealth_available"),
                sliding_scale: row.get("sliding_scale"),
                crisis_services: row.get("crisis_services"),
                availability_hours: row.get("availability_hours"),
                race: row.get("race"),
                gender: row.get("gender"),
                cultural_specialties,
                date_updated: row.get("date_updated"),
            };
            providers.push(provider);
        }

        Ok(providers)
    }

    pub async fn get_provider_stats(&self) -> HashMap<String, u32> {
        if let Some(ref pool) = self.pool {
            match self.calculate_stats(pool).await {
                Ok(stats) => stats,
                Err(e) => {
                    error!("❌ Failed to calculate provider stats: {}", e);
                    HashMap::new()
                }
            }
        } else {
            HashMap::new()
        }
    }

    async fn calculate_stats(&self, pool: &SqlitePool) -> Result<HashMap<String, u32>> {
        let mut stats = HashMap::new();

        // Total providers
        let total: (i64,) = sqlx::query_as("SELECT COUNT(*) FROM mental_health_providers WHERE city = 'Chicago' OR city = 'CHICAGO'")
            .fetch_one(pool)
            .await?;
        stats.insert("total_providers".to_string(), total.0 as u32);

        // Telehealth providers
        let telehealth: (i64,) = sqlx::query_as("SELECT COUNT(*) FROM mental_health_providers WHERE telehealth_available = true AND (city = 'Chicago' OR city = 'CHICAGO')")
            .fetch_one(pool)
            .await?;
        stats.insert("telehealth_providers".to_string(), telehealth.0 as u32);

        // Sliding scale providers
        let sliding_scale: (i64,) = sqlx::query_as("SELECT COUNT(*) FROM mental_health_providers WHERE sliding_scale = true AND (city = 'Chicago' OR city = 'CHICAGO')")
            .fetch_one(pool)
            .await?;
        stats.insert("sliding_scale_providers".to_string(), sliding_scale.0 as u32);

        // Crisis services providers
        let crisis: (i64,) = sqlx::query_as("SELECT COUNT(*) FROM mental_health_providers WHERE crisis_services = true AND (city = 'Chicago' OR city = 'CHICAGO')")
            .fetch_one(pool)
            .await?;
        stats.insert("crisis_providers".to_string(), crisis.0 as u32);

        Ok(stats)
    }

    pub async fn sync_from_api(&self) -> Result<u32> {
        info!("🔄 Syncing provider data from Chicago API");
        
        // This would trigger the Python scraper
        let output = std::process::Command::new("python3")
            .arg("scripts/chicago_data_scraper.py")
            .current_dir(".")
            .output()?;

        if output.status.success() {
            let stdout = String::from_utf8_lossy(&output.stdout);
            info!("✅ Sync completed: {}", stdout);
            
            // Parse the number of providers from output
            // This is a simple implementation - you could make it more robust
            if let Some(ref pool) = self.pool {
                let total: (i64,) = sqlx::query_as("SELECT COUNT(*) FROM mental_health_providers WHERE city = 'Chicago' OR city = 'CHICAGO'")
                    .fetch_one(pool)
                    .await?;
                Ok(total.0 as u32)
            } else {
                Ok(0)
            }
                } else {
            let stderr = String::from_utf8_lossy(&output.stderr);
            error!("❌ Sync failed: {}", stderr);
            Err(anyhow::anyhow!("Sync process failed: {}", stderr))
        }
    }

    fn get_fallback_providers(&self) -> Vec<MentalHealthProvider> {
        info!("🔄 Using fallback sample providers");
        
        vec![
            MentalHealthProvider {
                id: "fallback_1".to_string(),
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
                id: "fallback_2".to_string(),
                first_name: Some("Dr. Marcus".to_string()),
                last_name: Some("Williams".to_string()),
                clinic_name: "Cook County Crisis Center".to_string(),
                street_address: "321 N Clark St".to_string(),
                suite: Some("Emergency Services".to_string()),
                city: "Chicago".to_string(),
                state: "IL".to_string(),
                zip: "60654".to_string(),
                phone: "(312) 555-0404".to_string(),
                email: Some("crisis@cookcounty.org".to_string()),
                website: Some("https://cookcounty.org/crisis".to_string()),
                specialty: vec!["Crisis Intervention".to_string(), "Emergency Psychiatry".to_string()],
                insurance_accepted: vec!["All Insurance Accepted".to_string(), "Medicaid".to_string(), "Uninsured".to_string()],
                languages: vec!["English".to_string(), "Spanish".to_string()],
                age_groups: vec!["adult".to_string(), "adolescent".to_string()],
                credentials: vec!["MD".to_string(), "Psychiatrist".to_string()],
                telehealth_available: true,
                sliding_scale: true,
                crisis_services: true,
                availability_hours: Some("24/7 Emergency Services".to_string()),
                race: Some("Black".to_string()),
                gender: Some("Male".to_string()),
                cultural_specialties: vec!["African American Community".to_string(), "Crisis Intervention".to_string()],
                date_updated: "2025-09-15".to_string(),
            }
        ]
    }

    pub async fn health_check(&self) -> bool {
        if let Some(ref pool) = self.pool {
            sqlx::query("SELECT 1")
                .fetch_one(pool)
                .await
                .is_ok()
        } else {
            false
        }
    }

    /// Manual enrichment endpoint - enrich existing providers with phone numbers and Zocdoc data
    pub async fn enrich_existing_data(&self) -> Result<u32> {
        info!("🔍 Starting manual enrichment of existing provider data...");

        if let Some(ref pool) = self.pool {
            // Get all current providers
            let mut providers = self.fetch_providers_from_db(pool).await?;

            // Run enrichment
            let enrichment_service = DataEnrichmentService::new();
            enrichment_service.enrich_providers(&mut providers).await?;

            // Update the database
            for provider in &providers {
                self.update_provider_in_db(pool, provider).await?;
            }

            info!("✅ Manual enrichment completed for {} providers", providers.len());
            Ok(providers.len() as u32)
        } else {
            Err(anyhow::anyhow!("Database not initialized"))
        }
    }

    /// Update a single provider in the database
    async fn update_provider_in_db(&self, pool: &SqlitePool, provider: &MentalHealthProvider) -> Result<()> {
        let specialty_json = serde_json::to_string(&provider.specialty).unwrap_or_default();
        let insurance_json = serde_json::to_string(&provider.insurance_accepted).unwrap_or_default();
        let languages_json = serde_json::to_string(&provider.languages).unwrap_or_default();
        let age_groups_json = serde_json::to_string(&provider.age_groups).unwrap_or_default();
        let credentials_json = serde_json::to_string(&provider.credentials).unwrap_or_default();
        let cultural_specialties_json = serde_json::to_string(&provider.cultural_specialties).unwrap_or_default();

        sqlx::query(r#"
            UPDATE mental_health_providers SET 
                first_name = $2, last_name = $3, clinic_name = $4, street_address = $5, suite = $6,
                city = $7, state = $8, zip = $9, phone = $10, email = $11, website = $12, 
                specialty = $13, insurance_accepted = $14, languages = $15, age_groups = $16,
                credentials = $17, telehealth_available = $18, sliding_scale = $19,
                crisis_services = $20, availability_hours = $21, race = $22, gender = $23, 
                cultural_specialties = $24, date_updated = $25, updated_at = CURRENT_TIMESTAMP
            WHERE id = $1
        "#)
        .bind(&provider.id)
        .bind(&provider.first_name)
        .bind(&provider.last_name)
        .bind(&provider.clinic_name)
        .bind(&provider.street_address)
        .bind(&provider.suite)
        .bind(&provider.city)
        .bind(&provider.state)
        .bind(&provider.zip)
        .bind(&provider.phone)
        .bind(&provider.email)
        .bind(&provider.website)
        .bind(&specialty_json)
        .bind(&insurance_json)
        .bind(&languages_json)
        .bind(&age_groups_json)
        .bind(&credentials_json)
        .bind(provider.telehealth_available)
        .bind(provider.sliding_scale)
        .bind(provider.crisis_services)
        .bind(&provider.availability_hours)
        .bind(&provider.race)
        .bind(&provider.gender)
        .bind(&cultural_specialties_json)
        .bind(&provider.date_updated)
        .execute(pool)
        .await?;

        Ok(())
    }

    async fn create_schema_if_needed(&self, pool: &SqlitePool) -> Result<()> {
        let schema_sql = r#"
        CREATE TABLE IF NOT EXISTS mental_health_providers (
            id TEXT PRIMARY KEY,
            first_name TEXT,
            last_name TEXT,
            clinic_name TEXT NOT NULL,
            street_address TEXT,
            suite TEXT,
            city TEXT,
            state TEXT,
            zip TEXT,
            phone TEXT,
            email TEXT,
            website TEXT,
            specialty TEXT, -- JSON array as string
            insurance_accepted TEXT, -- JSON array as string
            languages TEXT, -- JSON array as string
            age_groups TEXT, -- JSON array as string
            credentials TEXT, -- JSON array as string
            telehealth_available BOOLEAN DEFAULT FALSE,
            sliding_scale BOOLEAN DEFAULT FALSE,
            crisis_services BOOLEAN DEFAULT FALSE,
            availability_hours TEXT,
            race TEXT,
            gender TEXT,
            cultural_specialties TEXT, -- JSON array as string
            date_updated TEXT,
            created_at DATETIME DEFAULT CURRENT_TIMESTAMP,
            updated_at DATETIME DEFAULT CURRENT_TIMESTAMP
        );

        CREATE INDEX IF NOT EXISTS idx_providers_city ON mental_health_providers(city);
        CREATE INDEX IF NOT EXISTS idx_providers_zip ON mental_health_providers(zip);
        "#;

        sqlx::query(schema_sql).execute(pool).await?;
        info!("✅ Database schema created/verified");
        Ok(())
    }

    async fn populate_with_chicago_data(&self, pool: &SqlitePool) -> Result<()> {
        info!("🌐 Fetching Chicago mental health provider data...");
        
        // Chicago Socrata API endpoints for mental health data
        let datasets = vec![
            "kcki-hnch", // Mental Health Clinics (replaces bmsk-6vg8)
            // Note: 2294-6w3s dataset no longer exists (404 error)
            // Will use fallback sample data if kcki-hnch fails
        ];

        let mut all_providers = Vec::new();
        let client = reqwest::Client::new();

        for dataset_id in datasets {
            debug!("Fetching dataset: {}", dataset_id);
            match self.fetch_chicago_dataset(&client, dataset_id).await {
                Ok(providers) => {
                    info!("✅ Fetched {} providers from dataset {}", providers.len(), dataset_id);
                    all_providers.extend(providers);
                }
                Err(e) => {
                    warn!("⚠️ Failed to fetch dataset {}: {}", dataset_id, e);
                }
            }
        }

        // Load verified supplemental providers from local JSON (if present)
        let supplemental_path = std::env::var("SUPPLEMENTAL_PROVIDERS_JSON")
            .unwrap_or_else(|_| "data/chicago_supplemental_providers.json".to_string());
        match self.load_supplemental_providers_from_path(&supplemental_path) {
            Ok(mut supplemental) => {
                if !supplemental.is_empty() {
                    info!("🧩 Loaded {} supplemental verified providers from {}", supplemental.len(), supplemental_path);
                    all_providers.append(&mut supplemental);
                } else {
                    debug!("Supplemental providers file {} was empty", supplemental_path);
                }
            }
            Err(e) => {
                debug!("No supplemental providers loaded from {}: {}", supplemental_path, e);
            }
        }

        if all_providers.is_empty() {
            warn!("⚠️ No providers fetched from Chicago API, using expanded sample data");
            all_providers = self.get_expanded_sample_providers();
        }

        // Remove duplicates
        let mut unique_providers = self.deduplicate_providers(all_providers);
        debug!("Deduplicated providers. Found {} unique providers.", unique_providers.len());

        if !unique_providers.is_empty() {
            debug!("Sample unique provider: {:?}", unique_providers[0]);
        }

        // NOTE: Phone enrichment from web directories is now done in background to avoid blocking startup

        // 🚀 Optional enrichment on start
        let enrich = std::env::var("ENRICH_ON_START").unwrap_or_default();
        if enrich == "1" || enrich.to_lowercase() == "true" {
            info!("🔍 ENRICH_ON_START enabled: running enrichment before insert...");
            let enrichment_service = DataEnrichmentService::new();
            if let Err(e) = enrichment_service.enrich_providers(&mut unique_providers).await {
                warn!("⚠️ Data enrichment encountered some issues: {}", e);
            }
        } else {
            info!("⏭️ Skipping enrichment on start (set ENRICH_ON_START=1 to enable)");
        }

        self.insert_providers(pool, &unique_providers).await?;

        info!("✅ Populated database with {} enriched Chicago providers", unique_providers.len());
        Ok(())
    }

    fn load_supplemental_providers_from_path(&self, path: &str) -> Result<Vec<MentalHealthProvider>> {
        let mut resolved = std::path::PathBuf::from(path);
        if !resolved.exists() {
            if let Ok(cwd) = std::env::current_dir() {
                let candidate = cwd.join(path);
                if candidate.exists() {
                    resolved = candidate;
                }
            }
        }

        if !resolved.exists() {
            anyhow::bail!("Supplemental providers file not found: {}", path);
        }

        let text = fs::read_to_string(&resolved)?;
        let json_val: serde_json::Value = serde_json::from_str(&text)?;
        let mut providers = Vec::new();
        if let serde_json::Value::Array(items) = json_val {
            for item in items {
                if let Some(provider) = self.transform_supplemental_record(&item) {
                    providers.push(provider);
                }
            }
        } else {
            anyhow::bail!("Supplemental providers file is not a JSON array: {}", resolved.display());
        }
        Ok(providers)
    }

    fn transform_supplemental_record(&self, record: &serde_json::Value) -> Option<MentalHealthProvider> {
        // Required fields
        let clinic_name = record.get("name")?.as_str()?.trim().to_string();
        let address = record.get("address")?.as_str().unwrap_or("").trim().to_string();
        if clinic_name.is_empty() || address.is_empty() {
            return None;
        }

        // Street portion (before first comma)
        let street_address = address.split(',').next().unwrap_or("").trim().to_string();

        // City, state, zip from address, with fallbacks
        let mut city = "Chicago".to_string();
        let mut state = "IL".to_string();
        let mut zip = record.get("zip").and_then(|v| v.as_str()).unwrap_or("").to_string();

        if let Ok(re) = Regex::new(r",\s*([^,]+),\s*([A-Z]{2})\s*(\d{5})") {
            if let Some(caps) = re.captures(&address) {
                city = caps.get(1).map(|m| m.as_str().trim().to_string()).unwrap_or(city);
                state = caps.get(2).map(|m| m.as_str().trim().to_string()).unwrap_or(state);
                zip = caps.get(3).map(|m| m.as_str().trim().to_string()).unwrap_or(zip);
            }
        }

        // Phone formatting
        let phone_raw = record.get("phone").and_then(|v| v.as_str()).unwrap_or("");
        let digits: String = phone_raw.chars().filter(|c| c.is_ascii_digit()).collect();
        let phone = if digits.len() >= 10 { Self::format_phone(&digits) } else { phone_raw.to_string() };

        // Languages
        let languages: Vec<String> = record.get("languages")
            .and_then(|v| v.as_array())
            .map(|arr| arr.iter().filter_map(|x| x.as_str().map(|s| s.to_string())).collect())
            .unwrap_or_else(|| vec!["English".to_string()]);

        // Payment -> insurance_accepted + sliding_scale flag (fallbacks)
        let payment: Vec<String> = record.get("payment")
            .and_then(|v| v.as_array())
            .map(|arr| arr.iter().filter_map(|x| x.as_str().map(|s| s.to_string())).collect())
            .unwrap_or_default();
        let sliding_scale_flag = payment.iter().any(|p| p.to_lowercase().contains("sliding")) || payment.iter().any(|p| p.to_lowercase().contains("free"));

        // Prefer explicit insurance array if present
        let insurance_explicit: Vec<String> = record.get("insurance")
            .and_then(|v| v.as_array())
            .map(|arr| arr.iter().filter_map(|x| x.as_str().map(|s| s.to_string())).collect())
            .unwrap_or_default();
        let insurance_accepted = if !insurance_explicit.is_empty() { insurance_explicit } else { payment.clone() };

        // Services -> specialty and crisis_services (prefer explicit specialty array if present)
        let specialty_explicit: Vec<String> = record.get("specialty")
            .and_then(|v| v.as_array())
            .map(|arr| arr.iter().filter_map(|x| x.as_str().map(|s| s.to_string())).collect())
            .unwrap_or_default();
        let specialty: Vec<String> = if !specialty_explicit.is_empty() {
            specialty_explicit
        } else {
            record.get("services")
                .and_then(|v| v.as_array())
                .map(|arr| arr.iter().filter_map(|x| x.as_str().map(|s| s.to_string())).collect())
                .unwrap_or_else(|| vec!["General Mental Health".to_string()])
        };
        let crisis_services = specialty.iter().any(|s| s.to_lowercase().contains("crisis"));

        // Telehealth
        let telehealth_available = record.get("telehealth").and_then(|v| v.as_bool()).unwrap_or(false);

        // Hours
        let availability_hours = record.get("hours").and_then(|v| v.as_str()).map(|s| s.to_string());

        // Ages served -> age_groups
        let ages_served = record.get("ages_served").and_then(|v| v.as_str()).unwrap_or("").to_lowercase();
        let mut age_groups: Vec<String> = Vec::new();
        if ages_served.contains("all ages") {
            age_groups = vec!["child".to_string(), "adolescent".to_string(), "adult".to_string()];
        } else {
            if ages_served.contains("child") || ages_served.contains("children") || ages_served.contains("pediatric") {
                age_groups.push("child".to_string());
            }
            if ages_served.contains("youth") || ages_served.contains("teen") || ages_served.contains("adolescent") {
                age_groups.push("adolescent".to_string());
            }
            if ages_served.contains("adult") || ages_served.is_empty() {
                age_groups.push("adult".to_string());
            }
        }
        age_groups.sort();
        age_groups.dedup();

        // Build provider
        let id_slug = format!(
            "supp_{}_{}",
            clinic_name
                .chars()
                .filter(|c| c.is_ascii_alphanumeric() || *c == ' ')
                .collect::<String>()
                .trim()
                .replace(' ', "_")
                .to_lowercase(),
            zip
        );

        // Gender / Race from arrays (optional)
        let gender_opt = record.get("provider_gender")
            .and_then(|v| v.as_array())
            .map(|arr| {
                let list: Vec<String> = arr.iter().filter_map(|x| x.as_str().map(|s| s.to_string())).collect();
                let list_lower: Vec<String> = list.iter().map(|s| s.to_lowercase()).collect();
                if list.is_empty() || list_lower.iter().any(|s| s == "any") {
                    None
                } else {
                    Some(list.join(", "))
                }
            })
            .flatten();

        let race_opt = record.get("provider_race_ethnicity")
            .and_then(|v| v.as_array())
            .map(|arr| arr.iter().filter_map(|x| x.as_str().map(|s| s.to_string())).collect::<Vec<String>>().join(", "));

        // Sliding scale: prefer explicit boolean if present, else inferred from payment
        let sliding_scale = record.get("sliding_scale_fees").and_then(|v| v.as_bool()).unwrap_or(sliding_scale_flag);

        Some(MentalHealthProvider {
            id: id_slug,
            first_name: None,
            last_name: None,
            clinic_name,
            street_address,
            suite: None,
            city,
            state,
            zip,
            phone,
            email: None,
            website: None,
            specialty,
            insurance_accepted,
            languages,
            age_groups,
            credentials: Vec::new(),
            telehealth_available,
            sliding_scale,
            crisis_services,
            availability_hours,
            race: race_opt,
            gender: gender_opt,
            cultural_specialties: Vec::new(),
            date_updated: chrono::Utc::now().format("%Y-%m-%d").to_string(),
        })
    }

    async fn fetch_chicago_dataset(&self, client: &reqwest::Client, dataset_id: &str) -> Result<Vec<MentalHealthProvider>> {
        let url = format!("https://data.cityofchicago.org/resource/{}.json?$limit=1000", dataset_id);
        debug!("Fetching from URL: {}", url);
        
        let response = client
            .get(&url)
            .header("User-Agent", "Mental-Health-Finder/1.0")
            .send()
            .await?;

        if !response.status().is_success() {
            let status = response.status();
            let body = response.text().await.unwrap_or_else(|_| "Could not read error body".to_string());
            error!("API request to dataset {} failed with status: {}. Body: {}", dataset_id, status, body);
            return Err(anyhow::anyhow!("API request failed with status: {}", status));
        }

        let raw_data_text = response.text().await?;
        info!("--- RAW API RESPONSE from dataset {} (first 1000 chars) ---", dataset_id);
        info!("{}", &raw_data_text[..std::cmp::min(1000, raw_data_text.len())]);
        info!("--- END RAW API RESPONSE ---");

        let raw_data: Vec<serde_json::Value> = serde_json::from_str(&raw_data_text)?;
        debug!("Received {} records from dataset {}", raw_data.len(), dataset_id);
        let mut providers = Vec::new();

        for record in raw_data {
            if let Some(provider) = self.transform_chicago_record(&record, dataset_id) {
                providers.push(provider);
            }
        }

        Ok(providers)
    }

    fn transform_chicago_record(&self, record: &serde_json::Value, dataset_id: &str) -> Option<MentalHealthProvider> {
        debug!("Transforming record: {}", record);
        // Extract basic information from Chicago data
        let clinic_name = record.get("site_name") // Updated field name
            .or_else(|| record.get("facility_name"))
            .or_else(|| record.get("clinic_name"))
            .or_else(|| record.get("name"))
            .and_then(|v| v.as_str())?
            .trim()
            .to_string();

        let address = record.get("address_1") // Updated field name
            .or_else(|| record.get("address"))
            .or_else(|| record.get("street_address"))
            .or_else(|| record.get("location_address"))
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .trim()
            .to_string();

        let phone = record.get("phone_number") // Updated field name
            .or_else(|| record.get("phone"))
            .or_else(|| record.get("telephone"))
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .trim()
            .to_string();

        if clinic_name.is_empty() || (address.is_empty() && phone.is_empty()) {
            return None;
        }

        // Generate unique ID from clinic name and address
        let provider_id = format!("chicago_{}_{}", dataset_id, 
            format!("{}{}", clinic_name, address).chars().take(20).collect::<String>().replace(" ", "_").to_lowercase());

        // Extract and map services to specialties
        let services_text = record.get("service") // Updated field name
            .or_else(|| record.get("services"))
            .or_else(|| record.get("service_type"))
            .or_else(|| record.get("programs"))
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_lowercase();

        let specialty = self.map_services_to_specialties(&services_text);
        let languages = self.infer_languages_from_record(record);
        let insurance = self.infer_insurance_from_record(record);

        let provider = MentalHealthProvider {
            id: provider_id,
            first_name: None,
            last_name: None,
            clinic_name,
            street_address: address,
            suite: None,
            city: "Chicago".to_string(),
            state: "IL".to_string(),
            zip: record.get("zip")
                .or_else(|| record.get("zip_code"))
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string(),
            phone,
            email: record.get("email")
                .or_else(|| record.get("email_address"))
                .and_then(|v| v.as_str())
                .map(|s| s.to_string()),
            website: record.get("website")
                .or_else(|| record.get("web_site"))
                .and_then(|v| v.as_str())
                .map(|s| s.to_string()),
            specialty,
            insurance_accepted: insurance,
            languages,
            age_groups: vec!["adult".to_string()], // Default
            credentials: vec![],
            telehealth_available: services_text.contains("telehealth") || services_text.contains("virtual"),
            sliding_scale: services_text.contains("sliding") || services_text.contains("affordable"),
            crisis_services: services_text.contains("crisis") || services_text.contains("emergency") || services_text.contains("24/7"),
            availability_hours: record.get("hours")
                .or_else(|| record.get("hours_of_operation"))
                .and_then(|v| v.as_str())
                .map(|s| s.to_string()),
            race: None,
            gender: None,
            cultural_specialties: self.infer_cultural_specialties(&services_text),
            date_updated: chrono::Utc::now().format("%Y-%m-%d").to_string(),
        };
        debug!("Transformed to provider: {:?}", provider);
        Some(provider)
    }

    // ===== Free, no-key scraping of official directories to collect phone numbers/websites =====
    async fn scrape_known_directories(&self) -> Result<HashMap<String, (String, Option<String>)>> {
        let mut result: HashMap<String, (String, Option<String>)> = HashMap::new();

        let urls = vec![
            // Chicago Department of Public Health – Mental Health Centers
            "https://www.chicago.gov/city/en/depts/cdph/supp_info/behavioral-health/mental_health_centers.html",
            // Cook County Health – Behavioral Health / Mental Health
            "https://cookcountyhealth.org/services/mental-health-substance-abuse/",
            // Cook County Sheriff's Office – Mental Health Crisis Intervention (provider list)
            "https://www.cookcountysheriffil.gov/evictions/social-services/mental-health-crisis-intervention/",
            // Illinois DHS – Cook County Mental Health Providers (landing – often links to detail pages)
            "https://www.dhs.state.il.us/page.aspx?county=Cook&module=12&officetype=6",
        ];

        let client = reqwest::Client::builder()
            .timeout(Duration::from_secs(12))
            .build()?;
        for url in urls {
            match client
                .get(url)
                .header("User-Agent", "Mental-Health-Finder/1.0 (+https://myuzima.org)")
                .send()
                .await
            {
                Ok(resp) => {
                    if resp.status().is_success() {
                        if let Ok(html) = resp.text().await {
                            let map = Self::extract_contacts_from_html(&html);
                            // Merge
                            for (name, (phone, website)) in map {
                                // Prefer first-seen; if not present, insert
                                result.entry(name).or_insert((phone, website));
                            }
                        }
                    } else {
                        debug!("Directory URL returned status {}: {}", resp.status(), url);
                    }
                }
                Err(e) => debug!("Failed to fetch directory URL {}: {}", url, e),
            }
        }

        info!("📞 Scraped {} contact entries from official directories", result.len());
        Ok(result)
    }

    fn extract_contacts_from_html(html: &str) -> HashMap<String, (String, Option<String>)> {
        let mut contacts = HashMap::new();

        // Parse DOM and harvest visible text lines and links
        let document = Html::parse_document(html);
        let selectors = vec![
            Selector::parse("h1").unwrap(),
            Selector::parse("h2").unwrap(),
            Selector::parse("h3").unwrap(),
            Selector::parse("h4").unwrap(),
            Selector::parse("p").unwrap(),
            Selector::parse("li").unwrap(),
            Selector::parse("a").unwrap(),
            Selector::parse("div").unwrap(),
        ];

        let mut lines: Vec<String> = Vec::new();
        let mut links: Vec<String> = Vec::new();

        for sel in selectors.into_iter() {
            for el in document.select(&sel) {
                let text = el.text().collect::<Vec<_>>().join(" ").trim().to_string();
                if !text.is_empty() {
                    lines.push(text);
                }
                if let Some(href) = el.value().attr("href") {
                    if href.starts_with("http") {
                        links.push(href.to_string());
                    }
                }
            }
        }

        let phone_regexes = vec![
            Regex::new(r"\(\d{3}\)\s*\d{3}[-\.]?\d{4}").unwrap(),
            Regex::new(r"\b\d{3}[-\.]\d{3}[-\.]\d{4}\b").unwrap(),
            Regex::new(r"\b\d{3}\s+\d{3}\s+\d{4}\b").unwrap(),
            Regex::new(r"\b\d{10}\b").unwrap(),
        ];

        // Try to pair clinic names with nearby phone lines
        for (idx, line) in lines.iter().enumerate() {
            // Find phone in this line
            let mut phone_found: Option<String> = None;
            for re in &phone_regexes {
                if let Some(m) = re.find(line) {
                    let digits: String = m.as_str().chars().filter(|c| c.is_ascii_digit()).collect();
                    if digits.len() >= 10 {
                        let formatted = Self::format_phone(&digits);
                        phone_found = Some(formatted);
                        break;
                    }
                }
            }

            if let Some(phone) = phone_found {
                // Look backwards for a likely clinic/facility name within previous few lines
                let mut name: Option<String> = None;
                for back in (idx.saturating_sub(5))..=idx {
                    let candidate = lines.get(back).cloned().unwrap_or_default();
                    if Self::looks_like_clinic_name(&candidate) {
                        name = Some(candidate);
                        break;
                    }
                }

                if let Some(mut clinic_name) = name {
                    clinic_name = Self::normalize_space(&clinic_name);
                    let website = links.iter().find(|l| Self::is_likely_health_site(l)).cloned();
                    contacts.entry(clinic_name).or_insert((phone, website));
                }
            }
        }

        contacts
    }

    fn looks_like_clinic_name(text: &str) -> bool {
        let lower = text.to_lowercase();
        let keywords = [
            "health", "mental", "behavioral", "clinic", "center", "medicine", "hospital", "counsel", "psychi", "therapy",
        ];
        let has_kw = keywords.iter().any(|k| lower.contains(k));
        has_kw && text.len() >= 6 && text.len() <= 120
    }

    fn is_likely_health_site(url: &str) -> bool {
        let lower = url.to_lowercase();
        let good = ["health", "mental", "therapy", "psych", "clinic", "hospital", "center", ".org", ".edu", ".gov"];
        good.iter().any(|g| lower.contains(g))
    }

    fn normalize_space(s: &str) -> String {
        let mut out = String::new();
        let mut last_space = false;
        for ch in s.chars() {
            if ch.is_whitespace() {
                if !last_space {
                    out.push(' ');
                    last_space = true;
                }
            } else {
                out.push(ch);
                last_space = false;
            }
        }
        out.trim().to_string()
    }

    fn apply_phone_enrichment(
        &self,
        providers: &mut [MentalHealthProvider],
        external: &HashMap<String, (String, Option<String>)>,
    ) {
        for provider in providers.iter_mut() {
            if provider.phone.trim().is_empty() {
                if let Some((phone, website)) = Self::find_best_external_match(&provider.clinic_name, external) {
                    provider.phone = phone;
                    if provider.website.is_none() {
                        provider.website = website;
                    }
                }
            } else {
                // Ensure formatting
                let digits: String = provider.phone.chars().filter(|c| c.is_ascii_digit()).collect();
                if digits.len() >= 10 {
                    provider.phone = Self::format_phone(&digits);
                }
            }
        }
    }

    fn find_best_external_match<'a>(
        clinic_name: &str,
        external: &'a HashMap<String, (String, Option<String>)>,
    ) -> Option<(String, Option<String>)> {
        let ours = clinic_name.to_lowercase();
        // Exact or substring match heuristic
        for (name, val) in external.iter() {
            let theirs = name.to_lowercase();
            if ours.contains(&theirs) || theirs.contains(&ours) {
                return Some(val.clone());
            }
        }
        None
    }

    fn format_phone(digits: &str) -> String {
        if digits.len() >= 10 {
            let area = &digits[0..3];
            let exchange = &digits[3..6];
            let number = &digits[6..10];
            format!("({}) {}-{}", area, exchange, number)
        } else {
            digits.to_string()
        }
    }

    // Public: background refresh to re-scrape official directories and update phones/websites
    pub async fn refresh_contacts_from_directories(&self) -> Result<u32> {
        let pool = match &self.pool {
            Some(p) => p,
            None => {
                warn!("refresh_contacts_from_directories: pool not initialized");
                return Ok(0);
            }
        };

        // Load providers currently in DB
        let mut providers = self.fetch_providers_from_db(pool).await.unwrap_or_default();

        // Scrape directories
        let external_map = match self.scrape_known_directories().await {
            Ok(m) => m,
            Err(e) => {
                warn!("Directory scrape failed: {}", e);
                HashMap::new()
            }
        };

        if external_map.is_empty() {
            return Ok(0);
        }

        // Apply enrichment in-memory
        let before_with_phone = providers.iter().filter(|p| !p.phone.trim().is_empty()).count();
        self.apply_phone_enrichment(&mut providers, &external_map);
        let after_with_phone = providers.iter().filter(|p| !p.phone.trim().is_empty()).count();
        let improved = (after_with_phone.saturating_sub(before_with_phone)) as u32;

        // Persist updates (only when phone newly available or website newly set)
        let mut tx = pool.begin().await?;
        for p in providers.iter() {
            // Update if phone is present or website is present
            if !p.phone.trim().is_empty() || p.website.is_some() {
                sqlx::query(
                    r#"
                    UPDATE mental_health_providers
                    SET phone = $1, website = $2, date_updated = $3
                    WHERE id = $4
                    "#,
                )
                .bind(&p.phone)
                .bind(&p.website)
                .bind(&p.date_updated)
                .bind(&p.id)
                .execute(&mut *tx)
                .await?;
            }
        }
        tx.commit().await?;

        info!("📞 Background refresh updated {} providers with contact info", improved);
        Ok(improved)
    }

    fn map_services_to_specialties(&self, services_text: &str) -> Vec<String> {
        let mut specialties = Vec::new();
        let text = services_text.to_lowercase();

        if text.contains("anxiety") || text.contains("panic") {
            specialties.push("Anxiety Disorders".to_string());
        }
        if text.contains("depression") || text.contains("mood") {
            specialties.push("Depression".to_string());
        }
        if text.contains("trauma") || text.contains("ptsd") {
            specialties.push("Trauma & PTSD".to_string());
        }
        if text.contains("substance") || text.contains("addiction") {
            specialties.push("Addiction & Substance Abuse".to_string());
        }
        if text.contains("family") {
            specialties.push("Family Therapy".to_string());
        }
        if text.contains("couples") || text.contains("marriage") {
            specialties.push("Couples Therapy".to_string());
        }
        if text.contains("eating") {
            specialties.push("Eating Disorders".to_string());
        }
        if text.contains("adhd") || text.contains("attention") {
            specialties.push("ADHD".to_string());
        }
        if text.contains("grief") || text.contains("loss") {
            specialties.push("Grief & Loss".to_string());
        }
        if text.contains("crisis") || text.contains("emergency") {
            specialties.push("Crisis Intervention".to_string());
        }

        if specialties.is_empty() {
            specialties.push("General Mental Health".to_string());
        }

        specialties
    }

    fn infer_languages_from_record(&self, record: &serde_json::Value) -> Vec<String> {
        let mut languages = vec!["English".to_string()];
        
        // Look for language indicators in various fields
        let text = format!("{} {} {}",
            record.get("services").and_then(|v| v.as_str()).unwrap_or(""),
            record.get("description").and_then(|v| v.as_str()).unwrap_or(""),
            record.get("name").and_then(|v| v.as_str()).unwrap_or("")
        ).to_lowercase();

        if text.contains("spanish") || text.contains("español") || text.contains("hispanic") {
            languages.push("Spanish".to_string());
        }
        if text.contains("mandarin") || text.contains("chinese") {
            languages.push("Mandarin".to_string());
        }
        if text.contains("polish") {
            languages.push("Polish".to_string());
        }

        languages
    }

    fn infer_insurance_from_record(&self, record: &serde_json::Value) -> Vec<String> {
        let mut insurance = vec!["Medicaid".to_string(), "Medicare".to_string()];
        
        let text = format!("{} {}",
            record.get("services").and_then(|v| v.as_str()).unwrap_or(""),
            record.get("description").and_then(|v| v.as_str()).unwrap_or("")
        ).to_lowercase();

        if text.contains("blue cross") || text.contains("bcbs") {
            insurance.push("Blue Cross Blue Shield".to_string());
        }
        if text.contains("aetna") {
            insurance.push("Aetna".to_string());
        }
        if text.contains("cigna") {
            insurance.push("Cigna".to_string());
        }

        insurance
    }

    fn infer_cultural_specialties(&self, services_text: &str) -> Vec<String> {
        let mut specialties = Vec::new();
        let text = services_text.to_lowercase();

        if text.contains("hispanic") || text.contains("latino") || text.contains("spanish") {
            specialties.push("Latino/Hispanic Community".to_string());
        }
        if text.contains("african") || text.contains("black") {
            specialties.push("African American Community".to_string());
        }
        if text.contains("asian") || text.contains("chinese") {
            specialties.push("Asian American Community".to_string());
        }
        if text.contains("lgbtq") || text.contains("lgbt") || text.contains("gay") {
            specialties.push("LGBTQ+ Affirming".to_string());
        }

        specialties
    }

    fn deduplicate_providers(&self, providers: Vec<MentalHealthProvider>) -> Vec<MentalHealthProvider> {
        let mut unique = Vec::new();
        let mut seen = std::collections::HashSet::new();

        for provider in providers {
            let key = format!("{}:{}", provider.clinic_name.to_lowercase(), provider.street_address.to_lowercase());
            if seen.insert(key) {
                unique.push(provider);
            }
        }

        unique
    }

    async fn insert_providers(&self, pool: &SqlitePool, providers: &[MentalHealthProvider]) -> Result<()> {
        info!("🔄 Inserting {} providers into the database...", providers.len());
        let mut tx = pool.begin().await?;

        for provider in providers {
            // Serialize arrays to JSON strings
            let specialty_json = serde_json::to_string(&provider.specialty).unwrap_or_default();
            let insurance_json = serde_json::to_string(&provider.insurance_accepted).unwrap_or_default();
            let languages_json = serde_json::to_string(&provider.languages).unwrap_or_default();
            let age_groups_json = serde_json::to_string(&provider.age_groups).unwrap_or_default();
            let credentials_json = serde_json::to_string(&provider.credentials).unwrap_or_default();
            let cultural_specialties_json = serde_json::to_string(&provider.cultural_specialties).unwrap_or_default();

            sqlx::query(r#"
                INSERT INTO mental_health_providers (
                    id, first_name, last_name, clinic_name, street_address, suite,
                    city, state, zip, phone, email, website, specialty, insurance_accepted,
                    languages, age_groups, credentials, telehealth_available, sliding_scale,
                    crisis_services, availability_hours, race, gender, cultural_specialties,
                    date_updated
                ) VALUES (
                    $1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15, $16,
                    $17, $18, $19, $20, $21, $22, $23, $24, $25
                )
                ON CONFLICT (id) DO NOTHING
            "#)
            .bind(&provider.id)
            .bind(&provider.first_name)
            .bind(&provider.last_name)
            .bind(&provider.clinic_name)
            .bind(&provider.street_address)
            .bind(&provider.suite)
            .bind(&provider.city)
            .bind(&provider.state)
            .bind(&provider.zip)
            .bind(&provider.phone)
            .bind(&provider.email)
            .bind(&provider.website)
            .bind(&specialty_json)
            .bind(&insurance_json)
            .bind(&languages_json)
            .bind(&age_groups_json)
            .bind(&credentials_json)
            .bind(provider.telehealth_available)
            .bind(provider.sliding_scale)
            .bind(provider.crisis_services)
            .bind(&provider.availability_hours)
            .bind(&provider.race)
            .bind(&provider.gender)
            .bind(&cultural_specialties_json)
            .bind(&provider.date_updated)
            .execute(&mut *tx)
            .await?;
        }

        tx.commit().await?;
        info!("✅ Successfully inserted providers.");
        Ok(())
    }

    fn get_expanded_sample_providers(&self) -> Vec<MentalHealthProvider> {
        vec![
            MentalHealthProvider {
                id: "chicago_1".to_string(),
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
                date_updated: "2025-01-15".to_string(),
            },
            MentalHealthProvider {
                id: "chicago_2".to_string(),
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
                date_updated: "2025-01-15".to_string(),
            },
            MentalHealthProvider {
                id: "chicago_3".to_string(),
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
                date_updated: "2025-01-15".to_string(),
            },
            MentalHealthProvider {
                id: "chicago_4".to_string(),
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
                date_updated: "2025-01-15".to_string(),
            },
            MentalHealthProvider {
                id: "chicago_5".to_string(),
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
                date_updated: "2025-01-15".to_string(),
            },
            MentalHealthProvider {
                id: "chicago_6".to_string(),
                first_name: Some("Dr. Robert".to_string()),
                last_name: Some("Garcia".to_string()),
                clinic_name: "West Side Community Health Center".to_string(),
                street_address: "890 W Madison St".to_string(),
                suite: Some("Suite 100".to_string()),
                city: "Chicago".to_string(),
                state: "IL".to_string(),
                zip: "60612".to_string(),
                phone: "(312) 555-0606".to_string(),
                email: Some("info@wschc.org".to_string()),
                website: Some("https://wschc.org".to_string()),
                specialty: vec!["Substance Abuse".to_string(), "Addiction & Substance Abuse".to_string(), "Family Therapy".to_string()],
                insurance_accepted: vec!["Medicaid".to_string(), "Medicare".to_string(), "Blue Cross Blue Shield".to_string()],
                languages: vec!["English".to_string(), "Spanish".to_string()],
                age_groups: vec!["adult".to_string(), "adolescent".to_string()],
                credentials: vec!["LCSW".to_string(), "CADC".to_string()],
                telehealth_available: true,
                sliding_scale: true,
                crisis_services: false,
                availability_hours: Some("Mon-Fri 9am-7pm, Sat 9am-2pm".to_string()),
                race: Some("Hispanic/Latino".to_string()),
                gender: Some("Male".to_string()),
                cultural_specialties: vec!["Latino/Hispanic Community".to_string(), "Substance Abuse Recovery".to_string()],
                date_updated: "2025-01-15".to_string(),
            },
        ]
    }
}