//! Typed time. A bare f64 would let seconds and milliseconds mix.
use std::ops::Add;

/// Milliseconds.
#[derive(Clone, Copy, Debug, PartialEq, PartialOrd)]
pub struct Millis(pub f64);

impl Add for Millis {
    type Output = Millis;
    fn add(self, o: Millis) -> Millis {
        Millis(self.0 + o.0)
    }
}

impl Millis {
    /// Round trip over a path whose one-way latency is `self`.
    pub fn round_trip(self) -> Millis {
        Millis(2.0 * self.0)
    }
}
