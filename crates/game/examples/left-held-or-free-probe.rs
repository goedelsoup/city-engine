//! What each tier's left-turners do in the permissive part of their green while their own crossings
//! are in use and while they are free, on a link from a gate to a signal or between signals, over
//! route seeds, in the starter city from empty at the busiest hour over `minutes` of game time
//! (default 60): for each of `seeds` lens route seeds from 1 (default 6), the lens with walkers and
//! meso alone held for the crossings it has in use, stepped as the link probe steps them. A left
//! turn is permissive while its own line and any line of the movements it gives way to, by meso's,
//! are green or amber, as the left-at-red probe has it; its crossings are the one over its link's
//! end and the one over the start of the link it goes to, either of which, in use, holds it in both
//! tiers, micro's as the lens has them each step and meso's as handed to it before its step. Over
//! each part each tier counts its left-turners sent on, micro's as they cross on to the link they
//! go to and meso's from its log; micro its seconds with a left-turner named by its log as waiting
//! to give way; and meso the capacity its gap acceptance gives step by step at the flow its log
//! sent that step on the movements it gives way to, times the movement's lanes and the step, as the
//! permissive-gap probe takes it. It prints, for each seed and on the mean over them, by the kind
//! of link and the part, each green's seconds in that part, micro's and meso's left-turners sent
//! on, micro's seconds with one giving way, and meso's capacity step by step. A probe; output is
//! evidence about the engine, never about cities.
//!
//!     cargo run --release -p game --example left-held-or-free-probe -- [minutes] [seeds]

use std::collections::HashMap;

use game::{
    busiest_hour, meso_city, Game, MacroDefaults, MesoDefaults, MicroDefaults, PedestrianDefaults, StarterCity, LENS_MAX_SPEED, MICRO_STEP,
};
use sim_core::micro::{Route, StopLine};
use sim_core::network::{LaneGraph, LinkId};
use sim_core::yielding::GapAcceptance;

const KINDS: [&str; 2] = ["from a gate", "between signals"];
const PARTS: [&str; 2] = ["crossings free", "a crossing in use"];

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

/// A left turn watched: its link, index, the link it goes to, its line, kind of link, lanes, gap
/// acceptance, and the movements it gives way to as (link, index, line).
struct Left {
    link: usize,
    mi: usize,
    to: LinkId,
    line: StopLine,
    kind: usize,
    lanes: f64,
    gap: GapAcceptance,
    opposed: Vec<(usize, usize, StopLine)>,
}

impl Left {
    fn permissive(&self, t: f64) -> bool {
        open(&self.line, t) && self.opposed.iter().any(|o| open(&o.2, t))
    }

    /// Whether either of its crossings is in use, by `walked(link, at_end)`.
    fn held(&self, walked: impl Fn(LinkId, bool) -> bool) -> bool {
        walked(LinkId(self.link), true) || walked(self.to, false)
    }
}

/// One part's sums over a kind of link's permissive time.
#[derive(Default, Clone, Copy)]
struct Part {
    micro_seconds: f64,
    meso_seconds: f64,
    micro_sent: f64,
    meso_sent: f64,
    giving_way: f64,
    stepwise: f64,
}

