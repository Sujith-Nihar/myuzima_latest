# Chicago Mental Health Provider Data Integration

This directory contains the autonomous data scraping system for integrating Chicago's open data with your mental health finder application.

## 🎯 What This Does

The Chicago data scraper:
1. **Discovers** mental health related datasets from Chicago's Socrata Open Data API
2. **Transforms** raw city data into your application's provider format
3. **Populates** your PostgreSQL database with real Chicago provider data
4. **Updates** automatically on a schedule you define
5. **Exports** CSV files for backup and Rust application integration

## 🚀 Quick Setup

### 1. Prerequisites

```bash
# Install Python 3.8+ and pip
# Install PostgreSQL

# Install Python dependencies
cd scripts
pip3 install -r requirements.txt
```

### 2. Configure Environment

```bash
# Copy the example config
cp ../chicago_config.example .env

# Edit .env with your settings:
# - DATABASE_URL: Your PostgreSQL connection string
# - SOCRATA_APP_TOKEN: Optional but recommended (get from https://dev.socrata.com/register)
```

### 3. Run Setup Script

```bash
# Run the complete setup (creates DB + scrapes data)
./setup_chicago_data.sh

# Or run the scraper manually
python3 chicago_data_scraper.py
```

## 🔍 Available Datasets

The scraper automatically discovers mental health datasets, but here are some key ones:

| Dataset ID | Name | Description |
|------------|------|-------------|
| `bmsk-6vg8` | Mental Health Providers | Cook County mental health facilities |
| `cjg8-dbka` | Chicago Health Clinics | City of Chicago health clinics |
| `ykzf-rwq8` | Social Service Agencies | Chicago social service providers |

## 🤖 How the AI Agent Works

### Data Discovery
```python
# The scraper searches for datasets using keywords
search_terms = ["mental health", "behavioral health", "therapy", "counseling"]

# Discovers datasets dynamically
discovered_datasets = client.datasets(q=term, limit=50)
```

### Data Transformation
```python
# Maps Chicago's data fields to your provider model
field_mappings = {
    'name': ['facility_name', 'clinic_name', 'provider_name'],
    'address': ['address', 'street_address', 'location_address'],
    'services': ['services', 'service_type', 'programs', 'specialties']
}

# Intelligently infers missing data
specialty = map_services_to_specialties(raw_services)
age_groups = infer_age_groups(description_text)
insurance = infer_insurance_acceptance(raw_data)
```

### Smart Inference
The agent makes intelligent guesses about missing data:

- **Specialties**: Maps service descriptions to standard mental health specialties
- **Age Groups**: Detects keywords like "pediatric", "adolescent", "senior"
- **Insurance**: Infers Medicaid/Medicare acceptance for public facilities
- **Languages**: Detects multilingual service indicators
- **Telehealth**: Looks for "virtual", "online", "remote" keywords
- **Crisis Services**: Identifies 24/7 emergency keywords

## 📊 Database Schema

```sql
CREATE TABLE mental_health_providers (
    id VARCHAR PRIMARY KEY,
    clinic_name VARCHAR NOT NULL,
    street_address VARCHAR,
    city VARCHAR,
    state VARCHAR,
    zip VARCHAR,
    phone VARCHAR,
    email VARCHAR,
    website VARCHAR,
    specialty TEXT[],              -- Array of specialties
    insurance_accepted TEXT[],     -- Array of insurance types
    languages TEXT[],              -- Array of languages
    telehealth_available BOOLEAN,
    sliding_scale BOOLEAN,
    crisis_services BOOLEAN,
    -- ... additional fields
);
```

## 🔄 Scheduling Automatic Updates

### Option 1: Cron Job (Linux/Mac)
```bash
# Run daily at 2 AM
0 2 * * * cd /path/to/mental-health-finder-poc/scripts && python3 chicago_data_scraper.py
```

### Option 2: Windows Task Scheduler
```cmd
# Create scheduled task to run chicago_data_scraper.py daily
```

