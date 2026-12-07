//! One or more tests per requirement in docs/requirements.md.

use linkbudget::{budget::*, physics::*, scenarios, units::*};

fn close(a: f64, b: f64, tol: f64) -> bool {
    (a - b).abs() <= tol
}

#[test]
fn req001_collection_loss_matches_independent_reference() {
    let w = beam_radius(Metres(0.07), Metres(1.55e-6), Metres(318_000.0));
    assert!(close(w.0, 2.242, 0.001));
    assert!(close(collection_loss(w, Metres(0.17)).0, 25.42, 0.01));
}

#[test]
fn req001_doubling_far_field_range_costs_six_db() {
    let (mut s, _) = scenarios::inter_satellite();
    let near = s.evaluate().unwrap().collection.0;
    s.range = Metres(2.0 * s.range.0);
    assert!(close(s.evaluate().unwrap().collection.0 - near, 6.02, 0.02));
}

#[test]
fn req002_invalid_inputs_are_rejected() {
    let (good, _) = scenarios::air_to_air();
    let mut s = good;
    s.range = Metres(0.0);
    assert_eq!(s.evaluate().unwrap_err(), InputError::NotPositive("range"));
    let mut s = good;
    s.fade_allowance = Decibels(-1.0);
    assert_eq!(
        s.evaluate().unwrap_err(),
        InputError::Negative("fade_allowance")
    );
    let mut s = good;
    s.rate = BitsPerSecond(f64::NAN);
    assert_eq!(s.evaluate().unwrap_err(), InputError::NotFinite("rate"));
}

#[test]
fn req003_sweep_brackets_nominal() {
    for (s, u) in [scenarios::air_to_air(), scenarios::inter_satellite()] {
        let m = sweep(s, u).unwrap();
        let nominal = s.evaluate().unwrap().margin.0;
        assert!(m.worst.0 <= nominal && nominal <= m.best.0);
        assert_eq!(m.cases, 2187);
    }
}

#[test]
fn req004_vacuum_link_has_no_extinction() {
    let (s, _) = scenarios::inter_satellite();
    assert_eq!(s.evaluate().unwrap().extinction.0, 0.0);
}

#[test]
fn req005_margin_falls_when_rate_rises() {
    let (mut s, _) = scenarios::air_to_air();
    let before = s.evaluate().unwrap().margin.0;
    s.rate = BitsPerSecond(2.0 * s.rate.0);
    assert!(close(before - s.evaluate().unwrap().margin.0, 3.01, 0.01));
}

#[test]
fn req006_flight_test_arithmetic() {
    assert!(close(
        per_direction_rate(200e12, 10_800.0, 2).0 / 1e9,
        74.07,
        0.01
    ));
    assert!(close(chord_sag(Metres(318_000.0)).0, 1984.0, 1.0));
}

#[test]
fn req007_turbulence_regime_reference() {
    let v = rytov_variance(Cn2(1e-17), Metres(1.55e-6), Metres(318_000.0));
    assert!(close(v, 7.71, 0.01));
}

#[test]
fn req008_margin_curve_falls_with_range() {
    let (mut s, u) = scenarios::air_to_air();
    let mut last = (f64::INFINITY, f64::INFINITY);
    for km in [100.0, 200.0, 318.0, 400.0] {
        s.range = Metres(km * 1e3);
        let nominal = s.evaluate().unwrap().margin.0;
        let worst = sweep(s, u).unwrap().worst.0;
        assert!(nominal < last.0 && worst < last.1);
        last = (nominal, worst);
    }
}

