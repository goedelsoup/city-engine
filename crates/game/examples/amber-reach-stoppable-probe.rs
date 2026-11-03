//! What each tier's left turn sends in the amber of its own line, permissive with both crossings
//! free, against the green before it, with micro's yield-on-amber trials off and on, judging for
//! δ + v/(2a) kept stoppable or while a vehicle could still reach its line, so kept or not, on a link from
//! a gate to a signal or between signals, over route seeds, in the starter city from empty at the
//! busiest hour over `minutes` of game time (default 60): for each of `seeds` lens route seeds from
//! 1 (default 6) and each plan, the lens with walkers and meso alone held for the crossings it has
//! in use, stepped as the link probe steps them. The plans are the trials off; yield on amber kept
//! to vehicles that could still stop; and yield on amber judged while a vehicle could still reach
//! its line within the amber; and that, kept to vehicles that could still stop when their time is up. Left turns, their states and each tier's
//! sends in them are the left-amber-sends probe's; meso's are the same under every plan, as the
//! trials touch only micro. Micro's log gives its conflicts under 1 s of post-encroachment time and
//! its crossings of a line on red over the run. It prints, for each seed and on the mean over them,
//! by plan, those conflicts and crossings on red and, by the kind of link, the left turns watched
//! and, for each tier, the seconds a left turn spends in each state over the run, the sends a left
//! turn in each, and the sends a minute of each.
//! A probe; output is evidence about the engine, never about cities.
//!
//!     cargo run --release -p game --example amber-reach-stoppable-probe -- [minutes] [seeds]

use std::collections::HashMap;

use game::{
    busiest_hour, meso_city, Game, MacroDefaults, MesoDefaults, MicroDefaults, PedestrianDefaults, StarterCity, LENS_MAX_SPEED, MICRO_STEP,
};
use sim_core::micro::{Route, StopLine, Vehicle};
use sim_core::network::{LaneGraph, LinkId};

const KINDS: [&str; 2] = ["from a gate", "between signals"];
const STATES: [&str; 5] =
    ["red", "arrow", "permissive, crossing in use", "permissive, crossings free, green", "permissive, crossings free, amber"];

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

/// A left turn watched: its link, index, the link it goes to, its line, kind of link, and the
/// lines of the movements it gives way to.
struct Left {
    link: usize,
    mi: usize,
    to: LinkId,
    line: StopLine,
    kind: usize,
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
        } else if self.line.is_amber(t) {
            4
        } else {
            3
        }
    }
}

/// By kind of link: left turns watched, and by tier the seconds of each state and the sends in
/// each.
#[derive(Default, Clone, Copy)]
struct Row {
    lefts: f64,
    seconds: [[f64; 5]; 2],
    sent: [[f64; 5]; 2],
}

fn add(a: &mut Row, b: &Row, f: f64) {
    a.lefts += b.lefts * f;
    for t in 0..2 {
        for s in 0..5 {
            a.seconds[t][s] += b.seconds[t][s] * f;
            a.sent[t][s] += b.sent[t][s] * f;
        }
    }
}

/// The plans: the trials off, yield on amber kept stoppable, yield on amber to reach, and to reach kept
/// stoppable.
const PLANS: [&str; 4] = ["trials off", "yield on amber, stoppable", "yield on amber, to reach", "yield on amber, to reach and stoppable"];

