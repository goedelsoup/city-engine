//! Debug view of what the engine reads from its packs: every value, its tier and its source,
//! with `[inference]` values marked. `--inference` shows only those.
//!
//! Usage: cargo run -p pack --bin pack-inspect [--inference] [PACK.json ...]

use std::path::PathBuf;
use std::process::ExitCode;

fn main() -> ExitCode {
    let mut only_inference = false;
    let mut paths = Vec::new();
    for a in std::env::args().skip(1) {
        if a == "--inference" {
            only_inference = true
        } else {
            paths.push(PathBuf::from(a))
        }
    }
    let root = match pack::repo_root() {
        Ok(r) => r,
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::from(2);
        }
    };
    if paths.is_empty() {
        paths = match pack::pack_paths(&root) {
            Ok(p) => p,
            Err(e) => {
                eprintln!("{e}");
                return ExitCode::from(2);
            }
        };
    }
    for path in paths {
        let p = match pack::load(&path) {
            Ok(p) => p,
            Err(e) => {
                eprintln!("{}: {e}", path.display());
                return ExitCode::FAILURE;
            }
        };
        println!("# {} ({:?}, {})", p.corpus, p.produced_by.kind, &p.corpus_commit[..12]);
        if !only_inference {
            let headed = p.models.iter().map(|m| (format!("{} — {:?}", m.node, m.fidelity), &m.parameter_sets)).chain(
                p.source_terms
                    .iter()
                    .map(|t| (format!("{} — source term: {} per {}", t.node, t.emitted_quantity, t.activity_unit), &t.parameter_sets)),
            );
            for (head, sets) in headed {
                println!("\n{head}");
                for s in sets {
                    println!("  [{}] {}", s.id, s.label);
                    for q in &s.parameters {
                        let mark = if q.tier == pack::Tier::Inference { "  ◆ inference" } else { "" };
                        let v = match (&q.value, &q.distribution) {
                            (Some(v), _) => format!("{v}"),
                            (None, Some(d)) if d.kind == pack::model::DistributionKind::ObservedRange => {
                                format!("{}–{}", d.min.unwrap_or(f64::NAN), d.max.unwrap_or(f64::NAN))
                            }
                            _ => "(distribution)".into(),
                        };
                        println!("    {:<26} {:>8} {:<6} {}{mark}", q.name, v, q.unit.symbol(), q.tier);
                    }
                }
            }
        }
        let inf = pack::inference_uses(&p);
        println!("\n◆ {} value(s) at [inference] — used, and to be read as such:", inf.len());
        for u in inf {
            let v = u.value.map_or(String::new(), |v| format!(" = {v} {}", u.unit));
            println!("  {}{v}\n      {} : {:?}", u.location, u.source.node, u.source.span);
        }
        println!();
    }
    ExitCode::SUCCESS
}
