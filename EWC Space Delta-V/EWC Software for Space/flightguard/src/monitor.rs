//! Run-time assurance in the manner of the Simplex architecture: an advisor that is not
//! trusted proposes a command, and a small monitor accepts it only if a trusted recovery
//! action would still be able to keep the vehicle safe afterwards.
//!
//! The example is one-dimensional: a vehicle closing on a point it must not pass.

use crate::rng::Rng;

#[derive(Debug, Clone, Copy)]
pub struct State {
    /// Distance left before the keep-out boundary, m.
    pub gap: f64,
    /// Closing speed, m/s (positive towards the boundary).
    pub speed: f64,
}

#[derive(Debug, Clone, Copy)]
pub struct Envelope {
    /// Braking deceleration the recovery action can deliver, m/s^2.
    pub brake: f64,
    /// Largest acceleration the thrusters can give in either direction, m/s^2.
    pub limit: f64,
    /// Control period, s.
    pub period: f64,
    /// Margin kept in reserve, m.
    pub margin: f64,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Source {
    Advisor,
    Recovery,
}

impl Envelope {
    /// Distance needed to stop from `speed` using the recovery action, including the
    /// last partial step of a controller that acts once per period.
    pub fn stopping_distance(&self, speed: f64) -> f64 {
        let v = speed.max(0.0);
        // The final period brakes more gently than `brake`, which adds at most
        // brake * period^2 / 8 to the continuous result.
        v * v / (2.0 * self.brake) + self.brake * self.period * self.period / 8.0
    }

    pub fn is_safe(&self, s: State) -> bool {
        s.gap >= self.stopping_distance(s.speed) + self.margin
    }

    /// Accepts the proposal only if the state it leads to is still recoverable.
    /// A proposal that is not a finite number is never accepted.
    pub fn filter(&self, s: State, proposal: f64) -> (f64, Source) {
        if proposal.is_finite() {
            let a = proposal.clamp(-self.limit, self.limit);
            if self.is_safe(step(s, a, self.period)) {
                return (a, Source::Advisor);
            }
        }
        // Brake while still closing; hold position once stopped.
        let a = if s.speed > 0.0 {
            -(s.speed / self.period).min(self.brake)
        } else {
            0.0
        };
        (a, Source::Recovery)
    }
}

/// Exact motion under constant acceleration over one period.
pub fn step(s: State, accel: f64, period: f64) -> State {
    State {
        gap: s.gap - (s.speed * period + 0.5 * accel * period * period),
        speed: s.speed + accel * period,
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Run {
    pub smallest_gap: f64,
    pub peak_speed: f64,
    pub overrides: usize,
    pub steps: usize,
}

/// An over-eager advisor: full thrust towards the target with random hesitation and, now
/// and then, nonsense. It stands for any component whose behaviour is not verified.
pub fn eager_advisor(r: &mut Rng, limit: f64) -> f64 {
    let u = r.unit();
    if u < 0.02 {
        f64::NAN
    } else if u < 0.10 {
        r.between(-limit, limit)
    } else {
        limit
    }
}

/// Runs the loop. `true_brake` is what the thrusters really deliver, so a run can show what
/// happens when the monitor's model of its own vehicle is wrong.
pub fn simulate(
    env: Envelope,
    start: State,
    steps: usize,
    guarded: bool,
    true_brake: f64,
    seed: u64,
) -> Run {
    let mut r = Rng::new(seed);
    let mut s = start;
    let mut run = Run {
        smallest_gap: s.gap,
        peak_speed: s.speed,
        overrides: 0,
        steps,
    };
    for _ in 0..steps {
        let proposal = eager_advisor(&mut r, env.limit);
        let mut a = if guarded {
            let (a, source) = env.filter(s, proposal);
            run.overrides += usize::from(source == Source::Recovery);
            a
        } else if proposal.is_finite() {
            proposal
        } else {
            0.0
        };
        a = a.max(-true_brake);
        s = step(s, a, env.period);
        run.smallest_gap = run.smallest_gap.min(s.gap);
        run.peak_speed = run.peak_speed.max(s.speed);
    }
    run
}

pub const DEMO_ENVELOPE: Envelope = Envelope {
    brake: 0.02,
    limit: 0.02,
    period: 1.0,
    margin: 10.0,
};
pub const DEMO_START: State = State {
    gap: 500.0,
    speed: 0.0,
};


