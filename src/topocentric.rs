//! Topocentric correction and coordinate conversion.
//!
//! Converts geocentric ecliptic coordinates to topocentric horizontal
//! coordinates (azimuth / elevation) for a given observer on Earth.

use libm::{sin, cos, atan2, asin};

use crate::julian::{julian_day, julian_century};
use crate::moon::geocentric_moon;
use crate::nutation::{nutation, true_obliquity};
use crate::types::{ObserverPosition, LunarPosition, EclipticCoords, EquatorialCoords};

/// Earth equatorial radius in kilometers (WGS-84).
const EARTH_R_KM: f64 = 6378.137;

/// Sidereal time at Greenwich in radians, at the given Julian Day.
///
/// Meeus, eq. 12.4 (simplified).
fn greenwich_sidereal_time(jd: f64) -> f64 {
    let deg = core::f64::consts::PI / 180.0;

    // GMST = 280.46061837° + 360.98564736629° * (JD - 2451545.0)
    let gmst = 280.46061837 + 360.98564736629 * (jd - 2_451_545.0);
    (gmst % 360.0) * deg
}

/// Convert ecliptic coordinates to equatorial coordinates (right ascension / declination).
///
/// Uses the true obliquity of the ecliptic.
pub fn ecliptic_to_equatorial(
    ecl: &EclipticCoords,
    jd: f64,
) -> EquatorialCoords {
    let t = julian_century(jd);
    let eps = true_obliquity(t);
    let (delta_psi, _) = nutation(t);

    // Apply nutation in longitude to the ecliptic longitude
    let lon = ecl.longitude + delta_psi;

    let sin_beta = sin(ecl.latitude);
    let cos_beta = cos(ecl.latitude);
    let sin_lon = sin(lon);
    let cos_lon = cos(lon);
    let sin_eps = sin(eps);
    let cos_eps = cos(eps);

    let ra = atan2(sin_lon * cos_eps - (sin_beta / cos_beta) * sin_eps, cos_lon);
    let dec = asin(sin_beta * cos_eps + cos_beta * sin_eps * sin_lon);

    EquatorialCoords {
        right_ascension: ra,
        declination: dec,
        distance_km: ecl.distance_km,
    }
}

/// Compute geocentric parallax correction and convert to topocentric equatorial coords.
///
/// Meeus, eq. 40.1–40.4 (simplified for the Moon).
fn topocentric_equatorial(
    eq: &EquatorialCoords,
    observer: &ObserverPosition,
    jd: f64,
) -> EquatorialCoords {
    // Parallax in right ascension and declination
    // Earth radius in Earth equatorial radii
    let rho_sin_phi = {
        // Geocentric coordinates of the observer
        let sin_lat = sin(observer.latitude);
        let cos_lat = cos(observer.latitude);
        // Approximate geocentric latitude correction (ignore flattening for now)
        // ρ cos φ' ≈ cos φ (good to ~0.1% for small elevations)
        // ρ sin φ' ≈ sin φ
        (sin_lat, cos_lat)
    };

    let gmst = greenwich_sidereal_time(jd);

    // Local sidereal time = GMST + observer longitude
    let lst = gmst + observer.longitude;

    // Hour angle H = LST - α
    let h = lst - eq.right_ascension;

    // Parallax: the Moon's distance in Earth radii
    let dist_earth_radii = eq.distance_km / EARTH_R_KM;

    // Parallax angle π ≈ asin(1/d) in radians (equatorial horizontal parallax)
    let parallax = asin(1.0 / dist_earth_radii);

    // Topocentric corrections (Meeus, eq. 40.1)
    let sin_h = sin(h);
    let cos_h = cos(h);
    let sin_dec = sin(eq.declination);
    let cos_dec = {
        let c = cos(eq.declination);
        if c.abs() < 1e-15 { 1e-15 } else { c }
    };

    let (rho_s, rho_c) = rho_sin_phi;

    // Δα = -π * ρ cos φ' * sin H / cos δ
    let delta_alpha = -parallax * rho_c * sin_h / cos_dec;

    // Topocentric right ascension
    let ra_topo = eq.right_ascension + delta_alpha;

    // Δδ = π * (ρ cos φ' * sin δ * cos H - ρ sin φ' * cos δ)
    let delta_dec = parallax * (rho_c * sin_dec * cos_h - rho_s * cos_dec);

    // Topocentric declination
    let dec_topo = eq.declination + delta_dec;

    EquatorialCoords {
        right_ascension: ra_topo,
        declination: dec_topo,
        distance_km: eq.distance_km,
    }
}

