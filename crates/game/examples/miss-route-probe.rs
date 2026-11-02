//! What micro's missed turns cost its links between signals in hops, over route seeds, in the
//! starter city from empty at the busiest hour over `minutes` of game time (default 60): for each
//! of `seeds` lens route seeds from 1 (default 6), the lens with walkers, stepped a frame at a
//! time. A vehicle misses its turn when it crosses on to a link other than the next its route took
//! on the step before. Each link is valued by the hops on to links between signals a vehicle on it
//! makes from there on, on the mean, drawn link by link from meso's turning shares at the start, as
//! the lens draws routes after a miss; a link to a gate is worth none. Each miss is counted by the
//! kind of link it planned and the kind it took: from a gate to a signal, between signals, or to a
//! gate; and costed as the planned link's worth, with one for coming on to it if it lies between
//! signals, less the taken link's. It prints, for each seed and on the mean over them, the misses
//! by kind planned and taken, the hops they cost on the next link and from there on, and micro's
//! misses as its log counts them. A probe; output is evidence about the engine, never about cities.
//!
//!     cargo run --release -p game --example miss-route-probe -- [minutes] [seeds]

use std::collections::HashMap;

use game::{
    busiest_hour, meso_city, Game, MacroDefaults, MesoDefaults, MicroDefaults, PedestrianDefaults, StarterCity, LENS_MAX_SPEED, MICRO_STEP,
};
use sim_core::micro::Route;
use sim_core::network::LinkId;

const KINDS: [&str; 3] = ["from a gate", "between signals", "to a gate"];

/// One seed's misses: by kind planned and taken, and the hops they cost on the next link and from
/// there on; and micro's misses as its log counts them.
#[derive(Default, Clone, Copy)]
struct Count {
    by: [[f64; 3]; 3],
    next: f64,
    later: f64,
    logged: f64,
}

fn main() -> Result<(), String> {
    let mut args = std::env::args().skip(1);
    let minutes: f64 = args.next().map_or(Ok(60.0), |a| a.parse().map_err(|e| format!("{a}: {e}")))?;
    let seeds: u64 = args.next().map_or(Ok(6), |a| a.parse().map_err(|e| format!("{a}: {e}")))?;
    let root = pack::repo_root()?;
    let text = std::fs::read_to_string(root.join("starter-city.toml")).map_err(|e| e.to_string())?;
    let mut city = StarterCity::parse(&text)?;
    let (micro_d, meso_d, macro_d) = (MicroDefaults::load(&root)?, MesoDefaults::load(&root)?, MacroDefaults::load(&root)?);
    let peak = busiest_hour(&city, &macro_d);
    city.demand.starts_at = peak as f64;
    let p = PedestrianDefaults::load(&root)?;
    let meso = meso_city(&city, &meso_d, &macro_d, peak);
    let gr = meso.graph().clone();
    let n = gr.link_count();
    let edge = |j| {
        let q = gr.junction(j).position;
        q[0].min(q[1]) < city.grid.edge - 1e-6
            || q[0].max(q[1]) > city.grid.edge + (city.grid.columns.max(city.grid.rows) - 1) as f64 * city.grid.block + 1e-6
    };
    // Each link's kind: 0 from a gate to a signal, 1 between signals, 2 to a gate.
    let kind: Vec<usize> = (0..n)
        .map(|l| {
            let link = gr.link(LinkId(l));
            if edge(link.to) {
                2
            } else {
                usize::from(!edge(link.from))
            }
        })
        .collect();
    // Each link's worth: the hops on to links between signals from there on, on the mean.
    let mut worth = vec![0.0; n];
    for _ in 0..10_000 {
        let mut next = vec![0.0; n];
        for (l, w) in next.iter_mut().enumerate() {
            let shares = meso.turns(LinkId(l));
            let total: f64 = shares.iter().sum();
            if total <= 0.0 {
                continue;
            }
            for (mi, mv) in meso.movements(LinkId(l)).iter().enumerate() {
                let s = shares.get(mi).copied().unwrap_or(0.0) / total;
                *w += s * (f64::from(u8::from(kind[mv.to.0] == 1)) + worth[mv.to.0]);
            }
        }
        let change = next.iter().zip(&worth).map(|(a, b)| (a - b).abs()).fold(0.0, f64::max);
        worth = next;
        if change < 1e-9 {
            break;
        }
    }
    let hop = |l: usize| f64::from(u8::from(kind[l] == 1));
    let mut runs = Vec::new();
    for seed in 1..=seeds {
        let mut g = Game::with_seed(&city, micro_d.clone(), &meso_d, &macro_d, seed);
        g.set_walkers(&p)?;
        g.set_speed(LENS_MAX_SPEED);
        let mut c = Count::default();
        // Each vehicle's link and the next its route took, on the step before.
        let mut was: HashMap<u64, (LinkId, Option<LinkId>)> = HashMap::new();
        while g.lens().time() < minutes * 60.0 - 1e-9 {
            g.frame(MICRO_STEP / LENS_MAX_SPEED);
            let m = g.lens().micro();
            let mut now = HashMap::new();
            for v in m.vehicles() {
                let l = gr.lane(v.lane).link;
                if let Some(&(from, Some(planned))) = was.get(&v.id) {
                    if from != l && planned != l {
                        c.by[kind[planned.0]][kind[l.0]] += 1.0;
                        c.next += hop(planned.0) - hop(l.0);
                        c.later += worth[planned.0] - worth[l.0];
                    }
                }
                let next = match v.route() {
                    Route::Path(path) => path.get(v.leg() + 1).map(|&x| gr.lane(x).link),
                    Route::Follow => None,
                };
                now.insert(v.id, (l, next));
            }
            was = now;
        }
        c.logged = g.lens().micro().log().missed as f64;
        runs.push(c);
    }
    let line = |c: &Count| {
        let by: Vec<String> = (0..3)
            .flat_map(|a| (0..3).map(move |b| (a, b)))
            .filter(|&(a, b)| c.by[a][b] > 0.0)
            .map(|(a, b)| format!("planned {} took {} {:.1}", KINDS[a], KINDS[b], c.by[a][b]))
            .collect();
        format!(
            "{}; cost {:.1} hops on the next link and {:.1} from there on, {:.1} in all; logged {:.1}",
            by.join(", "),
            c.next,
            c.later,
            c.next + c.later,
            c.logged
        )
    };
    let worths: Vec<String> = (0..3)
        .map(|k| {
            let w: Vec<f64> = (0..n).filter(|&l| kind[l] == k).map(|l| worth[l]).collect();
            format!("{} {:.3}", KINDS[k], w.iter().sum::<f64>() / w.len().max(1) as f64)
        })
        .collect();
    println!("{minutes} min; links' worth in hops on the mean: {}; micro's missed turns by kind of link planned and taken, and the hops they cost:", worths.join(", "));
    let mut mean = Count::default();
    for (i, c) in runs.iter().enumerate() {
        println!("  seed {}: {}", i + 1, line(c));
        for a in 0..3 {
            for b in 0..3 {
                mean.by[a][b] += c.by[a][b] / runs.len() as f64;
            }
        }
        mean.next += c.next / runs.len() as f64;
        mean.later += c.later / runs.len() as f64;
        mean.logged += c.logged / runs.len() as f64;
    }
    println!("  mean: {}", line(&mean));
    Ok(())
}
