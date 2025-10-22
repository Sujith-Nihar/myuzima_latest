#!/usr/bin/env python3
"""
Test script to validate Chicago Socrata API connection and discover datasets
Run this before the main scraper to verify everything is working
"""

import os
import json
from sodapy import Socrata
from datetime import datetime

def test_socrata_connection():
    """Test basic connection to Chicago's Socrata API"""
    print("🔍 Testing Chicago Socrata API Connection\n")
    
    app_token = os.getenv('SOCRATA_APP_TOKEN')
    if app_token:
        print(f"✅ Using app token: {app_token[:8]}...")
    else:
        print("⚠️  No app token found (SOCRATA_APP_TOKEN). API will have rate limits.")
    
    try:
        # Initialize client
        client = Socrata("data.cityofchicago.org", app_token, timeout=30)
        print("✅ Socrata client initialized")
        
        # Test basic API call
        print("\n📊 Testing API with health dataset...")
        test_data = client.get("cjg8-dbka", limit=1)  # Chicago health clinics
        print(f"✅ API call successful, got {len(test_data)} records")
        
        if test_data:
            print("📋 Sample record fields:")
            for key in sorted(test_data[0].keys())[:10]:  # Show first 10 fields
                print(f"   • {key}")
        
        return client
        
    except Exception as e:
        print(f"❌ Connection failed: {e}")
        return None

def discover_mental_health_datasets(client):
    """Discover mental health related datasets"""
    print("\n🔍 Discovering Mental Health Datasets\n")
    
    search_terms = [
        "mental health", "behavioral health", "therapy", 
        "counseling", "psychiatric", "psychology", "clinic"
    ]
    
    all_discovered = []
    
    for term in search_terms:
        print(f"🔎 Searching for: '{term}'")
        try:
            results = client.datasets(q=term, limit=20)
            
            relevant = []
            for dataset in results:
                name = dataset.get('name', '').lower()
                description = dataset.get('description', '').lower()
                
                # Filter for health/mental health related
                if any(keyword in (name + ' ' + description) 
                      for keyword in ['health', 'mental', 'clinic', 'provider', 'service']):
                    relevant.append({
                        'id': dataset.get('id'),
                        'name': dataset.get('name'),
                        'description': dataset.get('description', '')[:100] + '...',
                        'rowCount': dataset.get('rowCount', 0),
                        'updatedAt': dataset.get('updatedAt', '')
                    })
            
            print(f"   Found {len(relevant)} relevant datasets")
            all_discovered.extend(relevant)
            
        except Exception as e:
            print(f"   ❌ Search failed: {e}")
    
    # Remove duplicates
    unique_datasets = {}
    for dataset in all_discovered:
        unique_datasets[dataset['id']] = dataset
    
    print(f"\n📈 Total unique datasets found: {len(unique_datasets)}")
    return list(unique_datasets.values())

def analyze_dataset(client, dataset_id, dataset_name):
    """Analyze a specific dataset's structure"""
    print(f"\n🔬 Analyzing Dataset: {dataset_name} ({dataset_id})")
    
    try:
        # Get metadata
        metadata = client.get_metadata(dataset_id)
        print(f"   Rows: {metadata.get('rowCount', 0):,}")
        print(f"   Last Updated: {metadata.get('rowsUpdatedAt', 'Unknown')}")
        
        # Get sample records
        sample_data = client.get(dataset_id, limit=3)
        if sample_data:
            print(f"   Sample Records: {len(sample_data)}")
            print("   Available Fields:")
            
            sample_record = sample_data[0]
            for field, value in sample_record.items():
                # Show field name and sample value (truncated)
                sample_val = str(value)[:50] if value else "None"
                print(f"      • {field}: {sample_val}")
        
        return True
        
    except Exception as e:
        print(f"   ❌ Analysis failed: {e}")
        return False

def check_known_datasets(client):
    """Check known mental health datasets"""
    print("\n📋 Checking Known Mental Health Datasets\n")
    
    known_datasets = [
        {
            'id': 'bmsk-6vg8',
            'name': 'Mental Health Providers',
            'description': 'Cook County mental health facilities'
        },
        {
            'id': 'cjg8-dbka',
            'name': 'Chicago Health Clinics', 
            'description': 'City of Chicago health clinics'
        },
        {
            'id': 'ykzf-rwq8',
            'name': 'Social Service Agencies',
            'description': 'Chicago social service providers'
        }
    ]
    
    available_datasets = []
    
    for dataset in known_datasets:
        print(f"🔍 Testing {dataset['name']} ({dataset['id']})")
        try:
            # Test access
            test_data = client.get(dataset['id'], limit=1)
            print(f"   ✅ Available - {len(test_data)} records accessible")
            available_datasets.append(dataset)
            
            # Quick field analysis
            if test_data:
                fields = list(test_data[0].keys())
                print(f"   📊 Fields: {len(fields)} ({', '.join(fields[:5])}, ...)")
                
        except Exception as e:
            print(f"   ❌ Not available: {e}")
    
    print(f"\n📈 Available datasets: {len(available_datasets)}/{len(known_datasets)}")
    return available_datasets

def generate_test_report(client, discovered_datasets, known_available):
    """Generate a test report"""
    print("\n📊 Generating Test Report\n")
    
    report = {
        'test_date': datetime.now().isoformat(),
        'api_connection': True,
        'app_token_used': bool(os.getenv('SOCRATA_APP_TOKEN')),
        'discovered_datasets': len(discovered_datasets),
        'known_datasets_available': len(known_available),
        'datasets': {
            'discovered': discovered_datasets,
            'known_available': known_available
        }
    }
    
    # Save report
    with open('socrata_api_test_report.json', 'w') as f:
        json.dump(report, f, indent=2)
    
    print("✅ Test report saved to: socrata_api_test_report.json")
    
    # Print summary
    print(f"📋 Summary:")
    print(f"   • API Connection: {'✅ Working' if report['api_connection'] else '❌ Failed'}")
    print(f"   • App Token: {'✅ Used' if report['app_token_used'] else '⚠️ Not used'}")
    print(f"   • Discovered Datasets: {report['discovered_datasets']}")
    print(f"   • Known Datasets Available: {report['known_datasets_available']}")
    
    if not report['app_token_used']:
        print("\n💡 Tip: Get a free Socrata app token at https://dev.socrata.com/register")
        print("   Set it as: export SOCRATA_APP_TOKEN=your_token_here")

def main():
    """Main test function"""
    print("🧪 Chicago Socrata API Test Suite")
    print("=" * 50)
    
    # Test connection
    client = test_socrata_connection()
    if not client:
        print("❌ Cannot proceed without API connection")
        return
    
    try:
        # Discover datasets
        discovered = discover_mental_health_datasets(client)
        
        # Check known datasets
        known_available = check_known_datasets(client)
        
        # Analyze top datasets
        print("\n🔬 Analyzing Top Discovered Datasets")
        for dataset in discovered[:3]:  # Analyze top 3
            analyze_dataset(client, dataset['id'], dataset['name'])
        
        # Generate report
        generate_test_report(client, discovered, known_available)
        
        print("\n🎉 Test completed successfully!")
        print("You can now run the main scraper: python3 chicago_data_scraper.py")
        
    except Exception as e:
        print(f"❌ Test failed: {e}")
    finally:
        client.close()

if __name__ == "__main__":
    main()
