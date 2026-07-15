#![no_std]

//! Lunar position calculator for `no_std` environments.
//!
//! Uses the algorithm from Jean Meeus, *Astronomical Algorithms* (2nd ed.):
//! - Chapter 47: Position of the Moon (truncated periodic terms)
//! - Chapter 46: Illuminated fraction of the Moon's disk
//! - Chapter 25: Position of the Sun (simplified)
//! - Chapter 22: Nutation and obliquity (simplified)
//! - Chapter 7: Julian Day
//!
//! Trig is provided by `libm` (FFI to platform `libm` / compiler intrinsics).
//! A future `cordic` feature flag will swap in a pure-Rust CORDIC backend.

extern crate alloc;
extern crate libm;

pub mod julian;
pub mod moon;
pub mod sun;
pub mod nutation;
pub mod topocentric;
pub mod illumination;
pub mod types;

pub use types::{ObserverPosition, LunarPosition, EquatorialCoords, EclipticCoords};
pub use moon::geocentric_moon;
pub use sun::geocentric_sun;
pub use topocentric::moon_position;
pub use illumination::{lunar_phase, illuminated_fraction, LunarPhase, PhaseName};