/// Convert equatorial coordinates (hour angle, declination) to horizontal
/// coordinates (azimuth, elevation) for the observer.
fn equatorial_to_horizontal(
    h: f64,       // hour angle (radians)
    dec: f64,     // declination (radians)
    lat: f64,     // observer latitude (radians)
) -> (f64, f64) {
    let sin_h = sin(h);
    let cos_h = cos(h);
    let sin_dec = sin(dec);
    let cos_dec = cos(dec);
    let sin_lat = sin(lat);
    let cos_lat = cos(lat);

    // Altitude: sin h_alt = sin φ sin δ + cos φ cos δ cos H
    let sin_alt = sin_lat * sin_dec + cos_lat * cos_dec * cos_h;
    let alt = asin(sin_alt);

    // Azimuth: tan A = -sin H / (cos φ tan δ - sin φ cos H)
    let cos_alt = cos(alt);
    let az = if cos_alt.abs() > 1e-15 {
        atan2(
            -sin_h * cos_dec,
            sin_lat * cos_dec * cos_h - cos_lat * sin_dec,
        )
    } else {
        0.0 // zenith or nadir — azimuth undefined
    };

    // Normalize azimuth to [0, 2π)
    let two_pi = 2.0 * core::f64::consts::PI;
    let az_norm = if az < 0.0 { az + two_pi } else { az };

    (az_norm, alt)
}

/// Main entry point: compute the Moon's position in the sky for an observer.
///
/// * `observer` — Geographic position on Earth
/// * `year, month, day, hour, minute, second` — UTC date/time
///
/// Returns [`LunarPosition`] with azimuth (from north, eastward) and
/// elevation in radians, plus geocentric distance in km.
pub fn moon_position(
    observer: &ObserverPosition,
    year: i32, month: u32, day: u32,
    hour: u32, minute: u32, second: u32,
) -> LunarPosition {
    let dt = crate::julian::DateTime::new(year, month, day, hour, minute, second);
    let jd = julian_day(&dt);

    // Step 1: Geocentric ecliptic position
    let ecl = geocentric_moon(jd);

    // Step 2: Convert to equatorial (apply nutation + obliquity)
    let eq = ecliptic_to_equatorial(&ecl, jd);

    // Step 3: Apply topocentric parallax correction
    let eq_topo = topocentric_equatorial(&eq, observer, jd);

    // Step 4: Convert to horizontal coordinates
    let gmst = greenwich_sidereal_time(jd);
    let lst = gmst + observer.longitude;
    let h = lst - eq_topo.right_ascension;

    let (azimuth, elevation) = equatorial_to_horizontal(h, eq_topo.declination, observer.latitude);

    LunarPosition {
        azimuth,
        elevation,
        distance_km: ecl.distance_km,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The Moon should never be more than ~90° from the zenith for any observer
    /// (i.e. elevation between -90° and +90°, azimuth 0–360°).
    #[test]
    fn test_moon_position_ranges() {
        let observer = ObserverPosition::from_degrees(40.0, -74.0, 0.0); // ~New York
        let pos = moon_position(&observer, 2024, 7, 21, 10, 17, 0);

        let az_deg = pos.azimuth * 180.0 / core::f64::consts::PI;
        let el_deg = pos.elevation * 180.0 / core::f64::consts::PI;

        assert!(az_deg >= 0.0 && az_deg < 360.0, "Azimuth out of range: {az_deg}°");
        assert!(el_deg >= -90.0 && el_deg <= 90.0, "Elevation out of range: {el_deg}°");
    }

    /// Two observers far apart should see the moon at different positions.
    #[test]
    fn test_observers_apart_differ() {
        let ny = ObserverPosition::from_degrees(40.0, -74.0, 0.0);
        let tokyo = ObserverPosition::from_degrees(35.0, 139.0, 0.0);

        let pos_ny = moon_position(&ny, 2024, 7, 21, 12, 0, 0);
        let pos_tokyo = moon_position(&tokyo, 2024, 7, 21, 12, 0, 0);

        let az_ny = pos_ny.azimuth;
        let az_tokyo = pos_tokyo.azimuth;

        // The azimuths should differ by more than 10°
        let diff = (az_ny - az_tokyo).abs();
        let diff = if diff > core::f64::consts::PI { 2.0 * core::f64::consts::PI - diff } else { diff };
        assert!(diff > 0.17, "Azimuths too similar: NY={az_ny:.4}, Tokyo={az_tokyo:.4}");
    }

    /// GMST should be in [0, 2π)
    #[test]
    fn test_gmst_range() {
        let gmst = greenwich_sidereal_time(2_451_545.0); // J2000
        assert!(gmst >= 0.0 && gmst < 2.0 * core::f64::consts::PI,
            "GMST out of range: {gmst}");
    }
}
