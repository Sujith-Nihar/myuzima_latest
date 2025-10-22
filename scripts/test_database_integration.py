#!/usr/bin/env python3
"""
Test database integration for Chicago mental health provider data
This script validates that the database setup is working correctly
"""

import os
import sys
import asyncio
import asyncpg
import json
from datetime import datetime

async def test_database_connection():
    """Test PostgreSQL database connection"""
    print("🔗 Testing Database Connection\n")
    
    database_url = os.getenv('DATABASE_URL', 'postgresql://postgres:password@localhost/mental_health_finder')
    print(f"Database URL: {database_url.split('@')[0]}@{'*' * 10}")
    
    try:
        # Connect to database
        conn = await asyncpg.connect(database_url)
        print("✅ Database connection successful")
        
        # Test basic query
        result = await conn.fetchval("SELECT version()")
        print(f"✅ PostgreSQL version: {result.split(' on ')[0]}")
        
        await conn.close()
        return True
        
    except Exception as e:
        print(f"❌ Database connection failed: {e}")
        return False

async def check_schema():
    """Check if the mental health providers schema exists"""
    print("\n🗄️  Checking Database Schema\n")
    
    database_url = os.getenv('DATABASE_URL')
    conn = await asyncpg.connect(database_url)
    
    try:
        # Check if table exists
        table_exists = await conn.fetchval("""
            SELECT EXISTS (
                SELECT FROM information_schema.tables 
                WHERE table_name = 'mental_health_providers'
            )
        """)
        
        if table_exists:
            print("✅ mental_health_providers table exists")
            
            # Get table info
            columns = await conn.fetch("""
                SELECT column_name, data_type, is_nullable
                FROM information_schema.columns
                WHERE table_name = 'mental_health_providers'
                ORDER BY ordinal_position
            """)
            
            print(f"✅ Table has {len(columns)} columns:")
            for col in columns:
                nullable = "NULL" if col['is_nullable'] == 'YES' else "NOT NULL"
                print(f"   • {col['column_name']}: {col['data_type']} {nullable}")
                
            # Check indexes
            indexes = await conn.fetch("""
                SELECT indexname, indexdef
                FROM pg_indexes
                WHERE tablename = 'mental_health_providers'
            """)
            
            print(f"\n✅ Table has {len(indexes)} indexes:")
            for idx in indexes:
                print(f"   • {idx['indexname']}")
                
        else:
            print("❌ mental_health_providers table does not exist")
            print("   Run the schema creation first: python3 chicago_data_scraper.py")
            
        await conn.close()
        return table_exists
        
    except Exception as e:
        print(f"❌ Schema check failed: {e}")
        await conn.close()
        return False

async def check_data():
    """Check existing data in the database"""
    print("\n📊 Checking Provider Data\n")
    
    database_url = os.getenv('DATABASE_URL')
    conn = await asyncpg.connect(database_url)
    
    try:
        # Count total providers
        total_count = await conn.fetchval("SELECT COUNT(*) FROM mental_health_providers")
        print(f"Total Providers: {total_count}")
        
        if total_count > 0:
            # Count Chicago providers
            chicago_count = await conn.fetchval("""
                SELECT COUNT(*) FROM mental_health_providers 
                WHERE city = 'Chicago' OR city = 'CHICAGO'
            """)
            print(f"Chicago Providers: {chicago_count}")
            
            # Count by features
            telehealth_count = await conn.fetchval("""
                SELECT COUNT(*) FROM mental_health_providers 
                WHERE telehealth_available = true
            """)
            print(f"Telehealth Available: {telehealth_count}")
            
            sliding_scale_count = await conn.fetchval("""
                SELECT COUNT(*) FROM mental_health_providers 
                WHERE sliding_scale = true
            """)
            print(f"Sliding Scale: {sliding_scale_count}")
            
            crisis_count = await conn.fetchval("""
                SELECT COUNT(*) FROM mental_health_providers 
                WHERE crisis_services = true
            """)
            print(f"Crisis Services: {crisis_count}")
            
            # Sample provider
            print("\n📋 Sample Provider:")
            sample = await conn.fetchrow("""
                SELECT clinic_name, street_address, phone, specialty
                FROM mental_health_providers 
                LIMIT 1
            """)
            
            if sample:
                print(f"   Name: {sample['clinic_name']}")
                print(f"   Address: {sample['street_address']}")
                print(f"   Phone: {sample['phone']}")
                print(f"   Specialties: {sample['specialty']}")
                
            # Most common specialties
            print("\n🎯 Top Specialties:")
            specialties = await conn.fetch("""
                SELECT UNNEST(specialty) as specialty, COUNT(*) as count
                FROM mental_health_providers
                GROUP BY specialty
                ORDER BY count DESC
                LIMIT 5
            """)
            
            for spec in specialties:
                print(f"   • {spec['specialty']}: {spec['count']} providers")
        
        else:
            print("⚠️  No provider data found")
            print("   Run the scraper to populate data: python3 chicago_data_scraper.py")
        
        await conn.close()
        return total_count
        
    except Exception as e:
        print(f"❌ Data check failed: {e}")
        await conn.close()
        return 0

