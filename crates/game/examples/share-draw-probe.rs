//! Whether the lens's route draws give meso's turning shares, over route seeds, in the starter city
//! from empty at the busiest hour over `minutes` of game time (default 60): for each of `seeds`
//! lens route seeds from 1 (default 6), the lens with walkers, stepped a frame at a time. Each
//! micro vehicle coming on to a link from a gate to a signal or between signals is counted by the
//! next link its route takes as it comes on, if it has drawn one, against what meso's turning
//! shares at the start give for the same vehicles; and again by the next link its route takes as it
//! leaves, those whose plan changed on the link counted apart. A link is worth the hops on to links
//! between signals a vehicle on it makes from there on, on the mean, drawn link by link from meso's
//! turning shares, as in the miss-route probe; the hops drawn are each next link's worth, with one
//! for coming on to it if between signals, against what the shares give. It prints, for each seed
//! and on the mean over them, by the kind of link come on to: vehicles come on, those with a next
//! link drawn, drawn and owed by the shares by the way they turn, and the hops drawn and owed; and
//! the plans changed on the link. A probe; output is evidence about the engine, never about cities.
//!
//!     cargo run --release -p game --example share-draw-probe -- [minutes] [seeds]

use std::collections::HashMap;

use game::{
    busiest_hour, meso_city, Game, MacroDefaults, MesoDefaults, MicroDefaults, PedestrianDefaults, StarterCity, LENS_MAX_SPEED, MICRO_STEP,
};
use sim_core::micro::Route;
use sim_core::network::{LaneGraph, LinkId};

const KINDS: [&str; 2] = ["from a gate", "between signals"];
const TURNS: [&str; 3] = ["left", "straight on", "right"];

/// How a vehicle turns from `from` onto `to`, as the link probe numbers them: 0 left, 1 straight
/// on, 2 right.
fn turn(g: &LaneGraph, from: LinkId, to: LinkId) -> usize {
    let dir = |l: LinkId| {
        let (a, b) = (g.junction(g.link(l).from).position, g.junction(g.link(l).to).position);
        [b[0] - a[0], b[1] - a[1]]
    };
    let (d, e) = (dir(from), dir(to));
    let cross = d[0] * e[1] - d[1] * e[0];
    let dot = d[0] * e[0] + d[1] * e[1];
    if cross.abs() < 1e-6 * dot.abs() && dot > 0.0 {
        1
    } else if cross > 0.0 {
        0
    } else {
        2
    }
}

