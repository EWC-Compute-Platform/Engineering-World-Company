//! Named scenarios. Every value is marked PUBLIC (from a cited source) or ASSUMED.

use crate::budget::*;
use crate::physics::per_direction_rate;
use crate::units::*;

/// Air-to-air case shaped on Aalyria's December 2026 flight test.
pub fn air_to_air() -> (Scenario, Uncertainty) {
    let s = Scenario {
        wavelength: Metres(1.55e-6),                   // ASSUMED
        range: Metres(318_000.0),                      // PUBLIC: reported maximum distance
        tx_waist: Metres(0.07),                        // ASSUMED (website lists a 170 mm aperture)
        rx_diameter: Metres(0.17), // PUBLIC: website; link to test hardware ASSUMED
        tx_power: Dbm(33.0),       // ASSUMED
        rate: per_direction_rate(200e12, 10_800.0, 2), // DERIVED: 200 TB in 3 h, two directions
        photons_per_bit: 10.0,     // ASSUMED
        pointing_jitter: Radians(2e-6), // ASSUMED
        extinction_db_per_km: 0.01, // ASSUMED
        implementation_loss: Decibels(8.0), // ASSUMED
        fade_allowance: Decibels(10.0), // ASSUMED
    };
    let u = Uncertainty {
        tx_waist_m: Span(0.06, 0.085),
        tx_power_dbm: Span(30.0, 37.0),
        photons_per_bit: Span(5.0, 20.0),
        jitter_rad: Span(1e-6, 4e-6),
        extinction_db_per_km: Span(0.003, 0.02),
        implementation_loss_db: Span(5.0, 12.0),
        fade_allowance_db: Span(5.0, 15.0),
    };
    (s, u)
}

/// Generic LEO inter-satellite link in vacuum. NOT a model of any Kepler terminal.
pub fn inter_satellite() -> (Scenario, Uncertainty) {
    let s = Scenario {
        wavelength: Metres(1.55e-6),
        range: Metres(3_000_000.0),
        tx_waist: Metres(0.032),
        rx_diameter: Metres(0.08),
        tx_power: Dbm(33.0),
        rate: BitsPerSecond(2.5e9),
        photons_per_bit: 100.0,
        pointing_jitter: Radians(3e-6),
        extinction_db_per_km: 0.0,
        implementation_loss: Decibels(7.0),
        fade_allowance: Decibels(0.0),
    };
    let u = Uncertainty {
        tx_waist_m: Span(0.028, 0.036),
        tx_power_dbm: Span(30.0, 36.0),
        photons_per_bit: Span(30.0, 300.0),
        jitter_rad: Span(1e-6, 5e-6),
        extinction_db_per_km: Span(0.0, 0.0),
        implementation_loss_db: Span(5.0, 10.0),
        fade_allowance_db: Span(0.0, 0.0),
    };
    (s, u)
}
