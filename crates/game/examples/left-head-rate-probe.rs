//! What each tier's left turn sends in each state of its signal while a left-turner waits at its
//! head, on a link from a gate to a signal or between signals, over route seeds, in the starter
//! city from empty at the busiest hour over `minutes` of game time (default 60): for each of
//! `seeds` lens route seeds from 1 (default 6), the lens with walkers and meso alone held for the
//! crossings it has in use, stepped as the link probe steps them. Left turns, their states and each
//! tier's sends in them are the left-part-sends probe's. A tier's left turn is held at its head on
//! a step when, as the step begins, it has one left-turner or more within the length of meso's last
//! cell of the line: micro's on the link bound for the link the left turn goes to, and meso's the
//! left movement's vehicles in its last cell. It prints, for each seed and on the mean over them,
//! by the kind of link and for each tier, the seconds a left turn spends in each state, the share
//! of them held at its head, and the sends a minute of each while held and while not.
//! A probe; output is evidence about the engine, never about cities.
//!
//!     cargo run --release -p game --example left-head-rate-probe -- [minutes] [seeds]

use std::collections::HashMap;

use game::{
    busiest_hour, meso_city, Game, MacroDefaults, MesoDefaults, MicroDefaults, PedestrianDefaults, StarterCity, LENS_MAX_SPEED, MICRO_STEP,
};
use sim_core::micro::{Route, StopLine, Vehicle};
use sim_core::network::{LaneGraph, LinkId};

const KINDS: [&str; 2] = ["from a gate", "between signals"];
const STATES: [&str; 4] = ["red", "arrow", "permissive, crossing in use", "permissive, crossings free"];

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

fn open(s: &StopLine, t: f64) -> bool {
    s.is_green(t) || s.is_amber(t)
}

/// A left turn watched: its link, index, the link it goes to, its line, kind of link, its cell
/// length, and the lines of the movements it gives way to.
struct Left {
    link: usize,
    mi: usize,
    to: LinkId,
    line: StopLine,
    kind: usize,
    cell: f64,
    opposed: Vec<StopLine>,
}

impl Left {
    /// The state of the left turn at `t`, by `walked(link, at_end)` for its crossings.
    fn state(&self, t: f64, walked: impl Fn(LinkId, bool) -> bool) -> usize {
        if !open(&self.line, t) {
            0
        } else if !self.opposed.iter().any(|o| open(o, t)) {
            1
        } else if walked(LinkId(self.link), true) || walked(self.to, false) {
            2
        } else {
            3
        }
    }
}

/// By kind of link: left turns watched, and by tier, state, and whether held at the head or not,
/// the seconds and the sends.
#[derive(Default, Clone, Copy)]
struct Row {
    lefts: f64,
    seconds: [[[f64; 2]; 4]; 2],
    sent: [[[f64; 2]; 4]; 2],
}

