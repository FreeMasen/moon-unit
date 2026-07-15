//! Geocentric position of the Moon.
//!
//! Based on Meeus, *Astronomical Algorithms* (2nd ed.), Chapter 47.
//!
//! Periodic terms use **sine** for longitude and latitude, **cosine** for
//! distance, per the Meeus convention.

use libm::{sin, cos, floor};

use crate::julian::julian_century;
use crate::types::EclipticCoords;

const DEG2RAD: f64 = core::f64::consts::PI / 180.0;

struct LunarArguments {
    l_prime: f64,
    d: f64,
    m: f64,
    m_prime: f64,
    f: f64,
}

fn fundamental_arguments(t: f64) -> LunarArguments {
    let l_prime = 218.3164477
        + 481267.88123421 * t
        - 0.0015786 * t * t
        + t * t * t / 538_841.0
        - t * t * t * t / 65_940_000.0;

    let d = 297.8501921
        + 445267.1114034 * t
        - 0.0018819 * t * t
        + t * t * t / 545_868.0
        - t * t * t * t / 113_065_000.0;

    let m = 357.5291092
        + 35999.0502909 * t
        - 0.0001536 * t * t
        + t * t * t / 24_490_000.0;

    let m_prime = 134.9633964
        + 477198.8675055 * t
        + 0.0087414 * t * t
        + t * t * t / 69_699.0
        - t * t * t * t / 14_712_000.0;

    let f = 93.2720950
        + 483202.0175233 * t
        - 0.0036539 * t * t
        - t * t * t / 3_526_000.0
        + t * t * t * t / 863_310_000.0;

    LunarArguments {
        l_prime: l_prime * DEG2RAD,
        d: d * DEG2RAD,
        m: m * DEG2RAD,
        m_prime: m_prime * DEG2RAD,
        f: f * DEG2RAD,
    }
}

fn norm_angle(a: f64) -> f64 {
    let two_pi = 2.0 * core::f64::consts::PI;
    a - two_pi * floor(a / two_pi)
}

type Term = (f64, i32, i32, i32, i32);

/// Longitude periodic terms (Meeus Table 47.A), 25 largest.
/// Amplitude in microdegrees. Argument uses **sine**.
const LONGITUDE_TERMS: &[Term] = &[
    (6288774.0, 0, 0, 1, 0),
    (1274027.0, 2, 0, -1, 0),
    (658314.0, 2, 0, 0, 0),
    (213618.0, 0, 0, 2, 0),
    (-185116.0, 0, 1, 0, 0),
    (-114332.0, 0, 0, 0, 2),
    (58793.0, 2, 0, -2, 0),
    (57066.0, 2, -1, -1, 0),
    (53322.0, 2, 0, 1, 0),
    (45758.0, 2, -1, 0, 0),
    (-40923.0, 0, 1, -1, 0),
    (-34720.0, 1, 0, 0, 0),
    (-30383.0, 0, 1, 1, 0),
    (15327.0, 2, 0, 0, -2),
    (-12528.0, 0, 0, 1, 2),
    (10980.0, 0, 0, 1, -2),
    (10675.0, 4, 0, -1, 0),
    (10034.0, 0, 0, 3, 0),
    (8548.0, 4, 0, -2, 0),
    (-7888.0, 2, 1, -1, 0),
    (-6766.0, 2, 1, 0, 0),
    (-5163.0, 1, 0, -1, 0),
    (4987.0, 1, 1, 0, 0),
    (4036.0, 2, -1, 1, 0),
    (3994.0, 2, 0, 2, 0),
];

