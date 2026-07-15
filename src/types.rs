//! Core types for the lunar position calculator.

use crate::julian::DateTime;

/// Observer's geographic position on Earth.
#[derive(Debug, Clone, Copy)]
pub struct ObserverPosition {
    /// Latitude in radians (positive = north, negative = south).
    pub latitude: f64,
    /// Longitude in radians (positive = east, negative = west).
    pub longitude: f64,
    /// Elevation above sea level in meters.
    pub elevation_m: f64,
}

impl ObserverPosition {
    /// Create from degrees. Latitude: -90..90, Longitude: -180..180.
    pub fn from_degrees(lat_deg: f64, lon_deg: f64, elevation_m: f64) -> Self {
        Self {
            latitude: lat_deg.to_radians(),
            longitude: lon_deg.to_radians(),
            elevation_m,
        }
    }
}

/// Ecliptic coordinates (geocentric or topocentric).
#[derive(Debug, Clone, Copy)]
pub struct EclipticCoords {
    /// Ecliptic longitude in radians.
    pub longitude: f64,
    /// Ecliptic latitude in radians.
    pub latitude: f64,
    /// Distance from Earth's center in kilometers.
    pub distance_km: f64,
}

/// Equatorial coordinates (right ascension / declination).
#[derive(Debug, Clone, Copy)]
pub struct EquatorialCoords {
    /// Right ascension in radians.
    pub right_ascension: f64,
    /// Declination in radians.
    pub declination: f64,
    /// Distance from Earth's center in kilometers.
    pub distance_km: f64,
}

/// Horizontal coordinates (azimuth / elevation) for a specific observer.
#[derive(Debug, Clone, Copy)]
pub struct LunarPosition {
    /// Azimuth in radians, measured from north, increasing eastward (0 = N, π/2 = E, π = S, 3π/2 = W).
    pub azimuth: f64,
    /// Elevation (altitude) in radians above the horizon.
    pub elevation: f64,
    /// Geocentric distance of the Moon in kilometers.
    pub distance_km: f64,
}

/// Input bundle: observer + date/time.
#[derive(Debug, Clone, Copy)]
pub struct Observation {
    pub observer: ObserverPosition,
    pub datetime: DateTime,
}
