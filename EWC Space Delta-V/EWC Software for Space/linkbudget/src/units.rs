//! Physical quantities as distinct types, so a range cannot be passed as a wavelength.

macro_rules! quantity {
    ($(#[$doc:meta])* $name:ident) => {
        $(#[$doc])*
        #[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
        pub struct $name(pub f64);
    };
}

quantity!(/// Length in metres.
    Metres);
quantity!(/// Angle in radians.
    Radians);
quantity!(/// Power ratio or loss in decibels.
    Decibels);
quantity!(/// Absolute power in dB referred to 1 mW.
    Dbm);
quantity!(/// Data rate in bits per second.
    BitsPerSecond);
quantity!(/// Refractive-index structure constant Cn^2 in m^(-2/3).
    Cn2);
