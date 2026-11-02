//! Where each tier's time on a link from a gate to a signal or between signals goes, moving or
//! queued, by the way its vehicles turn off it, over route seeds, in the starter city from empty at
//! the busiest hour over `minutes` of game time (default 60): for each of `seeds` lens route seeds
//! from 1 (default 6), the lens with walkers and meso alone held for the crossings it has in use,
//! stepped as the link probe steps them. Each tier's vehicle-seconds and vehicles sent on are
//! summed by the way each vehicle turns off its link as the turn-time probe sums them. Micro's are
//! split by the vehicle's speed, those below 2 m/s queued; meso's moving time is each vehicle sent
//! on's time to drive the link at its free speed, the rest queued. Beside them, meso's movements of
//! each turn: how many, their lanes, how many give way, the share of the run their line is green
//! and the vehicles each lane sends on. It prints, for each seed and on the mean over them, each
//! tier's time each, moving and queued, by the kind of link and turn, and meso's movements. A
//! probe; output is evidence about the engine, never about cities.
//!
//!     cargo run --release -p game --example queue-time-probe -- [minutes] [seeds]

use std::collections::HashMap;

use game::{
    busiest_hour, meso_city, Game, MacroDefaults, MesoDefaults, MicroDefaults, PedestrianDefaults, StarterCity, LENS_MAX_SPEED, MICRO_STEP,
};
use sim_core::micro::Route;
use sim_core::network::{LaneGraph, LinkId};

const KINDS: [&str; 2] = ["from a gate", "between signals"];
const TURNS: [&str; 3] = ["left", "straight on", "right"];
/// Below this speed, m/s, a micro vehicle counts as queued.
const QUEUED: f64 = 2.0;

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

/// One tier's run, by kind of link and turn: vehicle-seconds, vehicles sent on and seconds moving.
#[derive(Default, Clone, Copy)]
struct Row {
    seconds: f64,
    sent: f64,
    moving: f64,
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
    let mut runs = Vec::new();
    // Meso's movements by kind and turn: count, lanes, giving way, green seconds; the same each
    // seed.
    let mut shape: [[(f64, f64, f64, f64); 3]; 2] = [[(0.0, 0.0, 0.0, 0.0); 3]; 2];
    for seed in 1..=seeds {
        let mut g = Game::with_seed(&city, micro_d.clone(), &meso_d, &macro_d, seed);
        g.set_walkers(&p)?;
        g.set_speed(LENS_MAX_SPEED);
        let mut meso = meso_city(&city, &meso_d, &macro_d, peak);
        let gr = meso.graph().clone();
        let n = gr.link_count();
        let free = meso.flow_density().free_speed();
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
        // Each of meso's movements out of a link of either kind: its link, index, kind, turn, line.
        let mut watched = Vec::new();
        shape = [[(0.0, 0.0, 0.0, 0.0); 3]; 2];
        for (l, &k) in kind.iter().enumerate() {
            if k < 2 {
                for (mi, mv) in meso.movements(LinkId(l)).iter().enumerate() {
                    let r = turn(&gr, LinkId(l), mv.to);
                    watched.push((l, mi, k, r, mv.signal));
                    let x = &mut shape[k][r];
                    x.0 += 1.0;
                    x.1 += mv.lanes as f64;
                    x.2 += f64::from(u8::from(mv.yields.is_some()));
                }
            }
        }
        let (mut micro, mut mesoc) = ([[Row::default(); 3]; 2], [[Row::default(); 3]; 2]);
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
                            micro[kind[from.0]][turn(&gr, from, planned)].sent += 1.0;
                        }
                    }
                    let next = match v.route() {
                        Route::Path(path) => path.get(v.leg() + 1).map(|&x| gr.lane(x).link),
                        Route::Follow => None,
                    };
                    if let Some(to) = next.filter(|_| kind[l.0] < 2) {
                        let x = &mut micro[kind[l.0]][turn(&gr, l, to)];
                        x.seconds += MICRO_STEP;
                        if v.v >= QUEUED {
                            x.moving += MICRO_STEP;
                        }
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
            let t = meso.time();
            meso.step();
            for &(l, mi, k, r, line) in &watched {
                mesoc[k][r].seconds += meso.movement_vehicles(LinkId(l)).get(mi).copied().unwrap_or(0.0) * meso.dt();
                if seed == 1 && line.is_some_and(|s| s.is_green(t)) {
                    shape[k][r].3 += meso.dt();
                }
            }
        }
        for &(l, mi, k, r, _) in &watched {
            let sent = meso.log().movement_sent[l].get(mi).copied().unwrap_or(0.0);
            mesoc[k][r].sent += sent;
            mesoc[k][r].moving += sent * gr.link(LinkId(l)).length / free;
        }
        runs.push((micro, mesoc));
    }
    let show = |name: &str, c: &[[Row; 3]; 2]| {
        for (k, kn) in KINDS.iter().enumerate() {
            let t: Vec<String> = (0..3)
                .map(|r| {
                    let x = c[k][r];
                    let d = x.sent.max(1.0);
                    format!(
                        "{} {:.2} s each, {:.2} moving, {:.2} queued",
                        TURNS[r],
                        x.seconds / d,
                        x.moving / d,
                        (x.seconds - x.moving) / d
                    )
                })
                .collect();
            println!("    {name} {kn}: {}", t.join("; "));
        }
    };
    println!("{minutes} min; each tier's time each on links of each kind by the way its vehicles turn off them, moving and queued:");
    let r = runs.len() as f64;
    let (mut a, mut b) = ([[Row::default(); 3]; 2], [[Row::default(); 3]; 2]);
    for (i, (mi, me)) in runs.iter().enumerate() {
        println!("  seed {}:", i + 1);
        show("micro", mi);
        show("meso ", me);
        for k in 0..2 {
            for t in 0..3 {
                for (acc, x) in [(&mut a[k][t], mi[k][t]), (&mut b[k][t], me[k][t])] {
                    acc.seconds += x.seconds / r;
                    acc.sent += x.sent / r;
                    acc.moving += x.moving / r;
                }
            }
        }
    }
    println!("  mean:");
    show("micro", &a);
    show("meso ", &b);
    println!("meso's movements:");
    for (k, kn) in KINDS.iter().enumerate() {
        for (t, tn) in TURNS.iter().enumerate() {
            let (c, lanes, yields, green) = shape[k][t];
            println!(
                "  {kn}, {tn}: {c:.0} movements, {lanes:.0} lanes, {yields:.0} giving way, green {:.3} of the run, {:.1} sent on a lane",
                green / (c.max(1.0) * minutes * 60.0),
                b[k][t].sent / lanes.max(1.0)
            );
        }
    }
    Ok(())
}