/// Distance periodic terms (Meeus Table 47.A), 25 largest.
/// Amplitude in meters. Argument uses **cosine**.
const DISTANCE_TERMS: &[Term] = &[
    (-20905355.0, 0, 0, 1, 0),
    (-3699111.0, 2, 0, -1, 0),
    (-2955968.0, 2, 0, 0, 0),
    (-569925.0, 0, 0, 2, 0),
    (48888.0, 0, 1, 0, 0),
    (-3149.0, 0, 0, 0, 2),
    (246158.0, 2, 0, -2, 0),
    (-152138.0, 2, -1, -1, 0),
    (-170733.0, 2, 0, 1, 0),
    (-204586.0, 2, -1, 0, 0),
    (-129620.0, 0, 1, -1, 0),
    (108743.0, 1, 0, 0, 0),
    (104755.0, 0, 1, 1, 0),
    (10321.0, 2, 0, 0, -2),
    (0.0, 0, 0, 1, 2),
    (79661.0, 0, 0, 1, -2),
    (-34782.0, 4, 0, -1, 0),
    (-23210.0, 0, 0, 3, 0),
    (-21636.0, 4, 0, -2, 0),
    (24208.0, 2, 1, -1, 0),
    (30824.0, 2, 1, 0, 0),
    (-8379.0, 1, 0, -1, 0),
    (-16675.0, 1, 1, 0, 0),
    (-12831.0, 2, -1, 1, 0),
    (-10445.0, 2, 0, 2, 0),
];

/// Latitude periodic terms (Meeus Table 47.B), 25 largest.
/// Amplitude in microdegrees. Argument uses **sine**.
const LATITUDE_TERMS: &[Term] = &[
    (5128122.0, 0, 0, 0, 1),
    (280602.0, 0, 0, 1, 1),
    (277693.0, 0, 0, 1, -1),
    (173237.0, 2, 0, 0, -1),
    (55413.0, 2, 0, -1, 1),
    (46271.0, 2, 0, -1, -1),
    (32573.0, 2, 0, 0, 1),
    (17198.0, 0, 0, 2, 1),
    (9266.0, 2, 0, 1, -1),
    (8822.0, 0, 0, 2, -1),
    (8216.0, 2, -1, 0, -1),
    (4324.0, 2, 0, -2, -1),
    (4200.0, 2, 0, 1, 1),
    (-3359.0, 2, 1, 0, -1),
    (2463.0, 2, -1, -1, 1),
    (2211.0, 2, -1, 0, 1),
    (2065.0, 2, -1, -1, -1),
    (-1870.0, 0, 1, -1, -1),
    (1828.0, 4, 0, -1, -1),
    (-1794.0, 0, 1, 0, 1),
    (-1749.0, 0, 0, 0, 3),
    (-1565.0, 0, 1, -1, 1),
    (-1491.0, 1, 0, 0, 1),
    (-1475.0, 0, 1, 1, 1),
    (-1410.0, 0, 1, 1, -1),
];

/// Evaluate periodic terms.
///
/// `use_sin = true` → sine (for longitude/latitude)
/// `use_sin = false` → cosine (for distance)
fn sum_terms(terms: &[Term], args: &LunarArguments, e: f64, use_sin: bool) -> f64 {
    let mut sum = 0.0;
    for &(amplitude, d_mult, m_mult, mp_mult, f_mult) in terms {
        let arg = d_mult as f64 * args.d
            + m_mult as f64 * args.m
            + mp_mult as f64 * args.m_prime
            + f_mult as f64 * args.f;

        let e_factor = match m_mult {
            0 => 1.0,
            1 | -1 => e,
            2 | -2 => e * e,
            _ => {
                let abs_m = if m_mult < 0 { -m_mult } else { m_mult };
                let mut result = 1.0;
                for _ in 0..abs_m {
                    result *= e;
                }
                result
            }
        };

        let trig = if use_sin { sin(arg) } else { cos(arg) };
        sum += amplitude * e_factor * trig;
    }
    sum
}