/// One plan's run: its rows by kind of link, conflicts under 1 s, and crossings on red.
#[derive(Default, Clone, Copy)]
struct Run {
    rows: [Row; 2],
    conflicts: f64,
    on_red: f64,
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
        let mut by_plan = [Run::default(); 4];
        for (plan, run) in by_plan.iter_mut().enumerate() {
            let mut g = Game::with_seed(&city, micro_d.clone(), &meso_d, &macro_d, seed);
            g.set_yield_on_amber(plan >= 1);
            g.set_yield_on_amber_stoppable(plan == 1 || plan == 3);
            g.set_yield_on_amber_reach(plan >= 2);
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
                    lefts.push(Left { link: l, mi, to: mv.to, line, kind, opposed });
                }
            }
            let by_pair: HashMap<(usize, usize), usize> = lefts.iter().enumerate().map(|(w, x)| ((x.link, x.to.0), w)).collect();
            let mut rows = [Row::default(); 2];
            for x in &lefts {
                rows[x.kind].lefts += 1.0;
            }
            let mut meso_was = vec![0.0; lefts.len()];
            let mut was: HashMap<u64, (LinkId, Option<LinkId>)> = HashMap::new();
            let end = minutes * 60.0 - 1e-9;
            while g.lens().time() < end || meso.time() < end {
                if g.lens().time() <= meso.time() + 1e-9 && g.lens().time() < end {
                    g.frame(MICRO_STEP / LENS_MAX_SPEED);
                    let m = g.lens().micro();
                    let now = m.time();
                    let states: Vec<usize> = lefts.iter().map(|x| x.state(now, |l, e| m.crossing_walked(l, e))).collect();
                    for (x, &s) in lefts.iter().zip(&states) {
                        rows[x.kind].seconds[0][s] += MICRO_STEP;
                    }
                    let mut now_on = HashMap::new();
                    for v in m.vehicles() {
                        let l = gr.lane(v.lane).link;
                        let next = next_link(&gr, v);
                        if let Some(&(from, Some(planned))) = was.get(&v.id) {
                            if from != l && planned == l {
                                if let Some(&w) = by_pair.get(&(from.0, planned.0)) {
                                    rows[lefts[w].kind].sent[0][states[w]] += 1.0;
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
                let start = meso.time();
                let states: Vec<usize> = lefts.iter().map(|x| x.state(start, |l, e| meso.crossing_walked(l, e))).collect();
                meso.step();
                let dt = meso.dt();
                for (w, x) in lefts.iter().enumerate() {
                    let sent = meso.log().movement_sent[x.link][x.mi];
                    let r = &mut rows[x.kind];
                    r.sent[1][states[w]] += sent - meso_was[w];
                    r.seconds[1][states[w]] += dt;
                    meso_was[w] = sent;
                }
            }
            let log = g.lens().micro().log();
            run.rows = rows;
            run.conflicts = log.conflicts.iter().filter(|c| c.pet < 1.0).count() as f64;
            run.on_red = log.crossings.iter().filter(|c| c.on_red).count() as f64;
        }
        runs.push(by_plan);
    }
    let show = |c: &[Row; 2]| {
        for (k, kn) in KINDS.iter().enumerate() {
            let x = c[k];
            let lefts = x.lefts.max(1.0);
            println!("    {kn}: {:.0} left turns", x.lefts);
            for (t, tn) in ["micro", "meso"].iter().enumerate() {
                println!("      {tn}:");
                for (s, sn) in STATES.iter().enumerate() {
                    println!(
                        "        {sn}: seconds a left turn {:.0}, sends a left turn {:.2}, sends a minute {:.2}",
                        x.seconds[t][s] / lefts,
                        x.sent[t][s] / lefts,
                        60.0 * x.sent[t][s] / x.seconds[t][s].max(1e-9)
                    );
                }
            }
        }
    };
    let show_plans = |runs: &[Run; 4]| {
        for (plan, pn) in PLANS.iter().enumerate() {
            let x = &runs[plan];
            println!("   {pn}: micro conflicts under 1 s {:.1}, crossings on red {:.1}", x.conflicts, x.on_red);
            show(&x.rows);
        }
    };
    println!("{minutes} min; what each tier's left turn sends in each state of its signal, by micro's yield-on-amber plan:");
    let r = runs.len() as f64;
    let mut mean = [Run::default(); 4];
    for (i, run) in runs.iter().enumerate() {
        println!("  seed {}:", i + 1);
        show_plans(run);
        for (m, x) in mean.iter_mut().zip(run) {
            m.conflicts += x.conflicts / r;
            m.on_red += x.on_red / r;
            for k in 0..2 {
                add(&mut m.rows[k], &x.rows[k], 1.0 / r);
            }
        }
    }
    println!("  mean:");
    show_plans(&mean);
    Ok(())
}
