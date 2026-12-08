//! Deterministic synthetic scenario and Monte Carlo. Every number here is invented.
use crate::model::*;
use crate::node::{Node, NodeId, Query};
use crate::planner::{execute, Routing};
use crate::topology::{Graph, Link};
use crate::units::Millis;

/// SplitMix64: small, seedable, and identical on every platform.
pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Rng {
        Rng(seed)
    }
    pub fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
    /// Uniform in [0, 1).
    pub fn unit(&mut self) -> f64 {
        (self.next_u64() >> 11) as f64 / (1u64 << 53) as f64
    }
    pub fn between(&mut self, lo: f64, hi: f64) -> f64 {
        lo + (hi - lo) * self.unit()
    }
}

pub struct Scenario {
    pub nodes: Vec<Node>,
    pub graph: Graph,
    /// Class of each direct link, for labelling: "LEO", "GEO" or "degraded".
    pub class: Vec<&'static str>,
}

/// `n` nodes, one direct requester link each, and a ring between neighbouring nodes.
/// Direct links are 40 % low-latency, 30 % high-latency and 30 % degraded, by draw.
pub fn scenario(seed: u64, n: usize) -> Scenario {
    let mut rng = Rng::new(seed);
    let mut links = Vec::new();
    let mut class = Vec::new();
    for i in 0..n {
        let u = rng.unit();
        let (c, lat) = if u < 0.4 {
            ("LEO", rng.between(30.0, 80.0))
        } else if u < 0.7 {
            ("GEO", rng.between(260.0, 320.0))
        } else {
            ("degraded", rng.between(150.0, 900.0))
        };
        class.push(c);
        links.push(Link { a: n, b: i, latency: Millis(lat) });
    }
    for i in 0..n {
        links.push(Link { a: i, b: (i + 1) % n, latency: Millis(rng.between(20.0, 120.0)) });
    }
    let mut nodes = Vec::new();
    for i in 0..n {
        let mut recs = Vec::new();
        for r in 0..40u32 {
            let kind = [Kind::Air, Kind::Sea, Kind::Space][(rng.next_u64() % 3) as usize];
            let level = [Level::Unclassified, Level::Secret, Level::TopSecret]
                [(rng.next_u64() % 3) as usize];
            let release = if rng.unit() < 0.5 {
                Release::Any
            } else {
                Release::Only(vec![Coalition((rng.next_u64() % 3) as u8)])
            };
            recs.push(Record { id: (i as u32) * 1000 + r, kind, level, release });
        }
        nodes.push(Node::new(NodeId(i), Millis(rng.between(20.0, 150.0)), recs));
    }
    Scenario { nodes, graph: Graph { nodes: n, links }, class }
}

pub fn reference_principal() -> Principal {
    Principal { name: "analyst".into(), clearance: Level::Secret, coalition: Coalition(0) }
}

/// Mean coverage over `trials` draws in which every link fails independently with `p`.
pub fn coverage(
    s: &Scenario,
    routing: Routing,
    p: f64,
    deadline: Millis,
    trials: usize,
    seed: u64,
) -> f64 {
    let mut rng = Rng::new(seed);
    let who = reference_principal();
    let q = Query { kind: None };
    let mut sum = 0.0;
    for _ in 0..trials {
        let up: Vec<bool> = s.graph.links.iter().map(|_| rng.unit() >= p).collect();
        sum += execute(&s.nodes, &s.graph, &up, routing, &who, &q, deadline).coverage();
    }
    sum / trials as f64
}

/// Expected coverage for direct routing, in closed form: each direct link survives with
/// probability 1 - p, so the expectation is (1 - p) times the share of nodes whose
/// round trip fits the deadline.
pub fn direct_expected(s: &Scenario, p: f64, deadline: Millis) -> f64 {
    let all_up = vec![true; s.graph.links.len()];
    let who = reference_principal();
    let q = Query { kind: None };
    let a = execute(&s.nodes, &s.graph, &all_up, Routing::Direct, &who, &q, deadline);
    (1.0 - p) * a.coverage()
}



