//! Nutation in longitude and obliquity (Meeus, Chapter 22).
//!
//! We use a simplified IAU-1980 nutation model with the largest terms.

use libm::{sin, cos};

/// Mean obliquity of the ecliptic (ε₀) in radians, at time T (Julian centuries from J2000).
///
/// Meeus, eq. 22.2.
pub fn mean_obliquity(t: f64) -> f64 {
    let deg = core::f64::consts::PI / 180.0;
    // ε₀ = 23°26'21.448" - 46.8150"T - 0.00059"T² + 0.001813"T³
    let arcsec = 23.0 * 3600.0 + 26.0 * 60.0 + 21.448;
    let obliq = arcsec
        - 46.8150 * t
        - 0.00059 * t * t
        + 0.001813 * t * t * t;
    obliq * deg / 3600.0
}

/// Nutation in longitude (Δψ) and obliquity (Δε) in radians.
///
/// Simplified model: just the largest term (luni-solar nutation).
/// Full IAU-1980 has 106 terms; this single term captures ~93% of the effect.
pub fn nutation(t: f64) -> (f64, f64) {
    let deg = core::f64::consts::PI / 180.0;

    // Fundamental arguments (simplified) — only Ω is used for the largest term
    // Moon's ascending node longitude Ω
    let omega = (125.0445479 - 1934.1362891 * t) % 360.0 * deg;

    // Largest nutation term (from the IAU-1980 table, term 1):
    // Δψ = -17.20" * sin(Ω)
    // Δε =  9.20" * cos(Ω)
    let delta_psi = -17.20 * sin(omega) * deg / 3600.0;
    let delta_eps = 9.20 * cos(omega) * deg / 3600.0;

    (delta_psi, delta_eps)
}

/// True obliquity = mean obliquity + nutation in obliquity.
pub fn true_obliquity(t: f64) -> f64 {
    let (_, delta_eps) = nutation(t);
    mean_obliquity(t) + delta_eps
}
