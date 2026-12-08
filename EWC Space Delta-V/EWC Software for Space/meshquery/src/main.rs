use meshquery::{model::*, node::Query, planner::*, sim::*, units::Millis};
use std::process::ExitCode;

const USAGE: &str = "usage: meshquery <demo|scenario>\n       meshquery curve-deadline --p P --from-ms N --to-ms N --steps N [--trials N]\n       meshquery curve-failure --deadline-ms N --steps N [--trials N]";
const SEED: u64 = 31;
const NODES: usize = 13;

fn main() -> ExitCode {
    match run(std::env::args().skip(1).collect()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("error: {e}\n{USAGE}");
            ExitCode::FAILURE
        }
    }
}

fn flag(args: &[String], name: &str, default: f64) -> Result<f64, String> {
    match args.iter().position(|a| a == name) {
        None => Ok(default),
        Some(i) => args
            .get(i + 1)
            .ok_or(format!("{name} needs a value"))?
            .parse::<f64>()
            .map_err(|_| format!("{name} needs a number")),
    }
}

fn run(args: Vec<String>) -> Result<(), String> {
    let s = scenario(SEED, NODES);
    let all_up = vec![true; s.graph.links.len()];
    match args.first().map(String::as_str) {
        Some("scenario") => {
            println!("nodes  {NODES}  seed {SEED}  (all values synthetic)");
            let d = s.graph.direct_latency(&all_up);
            let m = s.graph.mesh_latency(&all_up);
            println!("node,class,direct_one_way_ms,mesh_one_way_ms,query_cost_ms");
            for (i, n) in s.nodes.iter().enumerate() {
                println!("{i},{},{:.0},{:.0},{:.0}", s.class[i], d[i].unwrap().0, m[i].unwrap().0, n.query_cost.0);
            }
            Ok(())
        }
        Some("demo") => {
            let q = Query { kind: None };
            let people = [
                ("coalition analyst", Level::Unclassified, 1),
                ("national analyst", Level::Secret, 0),
                ("national chief", Level::TopSecret, 0),
            ];
            println!("principal                clearance    coalition  hits  coverage");
            for (name, lvl, c) in people {
                let who = Principal { name: name.into(), clearance: lvl, coalition: Coalition(c) };
                let a = execute(&s.nodes, &s.graph, &all_up, Routing::Mesh, &who, &q, Millis(1000.0));
                println!("{:<24} {:<12} {:<10} {:<5} {:.2}", name, format!("{lvl:?}"), c, a.hits.len(), a.coverage());
            }
            Ok(())
        }
        Some("curve-deadline") => {
            let p = flag(&args, "--p", 0.0)?;
            let (from, to) = (flag(&args, "--from-ms", 100.0)?, flag(&args, "--to-ms", 2000.0)?);
            let steps = flag(&args, "--steps", 20.0)? as usize;
            let trials = flag(&args, "--trials", 4000.0)? as usize;
            println!("deadline_ms,direct,mesh");
            for k in 0..=steps {
                let d = Millis(from + (to - from) * k as f64 / steps as f64);
                let a = coverage(&s, Routing::Direct, p, d, trials, 7);
                let b = coverage(&s, Routing::Mesh, p, d, trials, 7);
                println!("{:.0},{a:.4},{b:.4}", d.0);
            }
            Ok(())
        }
        Some("curve-failure") => {
            let d = Millis(flag(&args, "--deadline-ms", 1000.0)?);
            let steps = flag(&args, "--steps", 20.0)? as usize;
            let trials = flag(&args, "--trials", 4000.0)? as usize;
            println!("p,direct,mesh,direct_closed_form");
            for k in 0..=steps {
                let p = 0.9 * k as f64 / steps as f64;
                let a = coverage(&s, Routing::Direct, p, d, trials, 7);
                let b = coverage(&s, Routing::Mesh, p, d, trials, 7);
                println!("{p:.3},{a:.4},{b:.4},{:.4}", direct_expected(&s, p, d));
            }
            Ok(())
        }
        _ => Err("unknown command".into()),
    }
}


