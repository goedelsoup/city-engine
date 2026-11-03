//! What meso's left turns send with and without the queue clearing first, beside micro's, by the
//! seconds since the permissive part of a left turn's green began and since its crossings last
//! cleared in it, on a link from a gate to a signal or between signals, over route seeds, in the
//! starter city from empty at the busiest hour over `minutes` of game time (default 60): for each
//! of `seeds` lens route seeds from 1 (default 6), the lens with walkers and two mesos held for the
//! crossings it has in use, one as it is and one with [`MesoSim::set_queue_clears_first`], each
//! stepped as the link probe steps them. A left turn is permissive while its own line and any line
//! of the movements it gives way to, by meso's, are green or amber, as the left-at-red probe has
//! it, and its part begins on the first step that is; its crossings clear as the since-clear probe
//! has them. Each tier counts its left turn's sends, micro's as they cross on to the link they go
//! to and meso's from its log, by 3 s bins since the part began up to 39 s and beyond, and by whole
//! seconds since a clear up to 12 and beyond; and over the whole run each tier's left sends and
//! the sends of the movements they give way to, and each meso's vehicles exited and vehicle
//! seconds. It prints, for each seed and on the mean over them, by the kind of link, each tier's
//! parts and clears and those sends, each a part or a clear.
//! A probe; output is evidence about the engine, never about cities.
//!
//!     cargo run --release -p game --example clears-first-probe -- [minutes] [seeds]
//!
//! [`MesoSim::set_queue_clears_first`]: sim_core::meso::MesoSim::set_queue_clears_first

use std::collections::HashMap;

use game::{
    busiest_hour, meso_city, Game, MacroDefaults, MesoDefaults, MicroDefaults, PedestrianDefaults, StarterCity, LENS_MAX_SPEED, MICRO_STEP,
};
use sim_core::meso::MesoSim;
use sim_core::micro::{Route, StopLine};
use sim_core::network::{LaneGraph, LinkId};

const KINDS: [&str; 2] = ["from a gate", "between signals"];
const TIERS: [&str; 3] = ["micro", "meso", "meso clearing first"];
const PART_BINS: usize = 14;
const CLEAR_BINS: usize = 13;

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

fn open(s: &StopLine, t: f64) -> bool {
    s.is_green(t) || s.is_amber(t)
}

/// A left turn watched: its link, index, the link it goes to, its line, kind of link, and the
/// movements it gives way to as (link, index, line).
struct Left {
    link: usize,
    mi: usize,
    to: LinkId,
    line: StopLine,
    kind: usize,
    opposed: Vec<(usize, usize, StopLine)>,
}

impl Left {
    fn permissive(&self, t: f64) -> bool {
        open(&self.line, t) && self.opposed.iter().any(|o| open(&o.2, t))
    }

    fn held(&self, walked: impl Fn(LinkId, bool) -> bool) -> bool {
        walked(LinkId(self.link), true) || walked(self.to, false)
    }
}

/// One tier's watch of a left turn: when its permissive part and its clear began, and whether it
/// was held at its last step.
#[derive(Clone, Copy, Default)]
struct Watch {
    part: Option<f64>,
    clear: Option<f64>,
    was_held: bool,
}

impl Watch {
    /// Moves the watch to time `t`, counting a part or clear begun into `row` for tier `k`.
    fn at(&mut self, x: &Left, t: f64, held: bool, row: &mut Row, k: usize) {
        if !x.permissive(t) {
            self.part = None;
        } else if self.part.is_none() {
            self.part = Some(t);
            row.parts[k] += 1.0;
        }
        if !x.permissive(t) || held {
            self.clear = None;
        } else if self.was_held {
            self.clear = Some(t);
            row.clears[k] += 1.0;
        }
        self.was_held = held && x.permissive(t);
    }

    /// Counts `n` sent at time `t` into `row` for tier `k`.
    fn sent(&self, t: f64, n: f64, row: &mut Row, k: usize) {
        if let Some(p) = self.part {
            row.by_part[((t - p).max(0.0) / 3.0).floor().min((PART_BINS - 1) as f64) as usize][k] += n;
        }
        if let Some(c) = self.clear {
            row.by_clear[((t - c).max(0.0).floor() as usize).min(CLEAR_BINS - 1)][k] += n;
        }
    }
}

