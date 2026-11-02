//! How long each tier keeps its vehicles on links from a gate to a signal and between signals by
//! the way they turn off them, over route seeds, in the starter city from empty at the busiest hour
//! over `minutes` of game time (default 60): for each of `seeds` lens route seeds from 1 (default
//! 6), the lens with walkers and meso alone held for the crossings it has in use, stepped as the
//! link probe steps them. Each tier's vehicle-seconds on links of each kind are summed over its
//! steps by the way each vehicle turns off the link, micro's by the next leg its route takes and
//! meso's by the movement its link's cells hold it for, and so are its vehicles sent on, micro's as
//! they cross on to another link by the leg they planned on the step before and meso's from its
//! log. Vehicle-seconds over vehicles sent on is each tier's mean time on such a link for that
//! turn. It prints, for each seed and on the mean over them, each tier's vehicle-seconds, vehicles
//! sent on and time each, by the kind of link and turn. A probe; output is evidence about the
//! engine, never about cities.
//!
//!     cargo run --release -p game --example turn-time-probe -- [minutes] [seeds]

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

/// One tier's run, by kind of link and turn: vehicle-seconds and vehicles sent on.
type Count = [[(f64, f64); 3]; 2];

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
    if !p.meso_holds {
        return Err("meso-walker-holds does not hand meso the crossings".into());
    }
    let mut runs = Vec::new();
    for seed in 1..=seeds {
        let mut g = Game::with_seed(&city, micro_d.clone(), &meso_d, &macro_d, seed);
        g.set_walkers(&p)?;
        g.set_speed(LENS_MAX_SPEED);
        let mut meso = meso_city(&city, &meso_d, &macro_d, peak);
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
        // Each of meso's movements out of a link of either kind: its link, index, kind and turn.
        let mut watched = Vec::new();
        for (l, &k) in kind.iter().enumerate() {
            if k < 2 {
                for (mi, mv) in meso.movements(LinkId(l)).iter().enumerate() {
                    watched.push((l, mi, k, turn(&gr, LinkId(l), mv.to)));
                }
            }
        }
        let (mut micro, mut mesoc): (Count, Count) = Default::default();
        // Each vehicle's link and the next its route took, on the step before.
        let mut was: HashMap<u64, (LinkId, Option<LinkId>)> = HashMap::new();
        let end = minutes * 60.0 - 1e-9;
        while g.lens().time() < end || meso.time() < end {
            if g.lens().time() <= meso.time() + 1e-9 && g.lens().time() < end {
                g.frame(MICRO_STEP / LENS_MAX_SPEED);
                let mut now = HashMap::new();
                for v in g.lens().micro().vehicles() {
                    let l = gr.lane(v.lane).link;
                    if let Some(&(from, Some(planned))) = was.get(&v.id) {
                        if from != l && kind[from.0] < 2 {
                            micro[kind[from.0]][turn(&gr, from, planned)].1 += 1.0;
                        }
                    }
                    let next = match v.route() {
                        Route::Path(path) => path.get(v.leg() + 1).map(|&x| gr.lane(x).link),
                        Route::Follow => None,
                    };
                    if let Some(to) = next.filter(|_| kind[l.0] < 2) {
                        micro[kind[l.0]][turn(&gr, l, to)].0 += MICRO_STEP;
                    }
                    now.insert(v.id, (l, next));
                }
                was = now;
                continue;
            }
            let m = g.lens().micro();
            for l in 0..n {
                for at_end in [false, true] {
                    meso.set_crossing_in_use(LinkId(l), at_end, m.crossing_walked(LinkId(l), at_end));
                }
            }
            meso.step();
            for &(l, mi, k, r) in &watched {
                mesoc[k][r].0 += meso.movement_vehicles(LinkId(l)).get(mi).copied().unwrap_or(0.0) * meso.dt();
            }
        }
        for &(l, mi, k, r) in &watched {
            mesoc[k][r].1 += meso.log().movement_sent[l].get(mi).copied().unwrap_or(0.0);
        }
        runs.push((micro, mesoc));
    }
    let show = |name: &str, c: &Count| {
        for (k, kn) in KINDS.iter().enumerate() {
            let t: Vec<String> = (0..3)
                .map(|r| {
                    let (s, sent) = c[k][r];
                    format!("{} {s:.0} s over {sent:.1}, {:.2} s each", TURNS[r], s / sent.max(1.0))
                })
                .collect();
            println!("    {name} {kn}: {}", t.join("; "));
        }
    };
    println!("{minutes} min; each tier's vehicle-seconds on links of each kind by the way its vehicles turn off them, vehicles sent on and time each:");
    let r = runs.len() as f64;
    let (mut a, mut b): (Count, Count) = Default::default();
    for (i, (mi, me)) in runs.iter().enumerate() {
        println!("  seed {}:", i + 1);
        show("micro", mi);
        show("meso ", me);
        for k in 0..2 {
            for t in 0..3 {
                a[k][t].0 += mi[k][t].0 / r;
                a[k][t].1 += mi[k][t].1 / r;
                b[k][t].0 += me[k][t].0 / r;
                b[k][t].1 += me[k][t].1 / r;
            }
        }
    }
    println!("  mean:");
    show("micro", &a);
    show("meso ", &b);
    Ok(())
}
