//! How long each tier keeps its vehicles on links from a gate to a signal and between signals, over
//! route seeds, in the starter city from empty at the busiest hour over `minutes` of game time
//! (default 60): for each of `seeds` lens route seeds from 1 (default 6), the lens with walkers and
//! meso alone held for the crossings it has in use, stepped as the link probe steps them. Each
//! tier's vehicle-seconds on links of each kind are summed over its steps, its vehicles on them
//! counted every ten minutes, and its vehicles sent on from them counted, micro's as they cross on
//! to another link and meso's from its log; vehicle-seconds over vehicles sent on is each tier's
//! mean time on such a link. Micro's vehicles are also timed from coming on to a link to leaving
//! it, by the way they turned off it. It prints, for each seed and on the mean over them, each
//! tier's vehicles on links of each kind every ten minutes, its vehicle-seconds and vehicles sent
//! on, and micro's times by turn. A probe; output is evidence about the engine, never about cities.
//!
//!     cargo run --release -p game --example link-time-probe -- [minutes] [seeds]

use std::collections::HashMap;

use game::{
    busiest_hour, meso_city, Game, MacroDefaults, MesoDefaults, MicroDefaults, PedestrianDefaults, StarterCity, LENS_MAX_SPEED, MICRO_STEP,
};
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

/// One tier's run, by kind of link: vehicles on them every ten minutes, vehicle-seconds, vehicles
/// sent on; and micro's vehicles timed off them and their seconds, by turn.
#[derive(Default, Clone)]
struct Count {
    stock: [Vec<f64>; 2],
    seconds: [f64; 2],
    sent: [f64; 2],
    timed: [[(f64, f64); 3]; 2],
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
    if !p.meso_holds {
        return Err("meso-walker-holds does not hand meso the crossings".into());
    }
    let marks = (minutes / 10.0).floor() as usize;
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
        let (mut micro, mut mesoc) = (Count::default(), Count::default());
        // Each vehicle's link and when it came on to it.
        let mut was: HashMap<u64, (LinkId, f64)> = HashMap::new();
        let (mut micro_mark, mut meso_mark) = (1, 1);
        let end = minutes * 60.0 - 1e-9;
        while g.lens().time() < end || meso.time() < end {
            if g.lens().time() <= meso.time() + 1e-9 && g.lens().time() < end {
                g.frame(MICRO_STEP / LENS_MAX_SPEED);
                let m = g.lens().micro();
                let t = m.time();
                let mut now = HashMap::new();
                let mut on = [0.0; 2];
                for v in m.vehicles() {
                    let l = gr.lane(v.lane).link;
                    let since = match was.get(&v.id) {
                        Some(&(from, since)) if from == l => since,
                        Some(&(from, since)) => {
                            if kind[from.0] < 2 {
                                let k = kind[from.0];
                                micro.sent[k] += 1.0;
                                let x = &mut micro.timed[k][turn(&gr, from, l)];
                                x.0 += 1.0;
                                x.1 += t - since;
                            }
                            t
                        }
                        None => t,
                    };
                    if kind[l.0] < 2 {
                        on[kind[l.0]] += 1.0;
                    }
                    now.insert(v.id, (l, since));
                }
                was = now;
                for (k, x) in on.iter().enumerate() {
                    micro.seconds[k] += x * MICRO_STEP;
                }
                if micro_mark <= marks && t >= micro_mark as f64 * 600.0 - 1e-9 {
                    for (k, &x) in on.iter().enumerate() {
                        micro.stock[k].push(x);
                    }
                    micro_mark += 1;
                }
                continue;
            }
            let m = g.lens().micro();
            for l in 0..n {
                for at_end in [false, true] {
                    meso.set_crossing_in_use(LinkId(l), at_end, m.crossing_walked(LinkId(l), at_end));
                }
            }
            meso.step();
            let mut on = [0.0; 2];
            for (l, &k) in kind.iter().enumerate() {
                if k < 2 {
                    on[k] += meso.link_vehicles(LinkId(l));
                }
            }
            for (k, x) in on.iter().enumerate() {
                mesoc.seconds[k] += x * meso.dt();
            }
            if meso_mark <= marks && meso.time() >= meso_mark as f64 * 600.0 - 1e-9 {
                for (k, &x) in on.iter().enumerate() {
                    mesoc.stock[k].push(x);
                }
                meso_mark += 1;
            }
        }
        for (l, &k) in kind.iter().enumerate() {
            if k < 2 {
                mesoc.sent[k] += meso.log().movement_sent[l].iter().sum::<f64>();
            }
        }
        runs.push((micro, mesoc));
    }
    let line = |c: &Count, timed: bool| -> Vec<String> {
        (0..2)
            .map(|k| {
                let stock: Vec<String> = c.stock[k].iter().map(|x| format!("{x:.1}")).collect();
                let mut s = format!(
                    "{}: on every ten minutes {}; {:.0} vehicle-seconds, {:.1} sent on, {:.2} s each",
                    KINDS[k],
                    stock.join(" "),
                    c.seconds[k],
                    c.sent[k],
                    c.seconds[k] / c.sent[k].max(1.0)
                );
                if timed {
                    let t: Vec<String> =
                        (0..3).map(|r| format!("{} {:.2} s", TURNS[r], c.timed[k][r].1 / c.timed[k][r].0.max(1.0))).collect();
                    s += &format!("; timed {}", t.join(", "));
                }
                s
            })
            .collect()
    };
    println!(
        "{minutes} min; each tier's vehicles on links of each kind every ten minutes, vehicle-seconds, vehicles sent on and time each:"
    );
    let r = runs.len() as f64;
    let mut mean = (Count::default(), Count::default());
    for c in [&mut mean.0, &mut mean.1] {
        c.stock = [vec![0.0; marks], vec![0.0; marks]];
    }
    for (i, (mi, me)) in runs.iter().enumerate() {
        println!("  seed {}:", i + 1);
        for s in line(mi, true) {
            println!("    micro {s}");
        }
        for s in line(me, false) {
            println!("    meso  {s}");
        }
        for (a, b) in [(&mut mean.0, mi), (&mut mean.1, me)] {
            for k in 0..2 {
                for (j, x) in b.stock[k].iter().enumerate().take(marks) {
                    a.stock[k][j] += x / r;
                }
                a.seconds[k] += b.seconds[k] / r;
                a.sent[k] += b.sent[k] / r;
                for t in 0..3 {
                    a.timed[k][t].0 += b.timed[k][t].0 / r;
                    a.timed[k][t].1 += b.timed[k][t].1 / r;
                }
            }
        }
    }
    println!("  mean:");
    for s in line(&mean.0, true) {
        println!("    micro {s}");
    }
    for s in line(&mean.1, false) {
        println!("    meso  {s}");
    }
    Ok(())
}