fn add(a: &mut Row, b: &Row, f: f64) {
    a.lefts += b.lefts * f;
    for t in 0..2 {
        for s in 0..4 {
            for h in 0..2 {
                a.seconds[t][s][h] += b.seconds[t][s][h] * f;
                a.sent[t][s][h] += b.sent[t][s][h] * f;
            }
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
                let Some(line) = mv.signal else { continue };
                if turn(&gr, LinkId(l), mv.to) != 0 {
                    continue;
                }
                let opposed = mv.yields.as_ref().map_or(Vec::new(), |y| {
                    y.to.iter().filter_map(|&(a, b)| meso.movements(a).iter().find(|o| o.to == b)?.signal).collect()
                });
                let kind = usize::from(!edge(link.from));
                lefts.push(Left { link: l, mi, to: mv.to, line, kind, cell: meso.cell_length(LinkId(l)), opposed });
            }
        }
        let by_pair: HashMap<(usize, usize), usize> = lefts.iter().enumerate().map(|(w, x)| ((x.link, x.to.0), w)).collect();
        let mut rows = [Row::default(); 2];
        for x in &lefts {
            rows[x.kind].lefts += 1.0;
        }
        let mut meso_was = vec![0.0; lefts.len()];
        let mut was: HashMap<u64, (LinkId, Option<LinkId>)> = HashMap::new();
        // Whether each left turn held a left-turner at its head as micro's step began.
        let mut held = vec![0usize; lefts.len()];
        let end = minutes * 60.0 - 1e-9;
        while g.lens().time() < end || meso.time() < end {
            if g.lens().time() <= meso.time() + 1e-9 && g.lens().time() < end {
                g.frame(MICRO_STEP / LENS_MAX_SPEED);
                let m = g.lens().micro();
                let now = m.time();
                let states: Vec<usize> = lefts.iter().map(|x| x.state(now, |l, e| m.crossing_walked(l, e))).collect();
                for ((x, &s), &h) in lefts.iter().zip(&states).zip(&held) {
                    rows[x.kind].seconds[0][s][h] += MICRO_STEP;
                }
                let mut now_held = vec![0usize; lefts.len()];
                let mut now_on = HashMap::new();
                for v in m.vehicles() {
                    let l = gr.lane(v.lane).link;
                    let next = next_link(&gr, v);
                    if let Some(&(from, Some(planned))) = was.get(&v.id) {
                        if from != l && planned == l {
                            if let Some(&w) = by_pair.get(&(from.0, planned.0)) {
                                rows[lefts[w].kind].sent[0][states[w]][held[w]] += 1.0;
                            }
                        }
                    }
                    if let Some(&w) = next.and_then(|next| by_pair.get(&(l.0, next.0))) {
                        if gr.lane_length(v.lane) - v.s < lefts[w].cell {
                            now_held[w] = 1;
                        }
                    }
                    now_on.insert(v.id, (l, next));
                }
                was = now_on;
                held = now_held;
                continue;
            }
            let m = g.lens().micro();
            for l in 0..n {
                for at_end in [false, true] {
                    meso.set_crossing_in_use(LinkId(l), at_end, m.crossing_walked(LinkId(l), at_end));
                }
            }
            let start = meso.time();
            let states: Vec<usize> = lefts.iter().map(|x| x.state(start, |l, e| meso.crossing_walked(l, e))).collect();
            let meso_held: Vec<usize> = lefts
                .iter()
                .map(|x| {
                    let last = meso.densities(LinkId(x.link)).len() - 1;
                    usize::from(meso.cell_vehicles(LinkId(x.link), last)[x.mi] >= 1.0)
                })
                .collect();
            meso.step();
            let dt = meso.dt();
            for (w, x) in lefts.iter().enumerate() {
                let sent = meso.log().movement_sent[x.link][x.mi];
                let r = &mut rows[x.kind];
                r.sent[1][states[w]][meso_held[w]] += sent - meso_was[w];
                r.seconds[1][states[w]][meso_held[w]] += dt;
                meso_was[w] = sent;
            }
        }
        runs.push(rows);
    }
    let show = |c: &[Row; 2]| {
        for (k, kn) in KINDS.iter().enumerate() {
            let x = c[k];
            let lefts = x.lefts.max(1.0);
            println!("    {kn}: {:.0} left turns", x.lefts);
            for (t, tn) in ["micro", "meso"].iter().enumerate() {
                println!("      {tn}:");
                for (s, sn) in STATES.iter().enumerate() {
                    let [not, held] = x.seconds[t][s];
                    let rate = |h: usize| 60.0 * x.sent[t][s][h] / x.seconds[t][s][h].max(1e-9);
                    println!(
                        "        {sn}: seconds a left turn {:.0}, share held at its head {:.3}; sends a minute held {:.2}, not {:.2}",
                        (not + held) / lefts,
                        held / (not + held).max(1e-9),
                        rate(1),
                        rate(0)
                    );
                }
            }
        }
    };
    println!("{minutes} min; what each tier's left turn sends in each state of its signal, held at its head or not:");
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
