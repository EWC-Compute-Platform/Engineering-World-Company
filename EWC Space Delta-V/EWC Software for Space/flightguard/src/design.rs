//! Deterministic search for the lightest spacecraft that closes its power and delta-v budgets.
//!
//! One option is chosen per slot. Slot 0 is propulsion (it fixes the specific impulse) and
//! slot 1 is the solar array (a negative load). The result is exact: pruning only removes
//! branches that cannot beat the best design already found.

use crate::rng::Rng;

pub const G0: f64 = 9.80665;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Kilograms(pub f64);
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Watts(pub f64);
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MetresPerSecond(pub f64);

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Part {
    pub mass: Kilograms,
    /// Power drawn. A solar array is negative.
    pub load: Watts,
    /// Specific impulse in seconds, used only in slot 0.
    pub isp_s: f64,
}

pub type Catalogue = Vec<Vec<Part>>;

#[derive(Debug, Clone, PartialEq)]
pub struct Design {
    pub choice: Vec<Part>,
    pub dry: Kilograms,
    pub wet: Kilograms,
    pub net_load: Watts,
}

#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Stats {
    /// Partial designs built and compared.
    pub evaluated: u64,
    /// Largest number of partial designs kept at any stage.
    pub largest_front: usize,
}

/// Number of combinations a brute-force search would have to evaluate.
pub fn combinations(c: &Catalogue) -> f64 {
    c.iter().map(|s| s.len() as f64).product()
}

/// Wet over dry mass from the rocket equation.
pub fn mass_ratio(dv: MetresPerSecond, isp_s: f64) -> f64 {
    (dv.0 / (G0 * isp_s)).exp()
}

/// `a` dominates `b` when it is no heavier, draws no more power and, in the propulsion
/// slot, is no less efficient.
fn dominates(a: &Part, b: &Part, propulsion: bool) -> bool {
    a.mass.0 <= b.mass.0 && a.load.0 <= b.load.0 && (!propulsion || a.isp_s >= b.isp_s)
}

/// Removes options that can never appear in a better design than a surviving one.
pub fn remove_dominated(c: &Catalogue) -> Catalogue {
    c.iter()
        .enumerate()
        .map(|(slot, parts)| {
            let mut kept: Vec<Part> = Vec::new();
            for p in parts {
                if kept.iter().any(|k| dominates(k, p, slot == 0)) {
                    continue;
                }
                kept.retain(|k| !dominates(p, k, slot == 0));
                kept.push(*p);
            }
            kept.sort_by(|a, b| a.mass.0.total_cmp(&b.mass.0));
            kept
        })
        .collect()
}

/// A partial design that no other partial design beats on both mass and load.
#[derive(Debug, Clone, Copy)]
pub struct Point {
    pub mass: f64,
    pub load: f64,
    /// Which point of the previous stage it extends, and with which option.
    parent: usize,
    option: usize,
}

/// Builds the stages of the Pareto front over slots 1 and later. Each stage is sorted by
/// rising mass and, therefore, falling load.
pub fn fronts(c: &Catalogue, stats: &mut Stats) -> Vec<Vec<Point>> {
    let mut stages: Vec<Vec<Point>> = Vec::new();
    let start = [Point {
        mass: 0.0,
        load: 0.0,
        parent: 0,
        option: 0,
    }];
    for parts in &c[1..] {
        let previous: &[Point] = stages.last().map_or(&start[..], Vec::as_slice);
        let mut all = Vec::with_capacity(previous.len() * parts.len());
        for (i, q) in previous.iter().enumerate() {
            for (j, p) in parts.iter().enumerate() {
                all.push(Point {
                    mass: q.mass + p.mass.0,
                    load: q.load + p.load.0,
                    parent: i,
                    option: j,
                });
            }
        }
        stats.evaluated += all.len() as u64;
        all.sort_by(|a, b| a.mass.total_cmp(&b.mass).then(a.load.total_cmp(&b.load)));
        let mut least = f64::INFINITY;
        all.retain(|x| {
            let keep = x.load < least;
            if keep {
                least = x.load;
            }
            keep
        });
        stats.largest_front = stats.largest_front.max(all.len());
        stages.push(all);
    }
    stages
}

/// Returns the design with the least wet mass whose array covers its loads, if one exists.
pub fn lightest(c: &Catalogue, dv: MetresPerSecond) -> (Option<Design>, Stats) {
    let mut stats = Stats::default();
    if c.len() < 2 || c.iter().any(|s| s.is_empty()) {
        return (None, stats);
    }
    let stages = fronts(c, &mut stats);
    let last = stages.last().expect("at least one stage");
    // (wet mass, propulsion option, front point)
    let mut best: Option<(f64, usize, usize)> = None;
    for (k, prop) in c[0].iter().enumerate() {
        // Loads fall along the front, so the first point that closes is the lightest.
        let i = last.partition_point(|x| x.load + prop.load.0 > 0.0);
        if i == last.len() {
            continue;
        }
        let wet = (prop.mass.0 + last[i].mass) * mass_ratio(dv, prop.isp_s);
        if best.is_none_or(|b| wet < b.0) {
            best = Some((wet, k, i));
        }
    }
    let design = best.map(|(wet, k, mut i)| {
        let prop = c[0][k];
        let (dry, load) = (prop.mass.0 + last[i].mass, prop.load.0 + last[i].load);
        let mut choice = vec![prop; c.len()];
        for slot in (1..c.len()).rev() {
            let point = stages[slot - 1][i];
            choice[slot] = c[slot][point.option];
            i = point.parent;
        }
        Design {
            choice,
            dry: Kilograms(dry),
            wet: Kilograms(wet),
            net_load: Watts(load),
        }
    });
    (design, stats)
}

/// A synthetic catalogue: 12 slots of `options` parts each. Lighter parts tend to draw
/// more power, so no single choice rule wins.
pub fn synthetic_catalogue(slots: usize, options: usize, seed: u64) -> Catalogue {
    let mut r = Rng::new(seed);
    (0..slots)
        .map(|slot| {
            let base_mass = r.between(4.0, 14.0);
            let base_load = r.between(8.0, 30.0);
            (0..options)
                .map(|_| {
                    let t = r.unit();
                    let mass = base_mass * (0.7 + 0.8 * t + r.between(-0.12, 0.12));
                    let load = base_load * (1.4 - 0.8 * t + r.between(-0.12, 0.12));
                    match slot {
                        0 => Part {
                            mass: Kilograms(mass),
                            load: Watts(load),
                            isp_s: r.between(200.0, 320.0),
                        },
                        // Array: more mass buys more generated power.
                        1 => {
                            let m = r.between(8.0, 30.0);
                            Part {
                                mass: Kilograms(m),
                                load: Watts(-(m * r.between(11.0, 15.0))),
                                isp_s: 0.0,
                            }
                        }
                        _ => Part {
                            mass: Kilograms(mass),
                            load: Watts(load),
                            isp_s: 0.0,
                        },
                    }
                })
                .collect()
        })
        .collect()
}


