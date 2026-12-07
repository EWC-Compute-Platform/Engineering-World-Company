use linkbudget::{budget::*, physics::*, scenarios, units::*};
use std::process::ExitCode;

const USAGE: &str = "usage: linkbudget <air|isl> [options]\n       linkbudget curve <air|isl> --from-km N --to-km N --steps N [options]\n       linkbudget geometry\noptions: --range-km N  --rate-gbps N  --waist-cm N  --rx-cm N  --tx-dbm N";

fn main() -> ExitCode {
    match run(std::env::args().skip(1).collect()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("error: {e}\n{USAGE}");
            ExitCode::FAILURE
        }
    }
}

#[derive(Default)]
struct Options {
    from_km: Option<f64>,
    to_km: Option<f64>,
    steps: Option<f64>,
}

/// Applies a command-line override to the scenario. The uncertainty spans move with it:
/// waist spans scale with the waist, transmit-power spans shift with the power.
fn apply(
    s: &mut Scenario,
    u: &mut Uncertainty,
    extra: &mut Options,
    flag: &str,
    v: f64,
) -> Result<(), String> {
    match flag {
        "--range-km" => s.range = Metres(v * 1e3),
        "--rate-gbps" => s.rate = BitsPerSecond(v * 1e9),
        "--rx-cm" => s.rx_diameter = Metres(v * 1e-2),
        "--waist-cm" => {
            let k = (v * 1e-2) / s.tx_waist.0;
            u.tx_waist_m = Span(u.tx_waist_m.0 * k, u.tx_waist_m.1 * k);
            s.tx_waist = Metres(v * 1e-2);
        }
        "--tx-dbm" => {
            let d = v - s.tx_power.0;
            u.tx_power_dbm = Span(u.tx_power_dbm.0 + d, u.tx_power_dbm.1 + d);
            s.tx_power = Dbm(v);
        }
        "--from-km" => extra.from_km = Some(v),
        "--to-km" => extra.to_km = Some(v),
        "--steps" => extra.steps = Some(v),
        other => return Err(format!("unknown option {other}")),
    }
    Ok(())
}

fn run(args: Vec<String>) -> Result<(), Box<dyn std::error::Error>> {
    let (command, rest) = args.split_first().ok_or("missing command")?;
    if command == "geometry" && rest.is_empty() {
        geometry();
        return Ok(());
    }
    let (curve, name, options) = if command == "curve" {
        let (n, o) = rest.split_first().ok_or("curve needs air or isl")?;
        (true, n.as_str(), o)
    } else {
        (false, command.as_str(), rest)
    };
    let (mut s, mut u) = match name {
        "air" => scenarios::air_to_air(),
        "isl" => scenarios::inter_satellite(),
        other => return Err(format!("unknown command or option: {other}").into()),
    };
    let mut extra = Options::default();
    for pair in options.chunks(2) {
        let [flag, value] = pair else {
            return Err(format!("{} needs a value", pair[0]).into());
        };
        let v: f64 = value
            .parse()
            .map_err(|_| format!("{value} is not a number"))?;
        apply(&mut s, &mut u, &mut extra, flag, v)?;
    }
    if curve {
        return print_curve(s, u, &extra);
    }
    let r = s.evaluate()?;
    println!("scenario            {name} (assumed values: see src/scenarios.rs)");
    println!("range               {:.0} km", s.range.0 / 1e3);
    println!("rate per direction  {:.1} Gbit/s", s.rate.0 / 1e9);
    println!("beam radius         {:.2} m", r.beam_radius.0);
    println!("collection loss     {:.1} dB", r.collection.0);
    println!("pointing loss       {:.1} dB", r.pointing.0);
    println!("extinction          {:.1} dB", r.extinction.0);
    println!("received power      {:.1} dBm", r.received.0);
    println!("required power      {:.1} dBm", r.required.0);
    println!("nominal margin      {:.1} dB", r.margin.0);
    let m = sweep(s, u)?;
    println!("margin over grid    {:.1} to {:.1} dB", m.worst.0, m.best.0);
    let failing = m.cases - (m.closing_fraction * m.cases as f64).round() as usize;
    println!(
        "grid cases failing  {failing} of {} ({:.2} % close)",
        m.cases,
        100.0 * m.closing_fraction
    );
    if name == "air" {
        for cn2 in [1e-18, 1e-17, 1e-16] {
            let v = rytov_variance(Cn2(cn2), s.wavelength, s.range);
            let regime = if v < 1.0 { "weak" } else { "strong" };
            println!("Rytov, Cn2={cn2:.0e}     {v:.1} ({regime})");
        }
    }
    Ok(())
}

/// Comma-separated margin versus range: nominal, worst and best grid case, share closing.
fn print_curve(s: Scenario, u: Uncertainty, e: &Options) -> Result<(), Box<dyn std::error::Error>> {
    let (from, to) = (
        e.from_km.ok_or("--from-km is required")?,
        e.to_km.ok_or("--to-km is required")?,
    );
    let steps = e.steps.unwrap_or(10.0);
    if !(steps >= 1.0 && to > from) {
        return Err("need --to-km above --from-km and --steps of at least 1".into());
    }
    println!("range_km,nominal_db,worst_db,best_db,closing_pct,collection_db");
    for i in 0..=(steps as usize) {
        let km = from + (to - from) * i as f64 / steps;
        let mut at = s;
        at.range = Metres(km * 1e3);
        let report = at.evaluate()?;
        let m = sweep(at, u)?;
        println!(
            "{km:.1},{:.2},{:.2},{:.2},{:.2},{:.2}",
            report.margin.0,
            m.worst.0,
            m.best.0,
            100.0 * m.closing_fraction,
            report.collection.0
        );
    }
    Ok(())
}

fn geometry() {
    let range = Metres(318_000.0);
    let rate = per_direction_rate(200e12, 3.0 * 3600.0, 2);
    println!("rate per direction  {:.1} Gbit/s", rate.0 / 1e9);
    println!("mid-path sag        {:.0} m", chord_sag(range).0);
    for h in [4000.0, 6000.0, 7500.0] {
        let ratio = air_mass_ratio(Metres(h), range, Metres(8400.0));
        println!("ends at {h:>5.0} m     {ratio:.1} x vertical sea-level air column");
    }
}

