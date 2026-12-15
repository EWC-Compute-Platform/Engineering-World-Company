use flightguard::{command::*, design::*, monitor::*};
use std::time::Instant;

fn design() {
    let full = synthetic_catalogue(12, 25, 32);
    let reduced = remove_dominated(&full);
    let dv = MetresPerSecond(150.0);
    let t = Instant::now();
    let (best, stats) = lightest(&reduced, dv);
    let elapsed = t.elapsed().as_secs_f64();
    println!(
        "combinations, full catalogue   : {:.3e}",
        combinations(&full)
    );
    println!(
        "combinations, after dominance  : {:.3e}",
        combinations(&reduced)
    );
    println!(
        "options kept per slot          : {:?}",
        reduced.iter().map(Vec::len).collect::<Vec<_>>()
    );
    println!("partial designs compared       : {}", stats.evaluated);
    println!("largest front kept             : {}", stats.largest_front);
    match best {
        Some(d) => {
            println!("lightest design, dry mass      : {:.2} kg", d.dry.0);
            println!("lightest design, wet mass      : {:.2} kg", d.wet.0);
            println!("net electrical load            : {:.2} W", d.net_load.0);
        }
        None => println!("no design closes"),
    }
    eprintln!("search time                    : {elapsed:.3} s");
}

fn command() {
    let flight = SpacecraftId::new(0x2A5).expect("10-bit value");
    for (label, ground) in [("matching", 0x2A5), ("one digit wrong", 0x2A4)] {
        let ground = SpacecraftId::new(ground).expect("10-bit value");
        let frame = build_frame(ground, VirtualChannel::new(0).unwrap(), 0, b"PING").unwrap();
        let hex: Vec<String> = frame.iter().map(|b| format!("{b:02X}")).collect();
        println!("{label:16}: frame {}", hex.join(" "));
        println!("{:16}  preflight {:?}", "", preflight(ground, flight));
    }
}

fn monitor() {
    println!(
        "stopping distance at 0.5 m/s   : {:.2} m",
        DEMO_ENVELOPE.stopping_distance(0.5)
    );
    for (label, guarded, brake) in [
        ("advisor alone", false, 0.02),
        ("monitored", true, 0.02),
        ("monitored, weak brake", true, 0.012),
    ] {
        let r = simulate(DEMO_ENVELOPE, DEMO_START, 600, guarded, brake, 32);
        println!(
            "{label:22}: smallest gap {:9.1} m, peak speed {:5.2} m/s, overrides {}/{}",
            r.smallest_gap, r.peak_speed, r.overrides, r.steps
        );
    }
}

fn main() {
    match std::env::args().nth(1).as_deref() {
        Some("design") => design(),
        Some("command") => command(),
        Some("monitor") => monitor(),
        _ => eprintln!("usage: flightguard design | command | monitor"),
    }
}


