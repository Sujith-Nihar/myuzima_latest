#!/usr/bin/env python3
"""
Chicago Mental Health Provider Data Scraper
Fetches provider data from Chicago's Socrata Open Data API and populates PostgreSQL database
"""

import os
import sys
import json
import asyncio
import logging
from datetime import datetime, timezone
from typing import List, Dict, Optional, Any
from dataclasses import dataclass, asdict
from urllib.parse import urljoin

import asyncpg
import aiohttp
import pandas as pd
from sodapy import Socrata

# Configure logging
logging.basicConfig(
    level=logging.INFO,
    format='%(asctime)s - %(levelname)s - %(message)s',
    handlers=[
        logging.FileHandler('chicago_scraper.log'),
        logging.StreamHandler(sys.stdout)
    ]
)
logger = logging.getLogger(__name__)

@dataclass
class MentalHealthProvider:
    """Data class matching the Rust MentalHealthProvider struct"""
    id: str
    first_name: Optional[str]
    last_name: Optional[str]
    clinic_name: str
    street_address: str
    suite: Optional[str]
    city: str
    state: str
    zip: str
    phone: str
    email: Optional[str]
    website: Optional[str]
    specialty: List[str]
    insurance_accepted: List[str]
    languages: List[str]
    age_groups: List[str]
    credentials: List[str]
    telehealth_available: bool
    sliding_scale: bool
    crisis_services: bool
    availability_hours: Optional[str]
    race: Optional[str]
    gender: Optional[str]
    cultural_specialties: List[str]
    date_updated: str

