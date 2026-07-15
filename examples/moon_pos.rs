//! Example binary: compute the Moon's position and illumination for a given date and observer.
//!
//! Usage: cargo run --example moon_pos -- --lat 40.7 --lon -74.0

use std::env;
use lunar_position::{ObserverPosition, moon_position, lunar_phase};

fn main() {
    let args: Vec<String> = env::args().collect();

    let lat: f64 = args.iter().position(|a| a == "--lat")
        .and_then(|i| args.get(i + 1))
        .map(|s| s.parse().unwrap_or(40.7))
        .unwrap_or(40.7);

    let lon: f64 = args.iter().position(|a| a == "--lon")
        .and_then(|i| args.get(i + 1))
        .map(|s| s.parse().unwrap_or(-74.0))
        .unwrap_or(-74.0);

    let observer = ObserverPosition::from_degrees(lat, lon, 0.0);

    // Default: 2024-07-21 10:17:00 UTC (full moon)
    let (year, month, day, hour, minute, second) = (2024, 7, 21, 10, 17, 0);

    let pos = moon_position(&observer, year, month, day, hour, minute, second);
    let phase = lunar_phase(lunar_position::julian::julian_day(
        &lunar_position::julian::DateTime::new(year, month, day, hour, minute, second)
    ));

    let az_deg = pos.azimuth * 180.0 / std::f64::consts::PI;
    let el_deg = pos.elevation * 180.0 / std::f64::consts::PI;
    let el_deg2 = phase.elongation * 180.0 / std::f64::consts::PI;
    let pa_deg = phase.position_angle * 180.0 / std::f64::consts::PI;
    let k_pct = phase.illuminated_fraction * 100.0;

    println!("Moon position for observer at ({lat}°, {lon}°)");
    println!("Date: {year}-{month:02}-{day:02} {hour:02}:{minute:02}:{second:02} UTC");
    println!();
    println!("Azimuth:   {az_deg:.2}° (from north, eastward)");
    println!("Elevation: {el_deg:.2}° above horizon");
    println!("Distance:  {:.0} km", pos.distance_km);
    println!();
    println!("Phase:       {:?}", phase.phase_name);
    println!("Elongation:   {el_deg2:.2}°");
    println!("Illuminated:  {k_pct:.1}%");
    println!("Position angle of bright limb: {pa_deg:.2}°");
    println!();

    // Also show the Meeus Example 47.a result
    let pos2 = lunar_position::geocentric_moon(lunar_position::julian::julian_day(
        &lunar_position::julian::DateTime::new(1992, 4, 12, 0, 0, 0)
    ));
    let lon2 = pos2.longitude * 180.0 / std::f64::consts::PI;
    let lat2 = pos2.latitude * 180.0 / std::f64::consts::PI;
    println!("Meeus Example 47.a (1992-04-12 00:00 UTC):");
    println!("  Longitude: {lon2:.6}° (expected: 133.162655°)");
    println!("  Latitude:  {lat2:.6}° (expected: -3.229126°)");
    println!("  Distance:  {:.1} km (expected: 368409.7 km)", pos2.distance_km);
}
