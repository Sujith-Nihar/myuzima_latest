use std::collections::HashMap;
use std::f64::consts::PI;

/// Coordinates (latitude, longitude)
#[derive(Debug, Clone, Copy)]
pub struct Coordinates {
    pub lat: f64,
    pub lng: f64,
}

/// Calculate distance between two coordinates using the Haversine formula
pub fn haversine_distance(coord1: Coordinates, coord2: Coordinates) -> f64 {
    let earth_radius = 3959.0; // Earth radius in miles
    
    let lat1_rad = coord1.lat * PI / 180.0;
    let lat2_rad = coord2.lat * PI / 180.0;
    let delta_lat = (coord2.lat - coord1.lat) * PI / 180.0;
    let delta_lng = (coord2.lng - coord1.lng) * PI / 180.0;
    
    let a = (delta_lat / 2.0).sin().powi(2) +
            lat1_rad.cos() * lat2_rad.cos() * (delta_lng / 2.0).sin().powi(2);
    let c = 2.0 * a.sqrt().atan2((1.0 - a).sqrt());
    
    earth_radius * c
}

/// Get coordinates for Chicago area zip codes
/// This is a simplified lookup table for major Chicago zip codes
pub fn get_chicago_zipcode_coordinates() -> HashMap<&'static str, Coordinates> {
    let mut coords = HashMap::new();
    
    // Downtown Chicago
    coords.insert("60601", Coordinates { lat: 41.8781, lng: -87.6298 });
    coords.insert("60602", Coordinates { lat: 41.8781, lng: -87.6298 });
    coords.insert("60603", Coordinates { lat: 41.8781, lng: -87.6298 });
    coords.insert("60604", Coordinates { lat: 41.8781, lng: -87.6298 });
    coords.insert("60605", Coordinates { lat: 41.8708, lng: -87.6505 });
    coords.insert("60606", Coordinates { lat: 41.8781, lng: -87.6298 });
    coords.insert("60607", Coordinates { lat: 41.8781, lng: -87.6298 });
    coords.insert("60608", Coordinates { lat: 41.8550, lng: -87.6563 });
    coords.insert("60609", Coordinates { lat: 41.8097, lng: -87.6767 });
    coords.insert("60610", Coordinates { lat: 41.8939, lng: -87.6342 });
    coords.insert("60611", Coordinates { lat: 41.8939, lng: -87.6342 });
    coords.insert("60612", Coordinates { lat: 41.8781, lng: -87.6714 });
    coords.insert("60613", Coordinates { lat: 41.9536, lng: -87.6500 });
    coords.insert("60614", Coordinates { lat: 41.9217, lng: -87.6434 });
    coords.insert("60615", Coordinates { lat: 41.7986, lng: -87.5986 });
    coords.insert("60616", Coordinates { lat: 41.8550, lng: -87.6207 });
    coords.insert("60617", Coordinates { lat: 41.7275, lng: -87.5564 });
    coords.insert("60618", Coordinates { lat: 41.9217, lng: -87.7073 });
    coords.insert("60619", Coordinates { lat: 41.7444, lng: -87.6061 });
    coords.insert("60620", Coordinates { lat: 41.7444, lng: -87.6654 });
    coords.insert("60621", Coordinates { lat: 41.7903, lng: -87.6445 });
    coords.insert("60622", Coordinates { lat: 41.8939, lng: -87.6761 });
    coords.insert("60623", Coordinates { lat: 41.8550, lng: -87.7073 });
    coords.insert("60624", Coordinates { lat: 41.8781, lng: -87.7261 });
    coords.insert("60625", Coordinates { lat: 41.9728, lng: -87.7073 });
    coords.insert("60626", Coordinates { lat: 42.0100, lng: -87.6731 });
    coords.insert("60628", Coordinates { lat: 41.6944, lng: -87.6061 });
    coords.insert("60629", Coordinates { lat: 41.7736, lng: -87.7073 });
    coords.insert("60630", Coordinates { lat: 41.9728, lng: -87.7261 });
    coords.insert("60631", Coordinates { lat: 41.9878, lng: -87.7584 });
    coords.insert("60632", Coordinates { lat: 41.8097, lng: -87.7261 });
    coords.insert("60633", Coordinates { lat: 41.6944, lng: -87.6445 });
    coords.insert("60634", Coordinates { lat: 41.9217, lng: -87.7584 });
    coords.insert("60636", Coordinates { lat: 41.7444, lng: -87.7261 });
    coords.insert("60637", Coordinates { lat: 41.7903, lng: -87.5986 });
    coords.insert("60638", Coordinates { lat: 41.7903, lng: -87.7261 });
    coords.insert("60639", Coordinates { lat: 41.9217, lng: -87.7261 });
    coords.insert("60640", Coordinates { lat: 41.9536, lng: -87.6731 });
    coords.insert("60641", Coordinates { lat: 41.9536, lng: -87.7261 });
    coords.insert("60642", Coordinates { lat: 41.8939, lng: -87.6761 });
    coords.insert("60643", Coordinates { lat: 41.7444, lng: -87.6654 });
    coords.insert("60644", Coordinates { lat: 41.8781, lng: -87.7584 });
    coords.insert("60645", Coordinates { lat: 41.7736, lng: -87.6445 });
    coords.insert("60646", Coordinates { lat: 41.9878, lng: -87.7261 });
    coords.insert("60647", Coordinates { lat: 41.9217, lng: -87.6761 });
    coords.insert("60649", Coordinates { lat: 41.7444, lng: -87.6061 });
    coords.insert("60651", Coordinates { lat: 41.8781, lng: -87.7261 });
    coords.insert("60652", Coordinates { lat: 41.8097, lng: -87.6767 });
    coords.insert("60653", Coordinates { lat: 41.7986, lng: -87.6445 });
    coords.insert("60654", Coordinates { lat: 41.8939, lng: -87.6342 });
    coords.insert("60655", Coordinates { lat: 41.6944, lng: -87.6654 });
    coords.insert("60656", Coordinates { lat: 41.9536, lng: -87.7584 });
    coords.insert("60657", Coordinates { lat: 41.9536, lng: -87.6500 });
    coords.insert("60659", Coordinates { lat: 42.0100, lng: -87.6731 });
    coords.insert("60660", Coordinates { lat: 41.9728, lng: -87.6500 });
    coords.insert("60661", Coordinates { lat: 41.8781, lng: -87.6298 });
    coords.insert("60664", Coordinates { lat: 41.8781, lng: -87.6298 });
    coords.insert("60666", Coordinates { lat: 41.8781, lng: -87.6298 });
    coords.insert("60707", Coordinates { lat: 41.8781, lng: -87.8073 }); // Elmwood Park
    coords.insert("60804", Coordinates { lat: 41.8364, lng: -87.5225 }); // Cicero
    
    coords
}