/// By the kind of link come on to: vehicles come on, those with a next link drawn, drawn and owed
/// by turn, hops drawn and owed; and plans changed on the link.
#[derive(Default, Clone, Copy)]
struct Count {
    on: f64,
    drawn: f64,
    turns: [[f64; 2]; 3],
    hops: [f64; 2],
    changed: f64,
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
    // Each link's ways on, by the link they go to, with their shares summing to one.
    let ways: Vec<Vec<(LinkId, f64)>> = (0..n)
        .map(|l| {
            let shares = meso.turns(LinkId(l));
            let total: f64 = shares.iter().sum();
            meso.movements(LinkId(l))
                .iter()
                .enumerate()
                .map(|(mi, mv)| (mv.to, if total > 0.0 { shares.get(mi).copied().unwrap_or(0.0) / total } else { 0.0 }))
                .collect()
        })
        .collect();
    let hop = |l: LinkId| f64::from(u8::from(kind[l.0] == 1));
    // Each link's worth: the hops on to links between signals from there on, on the mean.
    let mut worth = vec![0.0; n];
    for _ in 0..10_000 {
        let next: Vec<f64> = ways.iter().map(|w| w.iter().map(|&(to, s)| s * (hop(to) + worth[to.0])).sum()).collect();
        let change = next.iter().zip(&worth).map(|(a, b)| (a - b).abs()).fold(0.0, f64::max);
        worth = next;
        if change < 1e-9 {
            break;
        }
    }
    let mut runs = Vec::new();
    for seed in 1..=seeds {
        let mut g = Game::with_seed(&city, micro_d.clone(), &meso_d, &macro_d, seed);
        g.set_walkers(&p)?;
        g.set_speed(LENS_MAX_SPEED);
        // By when it is counted: as it comes on, as it leaves.
        let mut c = [[Count::default(); 2]; 2];
        // Each vehicle's link, the next its route took as it came on and on the step before.
        let mut was: HashMap<u64, (LinkId, Option<LinkId>, Option<LinkId>)> = HashMap::new();
        let tally = |c: &mut Count, l: LinkId, next: Option<LinkId>| {
            c.on += 1.0;
            let Some(to) = next else { return };
            c.drawn += 1.0;
            c.turns[turn(&gr, l, to)][0] += 1.0;
            c.hops[0] += hop(to) + worth[to.0];
            for &(w, s) in &ways[l.0] {
                c.turns[turn(&gr, l, w)][1] += s;
            }
            c.hops[1] += worth[l.0];
        };
        while g.lens().time() < minutes * 60.0 - 1e-9 {
            g.frame(MICRO_STEP / LENS_MAX_SPEED);
            let m = g.lens().micro();
            let mut now = HashMap::new();
            for v in m.vehicles() {
                let l = gr.lane(v.lane).link;
                let next = match v.route() {
                    Route::Path(path) => path.get(v.leg() + 1).map(|&x| gr.lane(x).link),
                    Route::Follow => None,
                };
                let before = was.get(&v.id).copied();
                if let Some((from, first, last)) = before.filter(|b| b.0 != l) {
                    if kind[from.0] < 2 {
                        let k = kind[from.0];
                        tally(&mut c[1][k], from, last);
                        if first.is_some() && first != last {
                            c[1][k].changed += 1.0;
                        }
                    }
                }
                let first = match before {
                    Some((from, first, _)) if from == l => first,
                    _ => {
                        if kind[l.0] < 2 {
                            tally(&mut c[0][kind[l.0]], l, next);
                        }
                        next
                    }
                };
                now.insert(v.id, (l, first, next));
            }
            was = now;
        }
        runs.push(c);
    }
    let line = |c: &Count| {
        let d = c.drawn.max(1.0);
        let t: Vec<String> = (0..3).map(|r| format!("{} {:.3}/{:.3}", TURNS[r], c.turns[r][0] / d, c.turns[r][1] / d)).collect();
        format!(
            "{:.1} on, {:.1} with a next link; drawn/owed {}; hops {:.1}/{:.1}; plans changed {:.1}",
            c.on,
            c.drawn,
            t.join(", "),
            c.hops[0],
            c.hops[1],
            c.changed
        )
    };
    println!(
        "{minutes} min; micro's vehicles by the next link drawn against meso's shares, as they come on to a link and as they leave it:"
    );
    let mut mean = [[Count::default(); 2]; 2];
    let r = runs.len() as f64;
    for (i, c) in runs.iter().enumerate() {
        println!("  seed {}:", i + 1);
        for (w, wn) in ["coming on", "leaving"].iter().enumerate() {
            for (k, kn) in KINDS.iter().enumerate() {
                println!("    {wn} {kn}: {}", line(&c[w][k]));
                let (a, b) = (&mut mean[w][k], &c[w][k]);
                a.on += b.on / r;
                a.drawn += b.drawn / r;
                for t in 0..3 {
                    for x in 0..2 {
                        a.turns[t][x] += b.turns[t][x] / r;
                    }
                }
                a.hops[0] += b.hops[0] / r;
                a.hops[1] += b.hops[1] / r;
                a.changed += b.changed / r;
            }
        }
    }
    println!("  mean:");
    for (w, wn) in ["coming on", "leaving"].iter().enumerate() {
        for (k, kn) in KINDS.iter().enumerate() {
            println!("    {wn} {kn}: {}", line(&mean[w][k]));
        }
    }
    Ok(())
}