async def test_rust_compatibility():
    """Test queries that the Rust application will use"""
    print("\n🦀 Testing Rust Application Compatibility\n")
    
    database_url = os.getenv('DATABASE_URL')
    conn = await asyncpg.connect(database_url)
    
    try:
        # Test the query that Rust application uses
        print("🔍 Testing main provider query...")
        providers = await conn.fetch("""
            SELECT 
                id, first_name, last_name, clinic_name, street_address, suite,
                city, state, zip, phone, email, website, specialty, insurance_accepted,
                languages, age_groups, credentials, telehealth_available, sliding_scale,
                crisis_services, availability_hours, race, gender, cultural_specialties,
                date_updated
            FROM mental_health_providers
            WHERE city = 'Chicago' OR city = 'CHICAGO'
            ORDER BY clinic_name
            LIMIT 5
        """)
        
        print(f"✅ Provider query returned {len(providers)} records")
        
        # Test search query
        print("\n🔍 Testing filtered search query...")
        filtered = await conn.fetch("""
            SELECT id, clinic_name, specialty
            FROM mental_health_providers
            WHERE 'Depression' = ANY(specialty)
            LIMIT 3
        """)
        
        print(f"✅ Depression specialty search returned {len(filtered)} records")
        
        # Test array fields (important for Rust sqlx compatibility)
        print("\n📋 Testing array field compatibility...")
        if providers:
            sample = providers[0]
            print("   Array fields in sample record:")
            array_fields = ['specialty', 'insurance_accepted', 'languages', 'age_groups', 'credentials', 'cultural_specialties']
            for field in array_fields:
                value = sample[field]
                print(f"      • {field}: {type(value).__name__} with {len(value) if value else 0} items")
        
        await conn.close()
        return True
        
    except Exception as e:
        print(f"❌ Rust compatibility test failed: {e}")
        await conn.close()
        return False

def generate_integration_report(db_connected, schema_exists, data_count, rust_compatible):
    """Generate integration test report"""
    print("\n📊 Generating Integration Test Report\n")
    
    report = {
        'test_date': datetime.now().isoformat(),
        'database_connected': db_connected,
        'schema_exists': schema_exists,
        'provider_count': data_count,
        'rust_compatible': rust_compatible,
        'status': 'READY' if all([db_connected, schema_exists, data_count > 0, rust_compatible]) else 'NOT_READY',
        'environment': {
            'database_url_set': bool(os.getenv('DATABASE_URL')),
            'python_version': sys.version.split()[0]
        }
    }
    
    # Save report
    with open('database_integration_report.json', 'w') as f:
        json.dump(report, f, indent=2)
    
    print("✅ Integration test report saved to: database_integration_report.json")
    
    # Print summary
    status_emoji = "🎉" if report['status'] == 'READY' else "⚠️"
    print(f"\n{status_emoji} Integration Status: {report['status']}")
    print("=" * 40)
    print(f"   Database Connection: {'✅' if db_connected else '❌'}")
    print(f"   Schema Exists: {'✅' if schema_exists else '❌'}")
    print(f"   Provider Data: {'✅' if data_count > 0 else '❌'} ({data_count} records)")
    print(f"   Rust Compatible: {'✅' if rust_compatible else '❌'}")
    
    if report['status'] == 'READY':
        print(f"\n🚀 Your application is ready to use Chicago provider data!")
        print(f"   • Start your Rust application with: cargo run")
        print(f"   • The application will load {data_count} providers from the database")
        print(f"   • To refresh data: python3 chicago_data_scraper.py")
    else:
        print(f"\n🔧 Setup needed:")
        if not db_connected:
            print(f"   • Fix database connection (check DATABASE_URL)")
        if not schema_exists:
            print(f"   • Create schema: python3 chicago_data_scraper.py")
        if data_count == 0:
            print(f"   • Load provider data: python3 chicago_data_scraper.py")
        if not rust_compatible:
            print(f"   • Check database schema compatibility")

async def main():
    """Main integration test function"""
    print("🧪 Chicago Data - Database Integration Test")
    print("=" * 50)
    
    # Test database connection
    db_connected = await test_database_connection()
    if not db_connected:
        print("❌ Cannot proceed without database connection")
        return
    
    # Check schema
    schema_exists = await check_schema()
    
    # Check data
    data_count = await check_data()
    
    # Test Rust compatibility
    rust_compatible = await test_rust_compatibility()
    
    # Generate report
    generate_integration_report(db_connected, schema_exists, data_count, rust_compatible)

if __name__ == "__main__":
    asyncio.run(main())