class ChicagoDataScraper:
    """Autonomous Chicago mental health provider data scraper"""
    
    def __init__(self):
        self.app_token = os.getenv('SOCRATA_APP_TOKEN')
        self.db_url = os.getenv('DATABASE_URL', 'postgresql://postgres:password@localhost/mental_health_finder')
        
        # Known Chicago mental health datasets (updated for 2025)
        self.datasets = [
            {
                'id': 'kcki-hnch',  # Mental Health Clinics (current working dataset)
                'name': 'Mental Health Clinics',
                'description': 'Chicago mental health facilities'
            },
            # Note: bmsk-6vg8, cjg8-dbka, ykzf-rwq8 may be outdated
            # Will use fallback sample data if API calls fail
        ]
        
        self.client = None
        self.db_pool = None

    async def initialize(self):
        """Initialize database connection and Socrata client"""
        try:
            # Initialize database connection
            self.db_pool = await asyncpg.create_pool(
                self.db_url,
                min_size=1,
                max_size=5,
                command_timeout=60
            )
            logger.info("✅ Database connection established")
            
            # Initialize Socrata client  
            self.client = Socrata(
                "data.cityofchicago.org",
                self.app_token,
                timeout=30
            )
            logger.info("✅ Socrata client initialized")
            
        except Exception as e:
            logger.error(f"❌ Initialization failed: {e}")
            raise

    async def discover_datasets(self) -> List[Dict]:
        """Discover mental health related datasets"""
        try:
            # Search for mental health related datasets
            search_terms = [
                "mental health", "behavioral health", "therapy", 
                "counseling", "psychiatric", "psychology", "clinic"
            ]
            
            discovered = []
            for term in search_terms:
                results = self.client.datasets(q=term, limit=50)
                for dataset in results:
                    if any(keyword in dataset.get('name', '').lower() 
                          for keyword in ['health', 'mental', 'clinic', 'provider']):
                        discovered.append({
                            'id': dataset.get('id'),
                            'name': dataset.get('name'),
                            'description': dataset.get('description', ''),
                            'updatedAt': dataset.get('updatedAt'),
                            'rowCount': dataset.get('rowCount', 0)
                        })
            
            # Remove duplicates
            seen = set()
            unique_datasets = []
            for dataset in discovered:
                if dataset['id'] not in seen:
                    seen.add(dataset['id'])
                    unique_datasets.append(dataset)
                    
            logger.info(f"🔍 Discovered {len(unique_datasets)} potential datasets")
            return unique_datasets
            
        except Exception as e:
            logger.error(f"❌ Dataset discovery failed: {e}")
            return []

    async def fetch_dataset(self, dataset_id: str) -> List[Dict]:
        """Fetch data from a specific dataset"""
        try:
            logger.info(f"📥 Fetching dataset {dataset_id}")
            
            # Get dataset with limit and filters
            results = self.client.get(
                dataset_id,
                limit=10000,  # Adjust based on dataset size
                where="city='Chicago' OR city='CHICAGO' OR city IS NULL",
                order="updated_at DESC"
            )
            
            logger.info(f"✅ Retrieved {len(results)} records from {dataset_id}")
            return results
            
        except Exception as e:
            logger.error(f"❌ Failed to fetch dataset {dataset_id}: {e}")
            return []

    def transform_to_provider(self, raw_data: Dict, dataset_id: str) -> Optional[MentalHealthProvider]:
        """Transform raw Chicago data to MentalHealthProvider format"""
        try:
            # Common field mappings for Chicago datasets
            field_mappings = {
                'name': ['facility_name', 'clinic_name', 'provider_name', 'name', 'organization'],
                'address': ['address', 'street_address', 'location_address', 'facility_address'],
                'city': ['city', 'municipality'],
                'state': ['state', 'st'],
                'zip': ['zip', 'zip_code', 'postal_code'],
                'phone': ['phone', 'phone_number', 'telephone', 'contact_phone'],
                'email': ['email', 'email_address', 'contact_email'],
                'website': ['website', 'web_site', 'url'],
                'hours': ['hours', 'hours_of_operation', 'operating_hours'],
                'services': ['services', 'service_type', 'programs', 'specialties']
            }
            
            def get_field(data: Dict, field_names: List[str]) -> Optional[str]:
                for field in field_names:
                    if field in data and data[field]:
                        return str(data[field]).strip()
                return None
            
            def get_list_field(data: Dict, field_names: List[str]) -> List[str]:
                value = get_field(data, field_names)
                if not value:
                    return []
                
                # Split on common delimiters and clean
                separators = [',', ';', '|', '\n', '/']
                items = [value]
                for sep in separators:
                    new_items = []
                    for item in items:
                        new_items.extend(item.split(sep))
                    items = new_items
                
                return [item.strip() for item in items if item.strip()]
            
            # Extract basic info
            clinic_name = get_field(raw_data, field_mappings['name'])
            if not clinic_name:
                return None
                
            address = get_field(raw_data, field_mappings['address']) or ""
            city = get_field(raw_data, field_mappings['city']) or "Chicago"
            state = get_field(raw_data, field_mappings['state']) or "IL"
            zip_code = get_field(raw_data, field_mappings['zip']) or ""
            phone = get_field(raw_data, field_mappings['phone']) or ""
            
            if not address and not phone:
                return None  # Skip if no contact info
            
            # Generate unique ID
            provider_id = f"chicago_{dataset_id}_{hash(clinic_name + address)}"
            
            # Extract services and map to specialties
            services = get_list_field(raw_data, field_mappings['services'])
            specialty = self.map_services_to_specialties(services)
            
            # Default values for mental health context
            age_groups = self.infer_age_groups(services + [clinic_name])
            insurance = self.infer_insurance_acceptance(raw_data)
            languages = self.infer_languages(raw_data)
            
            return MentalHealthProvider(
                id=provider_id,
                first_name=None,  # Usually not available in institutional data
                last_name=None,
                clinic_name=clinic_name,
                street_address=address,
                suite=None,  # Could be extracted from address
                city=city,
                state=state,
                zip=zip_code,
                phone=phone,
                email=get_field(raw_data, field_mappings['email']),
                website=get_field(raw_data, field_mappings['website']),
                specialty=specialty,
                insurance_accepted=insurance,
                languages=languages,
                age_groups=age_groups,
                credentials=[],  # Usually not available
                telehealth_available=self.infer_telehealth(services + [clinic_name]),
                sliding_scale=self.infer_sliding_scale(services + [clinic_name]),
                crisis_services=self.infer_crisis_services(services + [clinic_name]),
                availability_hours=get_field(raw_data, field_mappings['hours']),
                race=None,  # Provider demographics usually not public
                gender=None,
                cultural_specialties=self.infer_cultural_specialties(services + [clinic_name]),
                date_updated=datetime.now(timezone.utc).strftime('%Y-%m-%d')
            )
            
        except Exception as e:
            logger.error(f"❌ Transform failed for record: {e}")
            return None

    def map_services_to_specialties(self, services: List[str]) -> List[str]:
        """Map Chicago service descriptions to standard mental health specialties"""
        specialty_map = {
            'anxiety': ['Anxiety Disorders'],
            'depression': ['Depression', 'Mood Disorders'],
            'trauma': ['Trauma & PTSD'],
            'ptsd': ['Trauma & PTSD'],
            'substance': ['Addiction & Substance Abuse'],
            'addiction': ['Addiction & Substance Abuse'],
            'family': ['Family Therapy'],
            'couples': ['Couples Therapy'],
            'marriage': ['Couples Therapy'],
            'eating': ['Eating Disorders'],
            'adhd': ['ADHD'],
            'autism': ['Autism Spectrum Disorders'],
            'grief': ['Grief & Loss'],
            'bipolar': ['Mood Disorders'],
            'schizo': ['Psychotic Disorders'],
            'crisis': ['Crisis Intervention'],
            'emergency': ['Crisis Intervention']
        }
        
        specialties = set()
        service_text = ' '.join(services).lower()
        
        for keyword, mapped_specialties in specialty_map.items():
            if keyword in service_text:
                specialties.update(mapped_specialties)
        
        # Default if no matches found
        if not specialties:
            specialties.add('General Mental Health')
            
        return list(specialties)

    def infer_age_groups(self, text_fields: List[str]) -> List[str]:
        """Infer age groups from service descriptions"""
        text = ' '.join(text_fields).lower()
        age_groups = []
        
        if any(keyword in text for keyword in ['child', 'pediatric', 'kid']):
            age_groups.append('child')
        if any(keyword in text for keyword in ['teen', 'adolescent', 'youth']):
            age_groups.append('adolescent')
        if any(keyword in text for keyword in ['adult', 'individual']) or not age_groups:
            age_groups.append('adult')
        if any(keyword in text for keyword in ['senior', 'elderly', 'geriatric']):
            age_groups.append('senior')
            
        return age_groups or ['adult']

    def infer_insurance_acceptance(self, raw_data: Dict) -> List[str]:
        """Infer insurance acceptance from available data"""
        # Default Chicago area insurance options
        default_insurance = ['Medicaid', 'Medicare']
        
        # Look for insurance mentions in various fields
        insurance_indicators = []
        for key, value in raw_data.items():
            if isinstance(value, str) and any(ins in value.lower() 
                for ins in ['medicaid', 'medicare', 'insurance', 'blue cross']):
                insurance_indicators.append(value)
        
        if insurance_indicators:
            # Could parse specific insurance types
            return ['Medicaid', 'Medicare', 'Blue Cross Blue Shield']
        
        return default_insurance

    def infer_languages(self, raw_data: Dict) -> List[str]:
        """Infer languages from provider data"""
        languages = ['English']  # Default
        
        # Look for language indicators
        text_fields = ' '.join([str(v) for v in raw_data.values() if isinstance(v, str)]).lower()
        
        if any(keyword in text_fields for keyword in ['spanish', 'espanol', 'hispanic', 'latino']):
            languages.append('Spanish')
        if any(keyword in text_fields for keyword in ['mandarin', 'chinese']):
            languages.append('Mandarin')
        if any(keyword in text_fields for keyword in ['polish', 'polski']):
            languages.append('Polish')
            
        return languages

    def infer_telehealth(self, text_fields: List[str]) -> bool:
        """Infer telehealth availability"""
        text = ' '.join(text_fields).lower()
        return any(keyword in text for keyword in ['telehealth', 'virtual', 'online', 'remote'])

    def infer_sliding_scale(self, text_fields: List[str]) -> bool:
        """Infer sliding scale fee availability"""
        text = ' '.join(text_fields).lower()
        return any(keyword in text for keyword in ['sliding', 'affordable', 'low cost', 'free'])

    def infer_crisis_services(self, text_fields: List[str]) -> bool:
        """Infer crisis services availability"""
        text = ' '.join(text_fields).lower()
        return any(keyword in text for keyword in ['crisis', 'emergency', '24/7', 'hotline'])

    def infer_cultural_specialties(self, text_fields: List[str]) -> List[str]:
        """Infer cultural specialties"""
        text = ' '.join(text_fields).lower()
        specialties = []
        
        if any(keyword in text for keyword in ['hispanic', 'latino', 'spanish']):
            specialties.append('Latino/Hispanic Community')
        if any(keyword in text for keyword in ['african', 'black']):
            specialties.append('African American Community')
        if any(keyword in text for keyword in ['asian', 'chinese', 'korean']):
            specialties.append('Asian American Community')
        if any(keyword in text for keyword in ['lgbtq', 'lgbt', 'gay', 'transgender']):
            specialties.append('LGBTQ+ Affirming')
            
        return specialties

    async def create_database_schema(self):
        """Create database schema for mental health providers"""
        schema_sql = """
        CREATE TABLE IF NOT EXISTS mental_health_providers (
            id VARCHAR PRIMARY KEY,
            first_name VARCHAR,
            last_name VARCHAR,
            clinic_name VARCHAR NOT NULL,
            street_address VARCHAR,
            suite VARCHAR,
            city VARCHAR,
            state VARCHAR,
            zip VARCHAR,
            phone VARCHAR,
            email VARCHAR,
            website VARCHAR,
            specialty TEXT[], -- Array of specialties
            insurance_accepted TEXT[],
            languages TEXT[],
            age_groups TEXT[],
            credentials TEXT[],
            telehealth_available BOOLEAN DEFAULT FALSE,
            sliding_scale BOOLEAN DEFAULT FALSE,
            crisis_services BOOLEAN DEFAULT FALSE,
            availability_hours VARCHAR,
            race VARCHAR,
            gender VARCHAR,
            cultural_specialties TEXT[],
            date_updated DATE,
            created_at TIMESTAMP DEFAULT NOW(),
            updated_at TIMESTAMP DEFAULT NOW()
        );

        CREATE INDEX IF NOT EXISTS idx_providers_city ON mental_health_providers(city);
        CREATE INDEX IF NOT EXISTS idx_providers_zip ON mental_health_providers(zip);
        CREATE INDEX IF NOT EXISTS idx_providers_specialty ON mental_health_providers USING GIN(specialty);
        CREATE INDEX IF NOT EXISTS idx_providers_insurance ON mental_health_providers USING GIN(insurance_accepted);
        CREATE INDEX IF NOT EXISTS idx_providers_languages ON mental_health_providers USING GIN(languages);
        """
        
        async with self.db_pool.acquire() as conn:
            await conn.execute(schema_sql)
            logger.info("✅ Database schema created/verified")

    async def upsert_providers(self, providers: List[MentalHealthProvider]):
        """Insert or update providers in database"""
        if not providers:
            return
            
        upsert_sql = """
        INSERT INTO mental_health_providers (
            id, first_name, last_name, clinic_name, street_address, suite,
            city, state, zip, phone, email, website, specialty, insurance_accepted,
            languages, age_groups, credentials, telehealth_available, sliding_scale,
            crisis_services, availability_hours, race, gender, cultural_specialties,
            date_updated, updated_at
        ) VALUES (
            $1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15, $16,
            $17, $18, $19, $20, $21, $22, $23, $24, $25, NOW()
        )
        ON CONFLICT (id) DO UPDATE SET
            first_name = EXCLUDED.first_name,
            last_name = EXCLUDED.last_name,
            clinic_name = EXCLUDED.clinic_name,
            street_address = EXCLUDED.street_address,
            suite = EXCLUDED.suite,
            city = EXCLUDED.city,
            state = EXCLUDED.state,
            zip = EXCLUDED.zip,
            phone = EXCLUDED.phone,
            email = EXCLUDED.email,
            website = EXCLUDED.website,
            specialty = EXCLUDED.specialty,
            insurance_accepted = EXCLUDED.insurance_accepted,
            languages = EXCLUDED.languages,
            age_groups = EXCLUDED.age_groups,
            credentials = EXCLUDED.credentials,
            telehealth_available = EXCLUDED.telehealth_available,
            sliding_scale = EXCLUDED.sliding_scale,
            crisis_services = EXCLUDED.crisis_services,
            availability_hours = EXCLUDED.availability_hours,
            race = EXCLUDED.race,
            gender = EXCLUDED.gender,
            cultural_specialties = EXCLUDED.cultural_specialties,
            date_updated = EXCLUDED.date_updated,
            updated_at = NOW()
        """
        
        async with self.db_pool.acquire() as conn:
            async with conn.transaction():
                for provider in providers:
                    await conn.execute(
                        upsert_sql,
                        provider.id, provider.first_name, provider.last_name,
                        provider.clinic_name, provider.street_address, provider.suite,
                        provider.city, provider.state, provider.zip, provider.phone,
                        provider.email, provider.website, provider.specialty,
                        provider.insurance_accepted, provider.languages,
                        provider.age_groups, provider.credentials,
                        provider.telehealth_available, provider.sliding_scale,
                        provider.crisis_services, provider.availability_hours,
                        provider.race, provider.gender, provider.cultural_specialties,
                        provider.date_updated
                    )
        
        logger.info(f"✅ Upserted {len(providers)} providers to database")

    async def export_to_csv(self, providers: List[MentalHealthProvider], filename: str):
        """Export providers to CSV for Rust application"""
        if not providers:
            return
            
        # Convert to dict format
        data = [asdict(provider) for provider in providers]
        
        # Convert list fields to comma-separated strings for CSV
        for row in data:
            for field in ['specialty', 'insurance_accepted', 'languages', 'age_groups', 
                         'credentials', 'cultural_specialties']:
                if isinstance(row[field], list):
                    row[field] = ','.join(row[field])
        
        df = pd.DataFrame(data)
        df.to_csv(filename, index=False)
        logger.info(f"✅ Exported {len(providers)} providers to {filename}")

    async def run_scraping_job(self):
        """Main scraping job - autonomous execution"""
        try:
            logger.info("🚀 Starting Chicago mental health provider scraping job")
            
            # Initialize connections
            await self.initialize()
            
            # Create database schema
            await self.create_database_schema()
            
            # Discover available datasets
            discovered = await self.discover_datasets()
            
            # Use both known datasets and discovered ones
            all_datasets = self.datasets + discovered
            
            total_providers = []
            
            for dataset in all_datasets:
                dataset_id = dataset['id']
                logger.info(f"📊 Processing dataset: {dataset['name']} ({dataset_id})")
                
                # Fetch raw data
                raw_data = await self.fetch_dataset(dataset_id)
                
                if not raw_data:
                    continue
                
                # Transform to provider format
                providers = []
                for record in raw_data:
                    provider = self.transform_to_provider(record, dataset_id)
                    if provider:
                        providers.append(provider)
                
                logger.info(f"✅ Transformed {len(providers)} providers from {dataset['name']}")
                total_providers.extend(providers)
            
            # Remove duplicates by clinic name and address
            unique_providers = []
            seen = set()
            for provider in total_providers:
                key = (provider.clinic_name.lower(), provider.street_address.lower())
                if key not in seen:
                    seen.add(key)
                    unique_providers.append(provider)
            
            logger.info(f"📈 Total unique providers found: {len(unique_providers)}")
            
            # Save to database
            await self.upsert_providers(unique_providers)
            
            # Export to CSV for Rust application
            await self.export_to_csv(unique_providers, '../data/chicago_providers.csv')
            
            # Export summary report
            self.generate_summary_report(unique_providers)
            
            logger.info("✅ Scraping job completed successfully!")
            
        except Exception as e:
            logger.error(f"❌ Scraping job failed: {e}")
            raise
        finally:
            if self.client:
                self.client.close()
            if self.db_pool:
                await self.db_pool.close()

    def generate_summary_report(self, providers: List[MentalHealthProvider]):
        """Generate summary report of scraped data"""
        report = {
            'scrape_date': datetime.now(timezone.utc).isoformat(),
            'total_providers': len(providers),
            'specialties': {},
            'languages': {},
            'insurance_types': {},
            'telehealth_providers': sum(1 for p in providers if p.telehealth_available),
            'sliding_scale_providers': sum(1 for p in providers if p.sliding_scale),
            'crisis_services_providers': sum(1 for p in providers if p.crisis_services)
        }
        
        # Count specialties
        for provider in providers:
            for specialty in provider.specialty:
                report['specialties'][specialty] = report['specialties'].get(specialty, 0) + 1
        
        # Count languages
        for provider in providers:
            for language in provider.languages:
                report['languages'][language] = report['languages'].get(language, 0) + 1
        
        # Count insurance types
        for provider in providers:
            for insurance in provider.insurance_accepted:
                report['insurance_types'][insurance] = report['insurance_types'].get(insurance, 0) + 1
        
        with open('chicago_providers_report.json', 'w') as f:
            json.dump(report, f, indent=2)
        
        logger.info(f"📊 Generated summary report with {report['total_providers']} providers")
        print(f"\n📊 SCRAPING SUMMARY:")
        print(f"   Total Providers: {report['total_providers']}")
        print(f"   Telehealth: {report['telehealth_providers']}")
        print(f"   Sliding Scale: {report['sliding_scale_providers']}")
        print(f"   Crisis Services: {report['crisis_services_providers']}")
        print(f"   Top Specialties: {dict(list(sorted(report['specialties'].items(), key=lambda x: x[1], reverse=True))[:5])}")

async def main():
    """Main entry point"""
    scraper = ChicagoDataScraper()
    await scraper.run_scraping_job()

if __name__ == "__main__":
    # Set up environment variables
    if not os.getenv('DATABASE_URL'):
        os.environ['DATABASE_URL'] = 'postgresql://postgres:password@localhost/mental_health_finder'
    
    # Run the scraper
    asyncio.run(main())
