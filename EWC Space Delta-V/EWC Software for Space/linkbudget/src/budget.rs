//! The component interface: a validated scenario goes in, a report comes out.

use crate::physics::*;
use crate::units::*;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Scenario {
    pub wavelength: Metres,
    pub range: Metres,
    pub tx_waist: Metres,
    pub rx_diameter: Metres,
    pub tx_power: Dbm,
    pub rate: BitsPerSecond,
    pub photons_per_bit: f64,
    pub pointing_jitter: Radians,
    /// Atmospheric extinction in dB per km. Zero in vacuum.
    pub extinction_db_per_km: f64,
    /// Lumped optics and coupling loss.
    pub implementation_loss: Decibels,
    /// Reserve held for turbulence fades. An input: this model does not predict it.
    pub fade_allowance: Decibels,
}

#[derive(Debug, Clone, Copy)]
pub struct Report {
    pub beam_radius: Metres,
    pub collection: Decibels,
    pub pointing: Decibels,
    pub extinction: Decibels,
    pub received: Dbm,
    pub required: Dbm,
    pub margin: Decibels,
}

#[derive(Debug, PartialEq)]
pub enum InputError {
    NotPositive(&'static str),
    Negative(&'static str),
    NotFinite(&'static str),
}

impl std::fmt::Display for InputError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NotPositive(n) => write!(f, "{n} must be greater than zero"),
            Self::Negative(n) => write!(f, "{n} must not be negative"),
            Self::NotFinite(n) => write!(f, "{n} must be a finite number"),
        }
    }
}

impl std::error::Error for InputError {}

impl Scenario {
    pub fn validate(&self) -> Result<(), InputError> {
        let positive = [
            ("wavelength", self.wavelength.0),
            ("range", self.range.0),
            ("tx_waist", self.tx_waist.0),
            ("rx_diameter", self.rx_diameter.0),
            ("rate", self.rate.0),
            ("photons_per_bit", self.photons_per_bit),
        ];
        let non_negative = [
            ("pointing_jitter", self.pointing_jitter.0),
            ("extinction_db_per_km", self.extinction_db_per_km),
            ("implementation_loss", self.implementation_loss.0),
            ("fade_allowance", self.fade_allowance.0),
        ];
        for (name, v) in positive.iter().chain(&non_negative) {
            if !v.is_finite() {
                return Err(InputError::NotFinite(name));
            }
        }
        if !self.tx_power.0.is_finite() {
            return Err(InputError::NotFinite("tx_power"));
        }
        if let Some((n, _)) = positive.iter().find(|(_, v)| *v <= 0.0) {
            return Err(InputError::NotPositive(n));
        }
        if let Some((n, _)) = non_negative.iter().find(|(_, v)| *v < 0.0) {
            return Err(InputError::Negative(n));
        }
        Ok(())
    }

    pub fn evaluate(&self) -> Result<Report, InputError> {
        self.validate()?;
        let beam = beam_radius(self.tx_waist, self.wavelength, self.range);
        let collection = collection_loss(beam, self.rx_diameter);
        let pointing = pointing_loss(beam, self.range, self.pointing_jitter);
        let extinction = Decibels(self.extinction_db_per_km * self.range.0 / 1e3);
        let received = Dbm(self.tx_power.0
            - collection.0
            - pointing.0
            - extinction.0
            - self.implementation_loss.0);
        let required = required_power(self.photons_per_bit, self.rate, self.wavelength);
        let margin = Decibels(received.0 - required.0 - self.fade_allowance.0);
        Ok(Report {
            beam_radius: beam,
            collection,
            pointing,
            extinction,
            received,
            required,
            margin,
        })
    }
}

/// An uncertain input: lower and upper bound.
#[derive(Debug, Clone, Copy)]
pub struct Span(pub f64, pub f64);

/// Uncertain inputs applied on top of a nominal scenario.
#[derive(Debug, Clone, Copy)]
pub struct Uncertainty {
    pub tx_waist_m: Span,
    pub tx_power_dbm: Span,
    pub photons_per_bit: Span,
    pub jitter_rad: Span,
    pub extinction_db_per_km: Span,
    pub implementation_loss_db: Span,
    pub fade_allowance_db: Span,
}

#[derive(Debug, Clone, Copy)]
pub struct MarginRange {
    pub worst: Decibels,
    pub best: Decibels,
    pub closing_fraction: f64,
    pub cases: usize,
}

/// Evaluates every combination of low, middle and high for the seven uncertain inputs.
/// `closing_fraction` is the share of grid cases with margin >= 0. It is not a probability.
pub fn sweep(nominal: Scenario, u: Uncertainty) -> Result<MarginRange, InputError> {
    let spans = [
        u.tx_waist_m,
        u.tx_power_dbm,
        u.photons_per_bit,
        u.jitter_rad,
        u.extinction_db_per_km,
        u.implementation_loss_db,
        u.fade_allowance_db,
    ];
    let cases = 3usize.pow(spans.len() as u32);
    let (mut worst, mut best, mut closing) = (f64::INFINITY, f64::NEG_INFINITY, 0usize);
    for case in 0..cases {
        let mut code = case;
        let v = spans.map(|s| {
            let t = (code % 3) as f64 / 2.0;
            code /= 3;
            s.0 + t * (s.1 - s.0)
        });
        let mut s = nominal;
        s.tx_waist = Metres(v[0]);
        s.tx_power = Dbm(v[1]);
        s.photons_per_bit = v[2];
        s.pointing_jitter = Radians(v[3]);
        s.extinction_db_per_km = v[4];
        s.implementation_loss = Decibels(v[5]);
        s.fade_allowance = Decibels(v[6]);
        let m = s.evaluate()?.margin.0;
        worst = worst.min(m);
        best = best.max(m);
        closing += usize::from(m >= 0.0);
    }
    Ok(MarginRange {
        worst: Decibels(worst),
        best: Decibels(best),
        closing_fraction: closing as f64 / cases as f64,
        cases,
    })
}