#[derive(Default, Clone, Copy)]
struct Row {
    greens: f64,
    parts: [Part; 2],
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
                lefts.push(Left {
                    link: l,
                    mi,
                    to: mv.to,
                    line,
                    kind: usize::from(!edge(link.from)),
                    lanes: mv.lanes as f64,
                    gap: y.gap,
                    opposed,
                });
            }
        }
        let by_pair: HashMap<(usize, usize), usize> = lefts.iter().enumerate().map(|(w, x)| ((x.link, x.to.0), w)).collect();
        let mut rows = [Row::default(); 2];
        let mut was_open = vec![false; lefts.len()];
        let mut was: HashMap<u64, (LinkId, Option<LinkId>)> = HashMap::new();
        let mut meso_was: Vec<(f64, Vec<f64>)> = lefts.iter().map(|x| (0.0, vec![0.0; x.opposed.len()])).collect();
        let end = minutes * 60.0 - 1e-9;
        while g.lens().time() < end || meso.time() < end {
            if g.lens().time() <= meso.time() + 1e-9 && g.lens().time() < end {
                g.frame(MICRO_STEP / LENS_MAX_SPEED);
                let m = g.lens().micro();
                let now = m.time();
                // Each left turn's part this step, if permissive.
                let mut part = vec![None; lefts.len()];
                for (w, x) in lefts.iter().enumerate() {
                    let o = open(&x.line, now);
                    if o && !was_open[w] {
                        rows[x.kind].greens += 1.0;
                    }
                    was_open[w] = o;
                    if x.permissive(now) {
                        let k = usize::from(x.held(|l, e| m.crossing_walked(l, e)));
                        part[w] = Some(k);
                        rows[x.kind].parts[k].micro_seconds += MICRO_STEP;
                    }
                }
                let mut now_on = HashMap::new();
                for v in m.vehicles() {
                    let l = gr.lane(v.lane).link;
                    if let Some(&(from, Some(planned))) = was.get(&v.id) {
                        if from != l && planned == l {
                            if let Some(&w) = by_pair.get(&(from.0, planned.0)) {
                                if let Some(k) = part[w] {
                                    rows[lefts[w].kind].parts[k].micro_sent += 1.0;
                                }
                            }
                        }
                    }
                    let next = match v.route() {
                        Route::Path(path) => path.get(v.leg() + 1).map(|&x| gr.lane(x).link),
                        Route::Follow => None,
                    };
                    now_on.insert(v.id, (l, next));
                }
                let mut waiting = vec![false; lefts.len()];
                for &(id, _) in m.giving_way() {
                    if let Some(&w) = now_on.get(&id).and_then(|&(l, next)| by_pair.get(&(l.0, next?.0))) {
                        waiting[w] = true;
                    }
                }
                for (w, x) in lefts.iter().enumerate() {
                    if let (true, Some(k)) = (waiting[w], part[w]) {
                        rows[x.kind].parts[k].giving_way += MICRO_STEP;
                    }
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
            // The part each left turn is in as meso steps, by the crossings just handed to it.
            let held: Vec<bool> = lefts.iter().map(|x| x.held(|l, e| meso.crossing_walked(l, e))).collect();
            meso.step();
            let (now, dt) = (meso.time(), meso.dt());
            for (w, x) in lefts.iter().enumerate() {
                let log = &meso.log().movement_sent;
                let own = log[x.link][x.mi] - meso_was[w].0;
                meso_was[w].0 = log[x.link][x.mi];
                let mut q = 0.0;
                for (i, &(a, oi, _)) in x.opposed.iter().enumerate() {
                    q += log[a][oi] - meso_was[w].1[i];
                    meso_was[w].1[i] = log[a][oi];
                }
                if x.permissive(now) {
                    let t = &mut rows[x.kind].parts[usize::from(held[w])];
                    t.meso_seconds += dt;
                    t.meso_sent += own;
                    t.stepwise += x.lanes * x.gap.capacity(q / dt) * dt;
                }
            }
        }
        runs.push(rows);
    }
    let show = |c: &[Row; 2]| {
        for (k, kn) in KINDS.iter().enumerate() {
            let x = c[k];
            let gs = x.greens.max(1.0);
            println!("    {kn}: {:.0} greens", x.greens);
            for (pn, t) in PARTS.iter().zip(x.parts) {
                println!(
                    "      {pn}: {:.2} s in micro and {:.2} in meso; left-turners sent on micro {:.3}, meso {:.3}; micro's seconds with one giving way {:.2}; meso's capacity step by step {:.3}",
                    t.micro_seconds / gs,
                    t.meso_seconds / gs,
                    t.micro_sent / gs,
                    t.meso_sent / gs,
                    t.giving_way / gs,
                    t.stepwise / gs
                );
            }
        }
    };
    println!("{minutes} min; in each green's permissive part of a left turn, with its crossings free and with one in use, the left-turners each tier sends on:");
    let r = runs.len() as f64;
    let mut mean = [Row::default(); 2];
    for (i, run) in runs.iter().enumerate() {
        println!("  seed {}:", i + 1);
        show(run);
        for k in 0..2 {
            let (a, b) = (&mut mean[k], run[k]);
            a.greens += b.greens / r;
            for (s, t) in a.parts.iter_mut().zip(b.parts) {
                s.micro_seconds += t.micro_seconds / r;
                s.meso_seconds += t.meso_seconds / r;
                s.micro_sent += t.micro_sent / r;
                s.meso_sent += t.meso_sent / r;
                s.giving_way += t.giving_way / r;
                s.stepwise += t.stepwise / r;
            }
        }
    }
    println!("  mean:");
    show(&mean);
    Ok(())
}