/// By kind of link, each tier's parts, clears and sends by the seconds since them, and whole-run
/// left and opposed sends.
#[derive(Default, Clone, Copy)]
struct Row {
    parts: [f64; 3],
    clears: [f64; 3],
    by_part: [[f64; 3]; PART_BINS],
    by_clear: [[f64; 3]; CLEAR_BINS],
    left: [f64; 3],
    opposed: [f64; 3],
}

fn add(a: &mut Row, b: &Row, f: f64) {
    for k in 0..3 {
        a.parts[k] += b.parts[k] * f;
        a.clears[k] += b.clears[k] * f;
        a.left[k] += b.left[k] * f;
        a.opposed[k] += b.opposed[k] * f;
        for i in 0..PART_BINS {
            a.by_part[i][k] += b.by_part[i][k] * f;
        }
        for i in 0..CLEAR_BINS {
            a.by_clear[i][k] += b.by_clear[i][k] * f;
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
    let mut totals = Vec::new();
    for seed in 1..=seeds {
        let mut g = Game::with_seed(&city, micro_d.clone(), &meso_d, &macro_d, seed);
        g.set_walkers(&p)?;
        g.set_speed(LENS_MAX_SPEED);
        let mut mesos = [meso_city(&city, &meso_d, &macro_d, peak), meso_city(&city, &meso_d, &macro_d, peak)];
        mesos[1].set_queue_clears_first(true);
        let gr = mesos[0].graph().clone();
        let n = gr.link_count();
        let edge = |j| {
            let q = gr.junction(j).position;
            q[0].min(q[1]) < city.grid.edge - 1e-6
                || q[0].max(q[1]) > city.grid.edge + (city.grid.columns.max(city.grid.rows) - 1) as f64 * city.grid.block + 1e-6
        };
        let meso = &mesos[0];
        let mut lefts = Vec::new();
        for l in 0..n {
            let link = gr.link(LinkId(l));
            if edge(link.to) {
                continue;
            }
            for (mi, mv) in meso.movements(LinkId(l)).iter().enumerate() {
                let (Some(line), Some(y)) = (mv.signal, mv.yields.as_ref()) else { continue };
                if turn(&gr, LinkId(l), mv.to) != 0 {
                    continue;
                }
                let opposed =
                    y.to.iter()
                        .filter_map(|&(a, b)| {
                            let ms = meso.movements(a);
                            let oi = ms.iter().position(|o| o.to == b)?;
                            Some((a.0, oi, ms[oi].signal?))
                        })
                        .collect();
                lefts.push(Left { link: l, mi, to: mv.to, line, kind: usize::from(!edge(link.from)), opposed });
            }
        }
        let by_pair: HashMap<(usize, usize), usize> = lefts.iter().enumerate().map(|(w, x)| ((x.link, x.to.0), w)).collect();
        let mut opposing: HashMap<(usize, usize), Vec<usize>> = HashMap::new();
        for (w, x) in lefts.iter().enumerate() {
            for &(a, oi, _) in &x.opposed {
                opposing.entry((a, meso.movements(LinkId(a))[oi].to.0)).or_default().push(w);
            }
        }
        let mut rows = [Row::default(); 2];
        let mut watch = vec![[Watch::default(); 3]; lefts.len()];
        let mut was: HashMap<u64, (LinkId, Option<LinkId>)> = HashMap::new();
        let mut meso_was: Vec<[(f64, f64); 2]> = vec![[(0.0, 0.0); 2]; lefts.len()];
        let end = minutes * 60.0 - 1e-9;
        let time = |m: &[MesoSim; 2]| m[0].time();
        while g.lens().time() < end || time(&mesos) < end {
            if g.lens().time() <= time(&mesos) + 1e-9 && g.lens().time() < end {
                g.frame(MICRO_STEP / LENS_MAX_SPEED);
                let m = g.lens().micro();
                let now = m.time();
                let mut now_on = HashMap::new();
                let mut sent = Vec::new();
                for v in m.vehicles() {
                    let l = gr.lane(v.lane).link;
                    if let Some(&(from, Some(planned))) = was.get(&v.id) {
                        if from != l && planned == l {
                            sent.push((from.0, planned.0));
                        }
                    }
                    let next = match v.route() {
                        Route::Path(path) => path.get(v.leg() + 1).map(|&x| gr.lane(x).link),
                        Route::Follow => None,
                    };
                    now_on.insert(v.id, (l, next));
                }
                for (w, x) in lefts.iter().enumerate() {
                    let held = x.held(|l, e| m.crossing_walked(l, e));
                    watch[w][0].at(x, now, held, &mut rows[x.kind], 0);
                }
                for pair in sent {
                    if let Some(&w) = by_pair.get(&pair) {
                        let r = &mut rows[lefts[w].kind];
                        watch[w][0].sent(now, 1.0, r, 0);
                        r.left[0] += 1.0;
                    }
                    for &w in opposing.get(&pair).map_or(&[][..], |v| v.as_slice()) {
                        rows[lefts[w].kind].opposed[0] += 1.0;
                    }
                }
                was = now_on;
                continue;
            }
            let m = g.lens().micro();
            for meso in &mut mesos {
                for l in 0..n {
                    for at_end in [false, true] {
                        meso.set_crossing_in_use(LinkId(l), at_end, m.crossing_walked(LinkId(l), at_end));
                    }
                }
            }
            let start = time(&mesos);
            for (k, meso) in mesos.iter_mut().enumerate() {
                for (w, x) in lefts.iter().enumerate() {
                    let held = x.held(|l, e| meso.crossing_walked(l, e));
                    watch[w][k + 1].at(x, start, held, &mut rows[x.kind], k + 1);
                }
                meso.step();
                let log = &meso.log().movement_sent;
                for (w, x) in lefts.iter().enumerate() {
                    let own = log[x.link][x.mi];
                    let opp: f64 = x.opposed.iter().map(|&(a, oi, _)| log[a][oi]).sum();
                    let (d, e) = (own - meso_was[w][k].0, opp - meso_was[w][k].1);
                    meso_was[w][k] = (own, opp);
                    let r = &mut rows[x.kind];
                    watch[w][k + 1].sent(start, d, r, k + 1);
                    r.left[k + 1] += d;
                    r.opposed[k + 1] += e;
                }
            }
        }
        runs.push(rows);
        totals.push(mesos.each_ref().map(|m| (m.log().exited, m.log().vehicle_seconds)));
    }
    let show = |c: &[Row; 2]| {
        for (k, kn) in KINDS.iter().enumerate() {
            let x = c[k];
            let per = |a: f64, b: f64| a / b.max(1e-9);
            println!("    {kn}:");
            for (t, tn) in TIERS.iter().enumerate() {
                println!(
                    "      {tn}: parts {:.1}, clears {:.1}; left sent {:.1}, {:.3} a part; opposed sent {:.1}",
                    x.parts[t],
                    x.clears[t],
                    x.left[t],
                    per(x.left[t], x.parts[t]),
                    x.opposed[t]
                );
            }
            for b in 0..PART_BINS {
                let label = if b + 1 < PART_BINS { format!("{}-{}", 3 * b, 3 * b + 3) } else { format!("{} or more", 3 * b) };
                let v = x.by_part[b];
                println!(
                    "      {label} s since the part began: left sent a part micro {:.3}, meso {:.3}, clearing first {:.3}",
                    per(v[0], x.parts[0]),
                    per(v[1], x.parts[1]),
                    per(v[2], x.parts[2])
                );
            }
            for b in 0..CLEAR_BINS {
                let label = if b + 1 < CLEAR_BINS { format!("{b}-{}", b + 1) } else { format!("{b} or more") };
                let v = x.by_clear[b];
                println!(
                    "      {label} s since a clear: left sent a clear micro {:.3}, meso {:.3}, clearing first {:.3}",
                    per(v[0], x.clears[0]),
                    per(v[1], x.clears[1]),
                    per(v[2], x.clears[2])
                );
            }
        }
    };
    println!("{minutes} min; each left turn's sends by tier, each a permissive part or a clear:");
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
    let [(e0, s0), (e1, s1)] = totals[0];
    println!("  meso network: exited {e0:.1}, clearing first {e1:.1}; vehicle-hours {:.1}, clearing first {:.1}", s0 / 3600.0, s1 / 3600.0);
    Ok(())
}