/// Get coordinates for a zip code, with fallback to Chicago center
pub fn get_coordinates_for_zipcode(zipcode: &str) -> Coordinates {
    let coord_map = get_chicago_zipcode_coordinates();
    coord_map.get(zipcode).copied().unwrap_or(
        // Default to Chicago center (Loop area)
        Coordinates { lat: 41.8781, lng: -87.6298 }
    )
}

/// Calculate distance between two zip codes
pub fn distance_between_zipcodes(zip1: &str, zip2: &str) -> Option<f64> {
    let coord1 = get_coordinates_for_zipcode(zip1);
    let coord2 = get_coordinates_for_zipcode(zip2);
    Some(haversine_distance(coord1, coord2))
}

/// Convert distance to a scoring factor (closer = higher score)
pub fn distance_to_score(distance_miles: f64) -> f64 {
    if distance_miles <= 2.0 {
        1.0 // Very close
    } else if distance_miles <= 5.0 {
        0.9 // Close
    } else if distance_miles <= 10.0 {
        0.7 // Moderate distance
    } else if distance_miles <= 20.0 {
        0.5 // Far
    } else {
        0.3 // Very far
    }
}

/// Format distance for display
pub fn format_distance(distance_miles: f64) -> String {
    if distance_miles < 1.0 {
        format!("{:.1} mi", distance_miles)
    } else if distance_miles < 10.0 {
        format!("{:.1} mi", distance_miles)
    } else {
        format!("{:.0} mi", distance_miles)
    }
}
