//! Lunar illumination and phase calculations.
//!
//! Based on Meeus, *Astronomical Algorithms* (2nd ed.), Chapter 46.
//!
//! The illuminated fraction of the Moon's disk is:
//!
//! ```text
//! k = (1 + cos i) / 2
//! ```
//!
//! where `i` is the phase angle (the angle at the Moon in the
//! Sun–Moon–Earth triangle). The phase angle is derived from the
//! Moon's elongation from the Sun and the distances involved.

use libm::{sin, cos, acos, sqrt, atan2, floor};

use crate::julian::julian_day;
use crate::moon::geocentric_moon;
use crate::sun::{geocentric_sun, sun_distance_au};

const AU_KM: f64 = 149_597_870.7;

/// Lunar phase information.
#[derive(Debug, Clone, Copy)]
pub struct LunarPhase {
    /// Elongation of the Moon from the Sun in radians (0 = new, π = full).
    pub elongation: f64,
    /// Phase angle i in radians (angle at the Moon: Sun–Moon–Earth).
    pub phase_angle: f64,
    /// Illuminated fraction of the Moon's disk (0.0 = new, 1.0 = full).
    pub illuminated_fraction: f64,
    /// Position angle of the bright limb's midpoint, in radians from north.
    pub position_angle: f64,
    /// Human-readable phase name.
    pub phase_name: PhaseName,
}

/// Named lunar phases.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PhaseName {
    NewMoon,
    WaxingCrescent,
    FirstQuarter,
    WaxingGibbous,
    FullMoon,
    WaningGibbous,
    LastQuarter,
    WaningCrescent,
}

impl PhaseName {
    /// Determine the phase name from the elongation (radians) and
    /// whether the Moon is waxing (elongation increasing).
    fn from_elongation(elongation: f64, waxing: bool) -> Self {
        let el_deg = elongation * 180.0 / core::f64::consts::PI;

        // Normalize to [0, 360)
        let el = ((el_deg % 360.0) + 360.0) % 360.0;

        match el {
            d if !(22.5..337.5).contains(&d) => PhaseName::NewMoon,
            d if d < 67.5 => {
                if waxing { PhaseName::WaxingCrescent } else { PhaseName::WaningCrescent }
            }
            d if d < 112.5 => {
                if waxing { PhaseName::FirstQuarter } else { PhaseName::LastQuarter }
            }
            d if d < 157.5 => {
                if waxing { PhaseName::WaxingGibbous } else { PhaseName::WaningGibbous }
            }
            d if d < 202.5 => PhaseName::FullMoon,
            d if d < 247.5 => {
                if waxing { PhaseName::WaxingGibbous } else { PhaseName::WaningGibbous }
            }
            d if d < 292.5 => {
                if waxing { PhaseName::FirstQuarter } else { PhaseName::LastQuarter }
            }
            d if d < 337.5 => {
                if waxing { PhaseName::WaxingCrescent } else { PhaseName::WaningCrescent }
            }
            _ => PhaseName::NewMoon, // unreachable
        }
    }
}

/// Compute the Moon's phase and illumination.
///
/// * `jd` — Julian Day
///
/// Returns [`LunarPhase`] with elongation, phase angle, illuminated
/// fraction, position angle, and phase name.
pub fn lunar_phase(jd: f64) -> LunarPhase {
    // Moon's geocentric ecliptic position
    let moon = geocentric_moon(jd);
    let moon_lon = moon.longitude;
    let moon_dist_km = moon.distance_km;

    // Sun's geocentric ecliptic position
    let sun = geocentric_sun(jd);
    let sun_lon = sun.longitude;
    let sun_dist_au = sun_distance_au(jd);

    // Elongation: angle between Sun and Moon as seen from Earth
    let cos_elong = cos(moon_lon - sun_lon);
    let elongation = acos(cos_elong.clamp(-1.0, 1.0));

    // Phase angle i: angle at the Moon in the Sun-Moon-Earth triangle
    // Using the law of cosines:
    //   cos i = (r² + Δ² - R²) / (2 · r · Δ)
    // where:
    //   r = Moon-Earth distance (km)
    //   R = Sun-Earth distance (km)
    //   Δ = Sun-Moon distance (km)
    //
    // But Δ (Sun-Moon distance) ≈ R (Sun-Earth distance) since r << R.
    // So we can use the simpler formula:
    //   cos i = (r - R · cos(elongation)) / Δ
    //   where Δ ≈ sqrt(R² + r² - 2·R·r·cos(elongation))
    //
    // Even simpler (Meeus ch. 46): when r << R, the phase angle is:
    //   i ≈ 180° - elongation
    // But for the Moon, r/R ≈ 0.0026, so the correction is small.
    // We use the proper triangle formula for accuracy.

    // Moon-Earth distance in AU
    let r_au = moon_dist_km / AU_KM;

    // Sun-Moon distance Δ (in AU) via law of cosines
    let delta_au = sqrt(sun_dist_au * sun_dist_au + r_au * r_au
        - 2.0 * sun_dist_au * r_au * cos_elong);

    // Phase angle via law of cosines
    // cos i = (r² + Δ² - R²) / (2 · r · Δ)  — all in AU
    let cos_i = (r_au * r_au + delta_au * delta_au - sun_dist_au * sun_dist_au)
        / (2.0 * r_au * delta_au);
    let phase_angle = acos(cos_i.clamp(-1.0, 1.0));

    // Illuminated fraction
    let illuminated_fraction = (1.0 + cos(phase_angle)) / 2.0;

    // Position angle of the bright limb
    // (the angle of the midpoint of the illuminated limb, measured from north)
    // PA = atan2(sin(sun_lon - moon_lon), cos(sun_lon - moon_lon)) ... simplified
    // More precisely from Meeus ch. 46:
    //   tan(chi) = cos(sun_lon - moon_lon) / ... but we need ecliptic latitudes too
    // For simplicity (both near the ecliptic):
    let position_angle = atan2(
        sin(sun_lon - moon_lon),
        cos(sun_lon - moon_lon),
    );

    // Determine if waxing (Moon east of Sun → elongation increasing)
    let diff = moon_lon - sun_lon;
    let two_pi = 2.0 * core::f64::consts::PI;
    let diff_norm = diff - two_pi * floor(diff / two_pi);
    let waxing = diff_norm < core::f64::consts::PI;

    let phase_name = PhaseName::from_elongation(elongation, waxing);

    LunarPhase {
        elongation,
        phase_angle,
        illuminated_fraction,
        position_angle,
        phase_name,
    }
}