### Option 3: Docker with Cron
```dockerfile
# Add to your Docker setup
RUN apt-get update && apt-get install -y cron
COPY scripts/chicago_cron /etc/cron.d/chicago_cron
RUN chmod 0644 /etc/cron.d/chicago_cron
```

## 🔧 Configuration Options

### Environment Variables
```bash
DATABASE_URL=postgresql://user:pass@localhost/mental_health_finder
SOCRATA_APP_TOKEN=your_token_here  # Optional, for higher rate limits
CHICAGO_MENTAL_HEALTH_DATASET=bmsk-6vg8  # Override specific datasets
```

### Custom Dataset IDs
```python
# In chicago_data_scraper.py, modify the datasets list:
self.datasets = [
    {'id': 'your-custom-dataset-id', 'name': 'Custom Dataset'}
]
```

## 📈 Monitoring and Logging

### Log Files
- `chicago_scraper.log`: Detailed scraping logs
- `chicago_providers_report.json`: Summary statistics after each run

### Health Checks
```python
# Add to your monitoring
stats = scraper.get_provider_stats()
print(f"Total providers: {stats['total_providers']}")
print(f"Telehealth available: {stats['telehealth_providers']}")
```

## 🐛 Troubleshooting

### Common Issues

#### Database Connection Fails
```bash
# Check PostgreSQL is running
pg_isready

# Test connection
psql $DATABASE_URL -c "SELECT 1;"
```

#### No Data Found
```bash
# Check if datasets exist
curl "https://data.cityofchicago.org/resource/bmsk-6vg8.json?$limit=1"

# Verify API token (if using)
curl -H "X-App-Token: YOUR_TOKEN" "https://data.cityofchicago.org/resource/bmsk-6vg8.json?$limit=1"
```

#### Rate Limiting
```python
# Get a Socrata app token at https://dev.socrata.com/register
# Add to environment: SOCRATA_APP_TOKEN=your_token
```

## 🔒 Security Considerations

### API Keys
- Store Socrata app token in environment variables, not code
- Use read-only database credentials where possible

### Data Privacy
- Chicago's open data is public, but be mindful of usage
- Don't store sensitive user queries with provider data
- Implement data retention policies

### Database Security
```sql
-- Create read-only user for application
CREATE USER mental_health_app WITH PASSWORD 'secure_password';
GRANT SELECT ON mental_health_providers TO mental_health_app;
```

## 🚀 Integration with Rust Application

The scraper exports data in formats your Rust app can consume:

### 1. PostgreSQL Database
```rust
// Your Rust app connects directly to the same database
let providers = chicago_data.get_all_providers().await;
```

### 2. CSV Export
```rust
// Fallback: Load from CSV if database is unavailable
let providers = load_providers_from_csv("data/chicago_providers.csv");
```

### 3. API Endpoint
```rust
// Add sync endpoint to trigger scraper from Rust
.route("/api/sync-providers", post(trigger_chicago_sync))
```

## 📋 Data Quality Assurance

The scraper includes several quality checks:

### Validation
```python
# Ensures required fields are present
if not clinic_name or (not address and not phone):
    return None  # Skip invalid records
```

### Deduplication
```python
# Removes duplicates by clinic name + address
unique_providers = remove_duplicates_by_key(providers)
```

### Data Enrichment
```python
# Adds default values and standardizes formats
phone = standardize_phone_number(raw_phone)
specialty = standardize_specialties(raw_services)
```

## 🤝 Contributing

To add support for new datasets or improve data transformation:

1. **Add Dataset IDs**: Update `self.datasets` list
2. **Improve Field Mapping**: Enhance `transform_to_provider()` method
3. **Add New Inferences**: Create new `infer_*()` methods
4. **Test Changes**: Run on small dataset first

## 📞 Support

If you encounter issues:

1. Check the logs in `chicago_scraper.log`
2. Verify your database connection
3. Test Socrata API access manually
4. Review the generated `chicago_providers_report.json`

The Chicago data integration makes your mental health finder a powerful tool with real, up-to-date provider information from the city's official data sources.
