//! Date/time types and Julian Day conversion.
//!
//! Based on Meeus, *Astronomical Algorithms*, Chapter 7.

/// A date and time in the Gregorian calendar, UTC.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DateTime {
    pub year: i32,
    pub month: u32,
    pub day: u32,
    /// Fractional day: 0.0 = midnight, 0.5 = noon.
    /// E.g. 14h 30m 00s = (14 + 30.0/60.0) / 24.0 = 0.604166...
    pub frac_day: f64,
}

impl DateTime {
    pub fn new(year: i32, month: u32, day: u32, hour: u32, minute: u32, second: u32) -> Self {
        let frac_day = (hour as f64 + minute as f64 / 60.0 + second as f64 / 3600.0) / 24.0;
        Self { year, month, day, frac_day }
    }

    /// Build from raw fractional hours (0.0–24.0).
    pub fn from_hours(year: i32, month: u32, day: u32, hours: f64) -> Self {
        Self { year, month, day, frac_day: hours / 24.0 }
    }
}

/// Compute the Julian Day Number from a Gregorian date/time.
///
/// Meeus, Chapter 7, page 61 (eq. 7.1).
///
/// Returns the Julian Period Day Number as a floating-point value
/// (e.g. 2000-01-01 12:00 UTC → JD 2451545.0).
pub fn julian_day(dt: &DateTime) -> f64 {
    let (year, month) = if dt.month <= 2 {
        (dt.year - 1, dt.month + 12)
    } else {
        (dt.year, dt.month)
    };

    let a = libm::floor(year as f64 / 100.0);
    let b = 2.0 - a + libm::floor(a / 4.0);

    libm::floor(365.25 * (year as f64 + 4716.0))
        + libm::floor(30.6001 * (month as f64 + 1.0))
        + dt.day as f64
        + b
        - 1524.5
        + dt.frac_day
}

/// Julian Century (T) measured from J2000.0 epoch (JD 2451545.0).
///
/// T = (JD - 2451545.0) / 36525.0
pub fn julian_century(jd: f64) -> f64 {
    (jd - 2_451_545.0) / 36_525.0
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 2000-01-01 12:00 UTC → JD 2451545.0 (J2000 epoch)
    #[test]
    fn test_j2000_epoch() {
        let dt = DateTime::new(2000, 1, 1, 12, 0, 0);
        let jd = julian_day(&dt);
        assert!((jd - 2_451_545.0).abs() < 1e-6,
            "J2000 epoch: expected 2451545.0, got {jd}");
    }

    /// 1999-01-01 00:00 UTC → JD 2451179.5
    #[test]
    fn test_1999_jan_1() {
        let dt = DateTime::new(1999, 1, 1, 0, 0, 0);
        let jd = julian_day(&dt);
        assert!((jd - 2_451_179.5).abs() < 1e-6,
            "1999-01-01 00:00: expected 2451179.5, got {jd}");
    }

    /// 2024-06-21 12:00 UTC → JD 2460483.0
    #[test]
    fn test_summer_solstice_2024() {
        let dt = DateTime::new(2024, 6, 21, 12, 0, 0);
        let jd = julian_day(&dt);
        assert!((jd - 2_460_483.0).abs() < 1e-6,
            "2024-06-21 12:00: expected 2460483.0, got {jd}");
    }

    #[test]
    fn test_julian_century_j2000() {
        let dt = DateTime::new(2000, 1, 1, 12, 0, 0);
        let jd = julian_day(&dt);
        let t = julian_century(jd);
        assert!(t.abs() < 1e-10, "J2000 T should be 0, got {t}");
    }
}