/// Convenience function: compute the Moon's illuminated fraction for a UTC date/time.
pub fn illuminated_fraction(
    year: i32, month: u32, day: u32,
    hour: u32, minute: u32, second: u32,
) -> f64 {
    let dt = crate::julian::DateTime::new(year, month, day, hour, minute, second);
    let jd = julian_day(&dt);
    lunar_phase(jd).illuminated_fraction
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::julian::DateTime;

    /// New moon: elongation ≈ 0°, illuminated fraction ≈ 0
    /// 2024-04-08 18:21 UTC was a new moon (also a total solar eclipse)
    #[test]
    fn test_new_moon() {
        let dt = DateTime::new(2024, 4, 8, 18, 21, 0);
        let jd = crate::julian::julian_day(&dt);
        let phase = lunar_phase(jd);

        let el_deg = phase.elongation * 180.0 / core::f64::consts::PI;
        assert!(el_deg < 5.0, "New moon elongation should be ~0°, got {el_deg:.2}°");
        assert!(phase.illuminated_fraction < 0.02,
            "New moon illumination should be ~0, got {}", phase.illuminated_fraction);
        assert_eq!(phase.phase_name, PhaseName::NewMoon);
    }

    /// Full moon: elongation ≈ 180°, illuminated fraction ≈ 1
    /// 2024-07-21 10:17 UTC was a full moon
    #[test]
    fn test_full_moon() {
        let dt = DateTime::new(2024, 7, 21, 10, 17, 0);
        let jd = crate::julian::julian_day(&dt);
        let phase = lunar_phase(jd);

        let el_deg = phase.elongation * 180.0 / core::f64::consts::PI;
        assert!((el_deg - 180.0).abs() < 5.0,
            "Full moon elongation should be ~180°, got {el_deg:.2}°");
        assert!(phase.illuminated_fraction > 0.98,
            "Full moon illumination should be ~1, got {}", phase.illuminated_fraction);
        assert_eq!(phase.phase_name, PhaseName::FullMoon);
    }

    /// First quarter: elongation ≈ 90°, illuminated fraction ≈ 0.5
    /// 2024-07-27 ~20:00 UTC was first quarter
    #[test]
    fn test_first_quarter() {
        let dt = DateTime::new(2024, 7, 27, 20, 0, 0);
        let jd = crate::julian::julian_day(&dt);
        let phase = lunar_phase(jd);

        let el_deg = phase.elongation * 180.0 / core::f64::consts::PI;
        assert!((el_deg - 90.0).abs() < 5.0,
            "First quarter elongation should be ~90°, got {el_deg:.2}°");
        assert!((phase.illuminated_fraction - 0.5).abs() < 0.05,
            "First quarter illumination should be ~0.5, got {}", phase.illuminated_fraction);
    }

    /// Illuminated fraction should always be in [0, 1].
    #[test]
    fn test_illumination_range() {
        for day in 1..=28 {
            let dt = DateTime::new(2024, 7, day, 12, 0, 0);
            let jd = crate::julian::julian_day(&dt);
            let k = lunar_phase(jd).illuminated_fraction;
            assert!(k >= 0.0 && k <= 1.0, "Illumination out of [0,1] on day {day}: {k}");
        }
    }
}