/// Compute the Moon's geocentric ecliptic position.
///
/// * `jd` — Julian Day
///
/// Returns [`EclipticCoords`] with longitude/latitude in radians, distance in km.
pub fn geocentric_moon(jd: f64) -> EclipticCoords {
    let t = julian_century(jd);
    let args = fundamental_arguments(t);

    let e = 1.0 - 0.002516 * t - 0.0000074 * t * t;

    // Periodic terms: longitude & latitude use sine, distance uses cosine
    let sigma_l = sum_terms(LONGITUDE_TERMS, &args, e, true);   // microdegrees
    let sigma_b = sum_terms(LATITUDE_TERMS, &args, e, true);    // microdegrees
    let sigma_r = sum_terms(DISTANCE_TERMS, &args, e, false);    // meters

    // Additive corrections (Meeus eq. 47.7)
    let a1 = (119.75 + 131.849 * t) * DEG2RAD;
    let a2 = (53.09 + 479264.290 * t) * DEG2RAD;
    let a3 = (313.45 + 481266.484 * t) * DEG2RAD;

    let l_double_prime = 3958.0 * sin(a1)
        + 1962.0 * sin(args.l_prime - args.f)
        + 318.0 * sin(a2);

    let b_double_prime = -2235.0 * sin(args.l_prime)
        + 382.0 * sin(a3)
        + 175.0 * sin(a1 - args.f)
        + 175.0 * sin(a1 + args.f)
        + 127.0 * sin(args.l_prime - args.m_prime)
        - 115.0 * sin(args.l_prime + args.m_prime);

    // Final longitude: L' + (ΣL + L'') / 1e6 degrees
    let longitude_deg = args.l_prime / DEG2RAD + (sigma_l + l_double_prime) / 1_000_000.0;
    let longitude = norm_angle(longitude_deg * DEG2RAD);

    // Final latitude: (ΣB + B'') / 1e6 degrees
    let latitude = (sigma_b + b_double_prime) / 1_000_000.0 * DEG2RAD;

    // Final distance: 385000.56 + ΣR / 1000 (meters → km)
    let distance_km = 385_000.56 + sigma_r / 1_000.0;

    EclipticCoords {
        longitude,
        latitude,
        distance_km,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::julian::DateTime;

    /// Meeus, Example 47.a: 1992-04-12 00:00 UTC
    ///
    /// Expected (full 60-term table, from PyMeeus):
    /// λ = 133.162655°  β = -3.229126°  Δ = 368409.7 km
    ///
    /// Note: 134.290° is L' (mean longitude), NOT the final geocentric longitude.
    #[test]
    fn test_meeus_example_47a() {
        let dt = DateTime::new(1992, 4, 12, 0, 0, 0);
        let jd = crate::julian::julian_day(&dt);
        let pos = geocentric_moon(jd);

        let lon_deg = pos.longitude * 180.0 / core::f64::consts::PI;
        let lat_deg = pos.latitude * 180.0 / core::f64::consts::PI;

        // With 25 terms, allow ~0.05° for longitude, ~0.3° for latitude, ~2000 km for distance
        assert!((lon_deg - 133.163).abs() < 0.05,
            "Longitude: expected ~133.163°, got {lon_deg:.3}°");
        assert!((lat_deg - (-3.229)).abs() < 0.3,
            "Latitude: expected ~-3.229°, got {lat_deg:.3}°");
        assert!((pos.distance_km - 368409.7).abs() < 2000.0,
            "Distance: expected ~368410 km, got {:.1} km", pos.distance_km);
    }

    /// Sanity: Moon distance should be 350,000–410,000 km.
    #[test]
    fn test_sanity_2024_full_moon() {
        let dt = DateTime::new(2024, 7, 21, 10, 17, 0);
        let jd = crate::julian::julian_day(&dt);
        let pos = geocentric_moon(jd);
        let lon_deg = pos.longitude * 180.0 / core::f64::consts::PI;
        assert!(lon_deg >= 0.0 && lon_deg < 360.0, "Longitude out of range: {lon_deg}°");
        assert!(pos.distance_km > 350_000.0 && pos.distance_km < 410_000.0,
            "Distance out of range: {} km", pos.distance_km);
    }
}
