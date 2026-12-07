//! Pure functions. Each states its model and where the model stops being valid.

use crate::units::*;
use std::f64::consts::PI;

pub const PLANCK: f64 = 6.626_070_15e-34;
pub const LIGHT_SPEED: f64 = 299_792_458.0;
pub const EARTH_RADIUS: Metres = Metres(6_371_000.0);

/// 1/e^2 intensity radius of an ideal Gaussian beam after `range`.
pub fn beam_radius(waist: Metres, wavelength: Metres, range: Metres) -> Metres {
    let rayleigh = PI * waist.0 * waist.0 / wavelength.0;
    Metres(waist.0 * (1.0 + (range.0 / rayleigh).powi(2)).sqrt())
}

/// Loss from collecting a centred Gaussian beam with a circular aperture.
pub fn collection_loss(beam: Metres, rx_diameter: Metres) -> Decibels {
    let a = rx_diameter.0 / 2.0;
    let fraction = -(-2.0 * a * a / (beam.0 * beam.0)).exp_m1();
    Decibels(-10.0 * fraction.log10())
}

/// Mean loss from Gaussian angular jitter (`sigma` per axis), far field.
pub fn pointing_loss(beam: Metres, range: Metres, sigma: Radians) -> Decibels {
    let divergence = beam.0 / range.0;
    Decibels(10.0 * (1.0 + 4.0 * (sigma.0 / divergence).powi(2)).log10())
}

/// Plane-wave Rytov variance for constant Cn^2. Weak-fluctuation theory:
/// values above about 1 mark the strong regime; they are a flag, not a fade depth.
pub fn rytov_variance(cn2: Cn2, wavelength: Metres, range: Metres) -> f64 {
    let k = 2.0 * PI / wavelength.0;
    1.23 * cn2.0 * k.powf(7.0 / 6.0) * range.0.powf(11.0 / 6.0)
}

/// How far the middle of a straight chord dips below its two equal-altitude ends.
pub fn chord_sag(range: Metres) -> Metres {
    Metres(range.0 * range.0 / (8.0 * EARTH_RADIUS.0))
}

/// Air mass along a chord between equal altitudes, divided by the vertical column
/// from sea level to space. Exponential atmosphere, no refraction.
pub fn air_mass_ratio(endpoint_altitude: Metres, range: Metres, scale_height: Metres) -> f64 {
    const STEPS: usize = 20_000;
    let dx = range.0 / STEPS as f64;
    let column: f64 = (0..STEPS)
        .map(|i| {
            let x = (i as f64 + 0.5) * dx;
            let z = endpoint_altitude.0 - x * (range.0 - x) / (2.0 * EARTH_RADIUS.0);
            (-z / scale_height.0).exp() * dx
        })
        .sum();
    column / scale_height.0
}

/// Receiver power needed for `photons_per_bit` at the given rate.
pub fn required_power(photons_per_bit: f64, rate: BitsPerSecond, wavelength: Metres) -> Dbm {
    let watts = photons_per_bit * rate.0 * PLANCK * LIGHT_SPEED / wavelength.0;
    Dbm(10.0 * (watts * 1e3).log10())
}

/// Average rate needed in each direction to move `bytes` (both directions summed).
pub fn per_direction_rate(bytes: f64, seconds: f64, directions: u32) -> BitsPerSecond {
    BitsPerSecond(bytes * 8.0 / seconds / f64::from(directions))
}
