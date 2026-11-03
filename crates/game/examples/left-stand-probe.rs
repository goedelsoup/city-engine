//! Where on the link to their left turn each tier's left-turners stand, by distance back from the
//! line, on a link from a gate to a signal or between signals, over route seeds, in the starter
//! city from empty at the busiest hour over `minutes` of game time (default 60): for each of
//! `seeds` lens route seeds from 1 (default 6), the lens with walkers and meso alone held for the
//! crossings it has in use, stepped as the link probe steps them. Left turns and left-turners are
//! the left-time probe's: micro's the vehicles on the link bound for the link the left turn goes
//! to, standing below 0.1 m/s, at the distance from the front of each to the end of its lane;
//! meso's the left movement's vehicles in the cells back from the line while each is past the
//! critical density. Each is summed over each step times the step into bands of distance by meso's
//! cells on the link, the first cell back from the line, the second, the third, and the rest, and
//! divided by the tier's sends. It prints, for each seed and on the mean over them, by the kind of
//! link, the left turns watched, the cell length on the mean, and, for each tier, its sends and the
//! seconds each send spent standing in each band and in all; and for micro, the seconds a send
//! spent standing within 8 m of the line, about where the first vehicle stands. A probe; output is evidence about the engine, never about cities.
//!
//!     cargo run --release -p game --example left-stand-probe -- [minutes] [seeds]

use std::collections::HashMap;

use game::{
    busiest_hour, meso_city, Game, MacroDefaults, MesoDefaults, MicroDefaults, PedestrianDefaults, StarterCity, LENS_MAX_SPEED, MICRO_STEP,
};
use sim_core::micro::{Route, Vehicle};
use sim_core::network::{LaneGraph, LinkId};

const KINDS: [&str; 2] = ["from a gate", "between signals"];
const TIERS: [&str; 2] = ["micro", "meso"];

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

/// The link a micro vehicle goes on to next, if it follows a path.
fn next_link(g: &LaneGraph, v: &Vehicle) -> Option<LinkId> {
    match v.route() {
        Route::Path(p) => p.get(v.leg() + 1).map(|&x| g.lane(x).link),
        Route::Follow => None,
    }
}

/// A left turn watched: its link, index, the link it goes to and kind of link.
struct Left {
    link: usize,
    mi: usize,
    to: LinkId,
    kind: usize,
}

/// The band, by cells of length `cell` back from the line, the distance `d` falls in.
fn band(d: f64, cell: f64) -> usize {
    ((d / cell) as usize).min(3)
}

/// By tier: left turns watched, sends, and vehicle-seconds of left-turners standing by band.
#[derive(Default, Clone, Copy)]
struct Row {
    lefts: f64,
    cell: f64,
    sent: [f64; 2],
    standing: [[f64; 4]; 2],
    head: f64,
}

