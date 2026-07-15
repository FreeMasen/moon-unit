//! Geocentric position of the Sun (simplified).
//!
//! Based on Meeus, *Astronomical Algorithms* (2nd ed.), Chapter 25.
//!
//! This is a simplified solar position algorithm sufficient for computing
//! the Moon's phase angle and illuminated fraction. For high-accuracy
//! solar coordinates, use the full VSOP87 series.

use libm::{sin, cos};

use crate::julian::julian_century;
use crate::types::EclipticCoords;

const DEG2RAD: f64 = core::f64::consts::PI / 180.0;

/// Compute the Sun's geocentric ecliptic position (longitude, latitude ≈ 0, distance).
///
/// Uses the simplified algorithm from Meeus, Chapter 25.
///
/// * `jd` — Julian Day
///
/// Returns [`EclipticCoords`] with longitude in radians, latitude ≈ 0,
/// distance in **astronomical units** (not km).
pub fn geocentric_sun(jd: f64) -> EclipticCoords {
    let t = julian_century(jd);

    // Mean longitude of the Sun (degrees)
    let l0 = 280.46646 + 36000.76983 * t;

    // Mean anomaly of the Sun (degrees)
    let m = 357.52911 + 35999.05029 * t - 0.0001537 * t * t;
    let m_rad = m * DEG2RAD;

    // Equation of center C (degrees)
    let c = (1.914602 - 0.004817 * t - 0.000014 * t * t) * sin(m_rad)
        + (0.019993 - 0.000101 * t) * sin(2.0 * m_rad)
        + 0.000289 * sin(3.0 * m_rad);

    // True longitude of the Sun (degrees, normalized to [0, 360))
    let lon_deg = (l0 + c) % 360.0;
    let lon_deg = if lon_deg < 0.0 { lon_deg + 360.0 } else { lon_deg };

    // Sun's distance from Earth in AU
    // R = 1.000001018 * (1 - e²) / (1 + e * cos(true_anomaly))
    // where e = 0.016708634 - 0.000042037*T - 0.0000001267*T²
    let e = 0.016708634 - 0.000042037 * t - 0.0000001267 * t * t;
    let true_anomaly = m_rad + c * DEG2RAD;
    let r_au = (1.0 - e * e) / (1.0 + e * cos(true_anomaly));

    EclipticCoords {
        longitude: lon_deg * DEG2RAD,
        latitude: 0.0, // Sun's ecliptic latitude is always < 0.0003°, negligible
        distance_km: r_au * 149_597_870.7, // Convert AU to km for consistency
    }
}

/// Sun's distance from Earth in astronomical units.
pub fn sun_distance_au(jd: f64) -> f64 {
    let t = julian_century(jd);
    let m = (357.52911 + 35999.05029 * t) * DEG2RAD;
    let c = 1.914602 * sin(m) + 0.019993 * sin(2.0 * m) + 0.000289 * sin(3.0 * m);
    let e = 0.016708634 - 0.000042037 * t;
    let true_anomaly = m + c * DEG2RAD;
    (1.0 - e * e) / (1.0 + e * cos(true_anomaly))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::julian::DateTime;

    /// Around the 2024-07-21 full moon, the Sun should be at ~298° ecliptic longitude
    /// (Cancer/Leo boundary). This is a sanity check, not a precision test.
    #[test]
    fn test_sun_longitude_range() {
        let dt = DateTime::new(2024, 7, 21, 10, 17, 0);
        let jd = crate::julian::julian_day(&dt);
        let sun = geocentric_sun(jd);
        let lon_deg = sun.longitude * 180.0 / core::f64::consts::PI;
        assert!(lon_deg >= 0.0 && lon_deg < 360.0, "Sun longitude out of range: {lon_deg}°");
        // July 21 → Sun should be around 119° (Cancer)
        assert!((lon_deg - 119.0).abs() < 3.0, "Sun longitude expected ~119°, got {lon_deg:.1}°");
    }

    /// Sun's distance should be close to 1 AU (0.983–1.017 AU range).
    #[test]
    fn test_sun_distance_range() {
        let dt = DateTime::new(2024, 1, 4, 0, 0, 0); // Earth perihelion ~Jan 3
        let jd = crate::julian::julian_day(&dt);
        let r = sun_distance_au(jd);
        assert!(r > 0.98 && r < 1.02, "Sun distance out of range: {r} AU");
    }
}
