#!/bin/bash

# Setup Chicago Mental Health Data Integration
# This script sets up the database and runs the data scraper

set -e  # Exit on error

echo "🚀 Setting up Chicago Mental Health Data Integration"

# Check if required environment variables are set
if [ -z "$DATABASE_URL" ]; then
    echo "⚠️  DATABASE_URL not set, using default PostgreSQL URL"
    export DATABASE_URL="postgresql://postgres:password@localhost/mental_health_finder"
fi

if [ -z "$SOCRATA_APP_TOKEN" ]; then
    echo "⚠️  SOCRATA_APP_TOKEN not set. You can get one at: https://dev.socrata.com/register"
    echo "    The script will work without it but may have rate limits."
fi

# Create directory for scripts if it doesn't exist
mkdir -p scripts
cd scripts

echo "📦 Installing Python dependencies..."
if [ ! -f "requirements.txt" ]; then
    echo "❌ requirements.txt not found in scripts directory"
    exit 1
fi

# Install Python dependencies
pip3 install -r requirements.txt

echo "🗄️  Setting up PostgreSQL database..."

# Check if PostgreSQL is running
if ! pg_isready -d "$DATABASE_URL" 2>/dev/null; then
    echo "❌ PostgreSQL is not running or connection failed"
    echo "   Please ensure PostgreSQL is installed and running"
    echo "   Default connection: $DATABASE_URL"
    exit 1
fi

# Extract database name from URL for creation
DB_NAME=$(echo "$DATABASE_URL" | sed -n 's/.*\/\([^?]*\).*/\1/p')
DB_HOST=$(echo "$DATABASE_URL" | sed -n 's/.*@\([^:]*\).*/\1/p')
DB_USER=$(echo "$DATABASE_URL" | sed -n 's/.*:\/\/\([^:]*\).*/\1/p')

echo "📊 Creating database '$DB_NAME' if it doesn't exist..."

# Create database if it doesn't exist (suppress error if it exists)
createdb -h "$DB_HOST" -U "$DB_USER" "$DB_NAME" 2>/dev/null || true

echo "🧪 Running API connection test..."
python3 test_socrata_api.py

if [ $? -ne 0 ]; then
    echo "❌ API test failed. Please check your internet connection and API token."
    exit 1
fi

echo "🔍 Running Chicago data scraper..."
python3 chicago_data_scraper.py

if [ $? -eq 0 ]; then
    echo "✅ Chicago data scraper completed successfully!"
    
    # Show summary statistics
    if [ -f "chicago_providers_report.json" ]; then
        echo "📈 Summary Report:"
        cat chicago_providers_report.json | python3 -m json.tool
    fi
    
    echo ""
    echo "🧪 Running database integration test..."
    python3 test_database_integration.py
    
    echo ""
    echo "🎉 Setup complete! Your mental health finder now has access to Chicago provider data."
    echo "   • Database: $DATABASE_URL"
    echo "   • Providers loaded from Chicago Data Portal"
    echo "   • CSV export available at: ../data/chicago_providers.csv"
    echo ""
    echo "🔄 To refresh data, run this script again or:"
    echo "   cd scripts && python3 chicago_data_scraper.py"
else
    echo "❌ Data scraping failed. Check the logs above for details."
    exit 1
fi
