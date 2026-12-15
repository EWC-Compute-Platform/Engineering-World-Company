//! One or more tests per requirement in docs/requirements.md.

use flightguard::{command::*, design::*, monitor::*, rng::Rng};

/// Every combination, evaluated one by one: the reference the pruned search must match.
fn brute_force(c: &Catalogue, dv: MetresPerSecond) -> Option<f64> {
    fn go(c: &Catalogue, pick: &mut Vec<Part>, dv: MetresPerSecond, best: &mut Option<f64>) {
        if pick.len() == c.len() {
            let load: f64 = pick.iter().map(|p| p.load.0).sum();
            if load <= 0.0 {
                let dry: f64 = pick.iter().map(|p| p.mass.0).sum();
                let wet = dry * mass_ratio(dv, pick[0].isp_s);
                if best.is_none_or(|b| wet < b) {
                    *best = Some(wet);
                }
            }
            return;
        }
        for p in &c[pick.len()] {
            pick.push(*p);
            go(c, pick, dv, best);
            pick.pop();
        }
    }
    let mut best = None;
    go(c, &mut Vec::new(), dv, &mut best);
    best
}

#[test]
fn sd001_returned_design_closes_its_power_budget() {
    let c = remove_dominated(&synthetic_catalogue(12, 25, 32));
    let (best, _) = lightest(&c, MetresPerSecond(150.0));
    let d = best.expect("a design exists");
    assert!(d.net_load.0 <= 0.0);
    assert_eq!(d.choice.len(), 12);
    assert!(d.wet.0 > d.dry.0);
}

#[test]
fn sd002_pruned_search_matches_brute_force() {
    let dv = MetresPerSecond(150.0);
    let mut solved = 0;
    for seed in 0..40 {
        let c = synthetic_catalogue(6, 6, seed);
        let fast = lightest(&remove_dominated(&c), dv).0.map(|d| d.wet.0);
        match (fast, brute_force(&c, dv)) {
            (Some(a), Some(b)) => {
                assert!((a - b).abs() < 1e-9, "seed {seed}: {a} against {b}");
                solved += 1;
            }
            (None, None) => {}
            other => panic!("seed {seed}: {other:?}"),
        }
    }
    assert!(solved > 10);
}

#[test]
fn sd003_same_input_gives_same_design() {
    let c = remove_dominated(&synthetic_catalogue(12, 25, 7));
    let dv = MetresPerSecond(150.0);
    assert_eq!(lightest(&c, dv), lightest(&c, dv));
}

#[test]
fn sd004_impossible_budget_returns_no_design() {
    let mut c = synthetic_catalogue(6, 6, 1);
    for p in &mut c[1] {
        p.load = Watts(0.0);
    }
    assert!(lightest(&c, MetresPerSecond(150.0)).0.is_none());
}

#[test]
fn cm001_identifiers_outside_their_fields_are_rejected() {
    assert!(SpacecraftId::new(1023).is_ok());
    assert_eq!(
        SpacecraftId::new(1024),
        Err(CommandError::IdentifierOutOfRange)
    );
    assert_eq!(
        VirtualChannel::new(64),
        Err(CommandError::ChannelOutOfRange)
    );
}

#[test]
fn cm002_header_bits_are_where_the_standard_puts_them() {
    let id = SpacecraftId::new(0x3FF).unwrap();
    let f = build_frame(id, VirtualChannel::new(0x3F).unwrap(), 0xAB, &[1, 2, 3]).unwrap();
    assert_eq!(&f[..5], &[0x03, 0xFF, 0xFC, 0x09, 0xAB]);
    assert_eq!(f.len(), 10);
    // Published check value of this CRC for the ASCII digits 1 to 9.
    assert_eq!(crc16(b"123456789"), 0x29B1);
}

#[test]
fn cm003_wrong_address_is_discarded() {
    let a = SpacecraftId::new(5).unwrap();
    let b = SpacecraftId::new(6).unwrap();
    let f = build_frame(a, VirtualChannel::new(0).unwrap(), 0, b"PING").unwrap();
    assert_eq!(accept(b, &f), Err(CommandError::WrongSpacecraft));
    assert_eq!(accept(a, &f), Ok(&b"PING"[..]));
}

#[test]
fn cm004_preflight_catches_a_well_typed_wrong_value() {
    // Both values have the right type and range. Only the end-to-end check sees the error.
    let ground = SpacecraftId::new(0x2A4).unwrap();
    let flight = SpacecraftId::new(0x2A5).unwrap();
    assert_eq!(
        preflight(ground, flight),
        Err(CommandError::WrongSpacecraft)
    );
    assert_eq!(preflight(flight, flight), Ok(()));
}

#[test]
fn cm005_every_single_bit_error_is_rejected() {
    let id = SpacecraftId::new(321).unwrap();
    let f = build_frame(id, VirtualChannel::new(1).unwrap(), 9, b"SAFE MODE").unwrap();
    for bit in 0..f.len() * 8 {
        let mut g = f.clone();
        g[bit / 8] ^= 1 << (bit % 8);
        assert!(accept(id, &g).is_err(), "bit {bit}");
    }
}

#[test]
fn ra001_any_advisor_keeps_the_vehicle_inside_the_envelope() {
    let env = DEMO_ENVELOPE;
    let mut r = Rng::new(1);
    for _ in 0..2_000 {
        let mut s = State {
            gap: r.between(50.0, 900.0),
            speed: 0.0,
        };
        for _ in 0..800 {
            let proposal = match r.next_u64() % 5 {
                0 => f64::INFINITY,
                1 => f64::NAN,
                2 => 1e9,
                3 => r.between(-1.0, 1.0),
                _ => env.limit,
            };
            let (a, _) = env.filter(s, proposal);
            assert!(a.is_finite() && a.abs() <= env.limit);
            s = step(s, a, env.period);
            assert!(s.gap >= env.margin - 1e-6, "gap {}", s.gap);
        }
    }
}

#[test]
fn ra004_stopping_distance_covers_the_stepped_recovery() {
    let env = DEMO_ENVELOPE;
    let mut shortfall: f64 = 0.0;
    for i in 1..=2_000 {
        let start = State {
            gap: 1_000.0,
            speed: i as f64 * 0.001,
        };
        let mut s = start;
        while s.speed > 1e-12 {
            let (a, _) = env.filter(s, f64::NAN);
            s = step(s, a, env.period);
        }
        let used = start.gap - s.gap;
        assert!(used <= env.stopping_distance(start.speed) + 1e-9);
        shortfall = shortfall.max(used - start.speed * start.speed / (2.0 * env.brake));
    }
    // The continuous formula alone falls short by up to brake * period^2 / 8.
    assert!((shortfall - env.brake * env.period * env.period / 8.0).abs() < 1e-9);
}

#[test]
fn ra002_the_same_advisor_alone_passes_the_boundary() {
    let r = simulate(DEMO_ENVELOPE, DEMO_START, 600, false, 0.02, 32);
    assert!(r.smallest_gap < 0.0);
}

#[test]
fn ra003_a_wrong_vehicle_model_defeats_the_monitor() {
    let good = simulate(DEMO_ENVELOPE, DEMO_START, 600, true, 0.02, 32);
    let weak = simulate(DEMO_ENVELOPE, DEMO_START, 600, true, 0.012, 32);
    assert!(good.smallest_gap >= DEMO_ENVELOPE.margin - 1e-6);
    assert!(weak.smallest_gap < 0.0);
}