fn add(a: &mut Row, b: &Row, f: f64) {
    a.lefts += b.lefts * f;
    a.cell += b.cell * f;
    a.head += b.head * f;
    for t in 0..2 {
        a.sent[t] += b.sent[t] * f;
        for k in 0..4 {
            a.standing[t][k] += b.standing[t][k] * f;
        }
    }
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
    for seed in 1..=seeds {
        let mut g = Game::with_seed(&city, micro_d.clone(), &meso_d, &macro_d, seed);
        g.set_walkers(&p)?;
        g.set_speed(LENS_MAX_SPEED);
        let mut meso = meso_city(&city, &meso_d, &macro_d, peak);
        let critical = meso.flow_density().critical();
        let gr = meso.graph().clone();
        let n = gr.link_count();
        let edge = |j| {
            let q = gr.junction(j).position;
            q[0].min(q[1]) < city.grid.edge - 1e-6
                || q[0].max(q[1]) > city.grid.edge + (city.grid.columns.max(city.grid.rows) - 1) as f64 * city.grid.block + 1e-6
        };
        let mut lefts = Vec::new();
        for l in 0..n {
            let link = gr.link(LinkId(l));
            if edge(link.to) {
                continue;
            }
            for (mi, mv) in meso.movements(LinkId(l)).iter().enumerate() {
                if mv.signal.is_some() && turn(&gr, LinkId(l), mv.to) == 0 {
                    lefts.push(Left { link: l, mi, to: mv.to, kind: usize::from(!edge(link.from)) });
                }
            }
        }
        let cells: Vec<f64> = lefts.iter().map(|x| meso.cell_length(LinkId(x.link))).collect();
        let by_pair: HashMap<(usize, usize), usize> = lefts.iter().enumerate().map(|(w, x)| ((x.link, x.to.0), w)).collect();
        let mut rows = [Row::default(); 2];
        for (x, c) in lefts.iter().zip(&cells) {
            rows[x.kind].lefts += 1.0;
            rows[x.kind].cell += c;
        }
        for r in &mut rows {
            r.cell /= r.lefts.max(1.0);
        }
        let mut meso_was = vec![0.0; lefts.len()];
        let mut was: HashMap<u64, (LinkId, Option<LinkId>)> = HashMap::new();
        let end = minutes * 60.0 - 1e-9;
        while g.lens().time() < end || meso.time() < end {
            if g.lens().time() <= meso.time() + 1e-9 && g.lens().time() < end {
                g.frame(MICRO_STEP / LENS_MAX_SPEED);
                let m = g.lens().micro();
                let mut now_on = HashMap::new();
                for v in m.vehicles() {
                    let l = gr.lane(v.lane).link;
                    let next = next_link(&gr, v);
                    if let Some(&(from, Some(planned))) = was.get(&v.id) {
                        if from != l && planned == l {
                            if let Some(&w) = by_pair.get(&(from.0, planned.0)) {
                                rows[lefts[w].kind].sent[0] += 1.0;
                            }
                        }
                    }
                    if let Some(&w) = next.and_then(|next| by_pair.get(&(l.0, next.0))) {
                        let r = &mut rows[lefts[w].kind];
                        if v.v < 0.1 {
                            let d = gr.lane_length(v.lane) - v.s;
                            r.standing[0][band(d, cells[w])] += MICRO_STEP;
                            if d < 8.0 {
                                r.head += MICRO_STEP;
                            }
                        }
                    }
                    now_on.insert(v.id, (l, next));
                }
                was = now_on;
                continue;
            }
            let m = g.lens().micro();
            for l in 0..n {
                for at_end in [false, true] {
                    meso.set_crossing_in_use(LinkId(l), at_end, m.crossing_walked(LinkId(l), at_end));
                }
            }
            meso.step();
            let dt = meso.dt();
            for (w, x) in lefts.iter().enumerate() {
                let sent = meso.log().movement_sent[x.link][x.mi];
                let r = &mut rows[x.kind];
                r.sent[1] += sent - meso_was[w];
                meso_was[w] = sent;
                let link = LinkId(x.link);
                let (k, cell) = (meso.densities(link), meso.cell_length(link));
                for c in (0..k.len()).rev() {
                    if k[c] <= critical {
                        break;
                    }
                    let d = (k.len() - c) as f64 * cell - cell / 2.0;
                    r.standing[1][band(d, cell)] += meso.cell_vehicles(link, c)[x.mi] * dt;
                }
            }
        }
        runs.push(rows);
    }
    let show = |c: &[Row; 2]| {
        for (k, kn) in KINDS.iter().enumerate() {
            let x = c[k];
            println!("    {kn}: {:.0} left turns, cells {:.1} m", x.lefts, x.cell);
            for (t, tn) in TIERS.iter().enumerate() {
                let sent = x.sent[t].max(1e-9);
                let s = x.standing[t].map(|v| v / sent);
                println!(
                    "      {tn}: sent {:.1}; seconds a send standing in the first cell {:.2}, second {:.2}, third {:.2}, the rest {:.2}, all {:.2}",
                    x.sent[t],
                    s[0],
                    s[1],
                    s[2],
                    s[3],
                    s.iter().sum::<f64>()
                );
                if t == 0 {
                    println!("        within 8 m of the line {:.2}", x.head / sent);
                }
            }
        }
    };
    println!("{minutes} min; where each tier's left-turners stand, by distance back from the line:");
    let r = runs.len() as f64;
    let mut mean = [Row::default(); 2];
    for (i, run) in runs.iter().enumerate() {
        println!("  seed {}:", i + 1);
        show(run);
        for k in 0..2 {
            add(&mut mean[k], &run[k], 1.0 / r);
        }
    }
    println!("  mean:");
    show(&mean);
    Ok(())
}
