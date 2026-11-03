//! What each tier's left turn and the movements it gives way to send on by the seconds since the
//! left turn's crossings last cleared in the permissive part of its green, on a link from a gate to
//! a signal or between signals, over route seeds, in the starter city from empty at the busiest
//! hour over `minutes` of game time (default 60): for each of `seeds` lens route seeds from 1
//! (default 6), the lens with walkers and meso alone held for the crossings it has in use, stepped
//! as the link probe steps them. A left turn is permissive while its own line and any line of the
//! movements it gives way to, by meso's, are green or amber, as the left-at-red probe has it; its
//! crossings are the one over its link's end and the one over the start of the link it goes to,
//! and they clear on the first step in the permissive part with both free after one with either in
//! use, each tier by its own state on its step, meso's handed from micro's before it steps. From a
//! clear to the next step with a crossing in use or out of the permissive part, each tier counts
//! by whole seconds since the clear, up to 12 and beyond: its seconds watched; the left turn's
//! sends; the sends of the movements it gives way to, by whether they go straight on or turn
//! right, micro's as they cross on to the link they go to and meso's from its log; micro its
//! seconds with a left-turner named by its log as waiting to give way; and meso the capacity its
//! gap acceptance gives step by step at the flow its log sent that step on those movements, times
//! the movement's lanes and the step, and its left movement's vehicles in its last cell. As each
//! clear begins micro counts whether a left-turner is named waiting to give way and meso its
//! vehicles in its last cell. It prints, for each seed and on the mean over them, by the kind of
//! link, each tier's clears, those figures as each began, and, by the seconds since, each a clear.
//! A probe; output is evidence about the engine, never about cities.
//!
//!     cargo run --release -p game --example since-clear-probe -- [minutes] [seeds]

use std::collections::HashMap;

use game::{
    busiest_hour, meso_city, Game, MacroDefaults, MesoDefaults, MicroDefaults, PedestrianDefaults, StarterCity, LENS_MAX_SPEED, MICRO_STEP,
};
use sim_core::micro::{Route, StopLine};
use sim_core::network::{LaneGraph, LinkId};
use sim_core::yielding::GapAcceptance;

const KINDS: [&str; 2] = ["from a gate", "between signals"];
const BINS: usize = 13;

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

/// The whole second since a clear that `x` falls in.
fn bin(x: f64) -> usize {
    (x.max(0.0).floor() as usize).min(BINS - 1)
}

/// A left turn watched: its link, index, the link it goes to, its line, kind of link, lanes, gap
/// acceptance, and the movements it gives way to as (link, index, line, straight on or right).
struct Left {
    link: usize,
    mi: usize,
    to: LinkId,
    line: StopLine,
    kind: usize,
    lanes: f64,
    gap: GapAcceptance,
    opposed: Vec<(usize, usize, StopLine, usize)>,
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

/// By tier: seconds watched, left sends, and the opposed movements' sends straight on and right.
#[derive(Default, Clone, Copy)]
struct Tier {
    seconds: f64,
    left: f64,
    opposed: [f64; 2],
}

/// By kind of link: each tier's clears and what each found as it began, and by the seconds since,
/// each tier's counts, micro's seconds with one giving way, and meso's capacity and last cell.
#[derive(Default, Clone, Copy)]
struct Row {
    clears: [f64; 2],
    giving_at: f64,
    last_at: f64,
    bins: [[Tier; 2]; BINS],
    giving_way: [f64; BINS],
    stepwise: [f64; BINS],
    last: [f64; BINS],
}

/// Adds `b`, scaled by `f`, to `a`.
fn add(a: &mut Row, b: &Row, f: f64) {
    for t in 0..2 {
        a.clears[t] += b.clears[t] * f;
    }
    a.giving_at += b.giving_at * f;
    a.last_at += b.last_at * f;
    for i in 0..BINS {
        for t in 0..2 {
            let (x, y) = (&mut a.bins[i][t], b.bins[i][t]);
            x.seconds += y.seconds * f;
            x.left += y.left * f;
            x.opposed[0] += y.opposed[0] * f;
            x.opposed[1] += y.opposed[1] * f;
        }
        a.giving_way[i] += b.giving_way[i] * f;
        a.stepwise[i] += b.stepwise[i] * f;
        a.last[i] += b.last[i] * f;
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
                let (Some(line), Some(y)) = (mv.signal, mv.yields.as_ref()) else { continue };
                if turn(&gr, LinkId(l), mv.to) != 0 {
                    continue;
                }
                let opposed =
                    y.to.iter()
                        .filter_map(|&(a, b)| {
                            let ms = meso.movements(a);
                            let oi = ms.iter().position(|o| o.to == b)?;
                            Some((a.0, oi, ms[oi].signal?, usize::from(turn(&gr, a, b) == 2)))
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
        let mut opposing: HashMap<(usize, usize), Vec<(usize, usize)>> = HashMap::new();
        for (w, x) in lefts.iter().enumerate() {
            for &(a, oi, _, r) in &x.opposed {
                opposing.entry((a, meso.movements(LinkId(a))[oi].to.0)).or_default().push((w, r));
            }
        }
        let mut rows = [Row::default(); 2];
        // Each tier's time of the clear each left turn is in, and whether it was held last step.
        let mut since = [vec![None::<f64>; lefts.len()], vec![None; lefts.len()]];
        let mut was_held = [vec![false; lefts.len()], vec![false; lefts.len()]];
        let mut was: HashMap<u64, (LinkId, Option<LinkId>)> = HashMap::new();
        let mut meso_was: Vec<(f64, Vec<f64>)> = lefts.iter().map(|x| (0.0, vec![0.0; x.opposed.len()])).collect();
        let end = minutes * 60.0 - 1e-9;
        while g.lens().time() < end || meso.time() < end {
            if g.lens().time() <= meso.time() + 1e-9 && g.lens().time() < end {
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
                let mut waiting = vec![false; lefts.len()];
                for &(id, _) in m.giving_way() {
                    if let Some(&w) = now_on.get(&id).and_then(|&(l, next)| by_pair.get(&(l.0, next?.0))) {
                        waiting[w] = true;
                    }
                }
                for (w, x) in lefts.iter().enumerate() {
                    let held = x.held(|l, e| m.crossing_walked(l, e));
                    if !x.permissive(now) || held {
                        since[0][w] = None;
                    } else if was_held[0][w] {
                        since[0][w] = Some(now);
                        rows[x.kind].clears[0] += 1.0;
                        rows[x.kind].giving_at += f64::from(u8::from(waiting[w]));
                    }
                    was_held[0][w] = held && x.permissive(now);
                    if let Some(at) = since[0][w] {
                        let b = bin(now - at);
                        rows[x.kind].bins[b][0].seconds += MICRO_STEP;
                        if waiting[w] {
                            rows[x.kind].giving_way[b] += MICRO_STEP;
                        }
                    }
                }
                for pair in sent {
                    if let Some(&w) = by_pair.get(&pair) {
                        if let Some(at) = since[0][w] {
                            rows[lefts[w].kind].bins[bin(now - at)][0].left += 1.0;
                        }
                    }
                    for &(w, r) in opposing.get(&pair).map_or(&[][..], |v| v.as_slice()) {
                        if let Some(at) = since[0][w] {
                            rows[lefts[w].kind].bins[bin(now - at)][0].opposed[r] += 1.0;
                        }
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
            let start = meso.time();
            for (w, x) in lefts.iter().enumerate() {
                let held = x.held(|l, e| meso.crossing_walked(l, e));
                if !x.permissive(start) || held {
                    since[1][w] = None;
                } else if was_held[1][w] {
                    since[1][w] = Some(start);
                    rows[x.kind].clears[1] += 1.0;
                    let cells = meso.densities(LinkId(x.link)).len();
                    rows[x.kind].last_at += meso.cell_vehicles(LinkId(x.link), cells - 1)[x.mi];
                }
                was_held[1][w] = held && x.permissive(start);
            }
            meso.step();
            let dt = meso.dt();
            for (w, x) in lefts.iter().enumerate() {
                let log = &meso.log().movement_sent;
                let own = log[x.link][x.mi] - meso_was[w].0;
                meso_was[w].0 = log[x.link][x.mi];
                let mut q = 0.0;
                let mut by = [0.0; 2];
                for (i, &(a, oi, _, r)) in x.opposed.iter().enumerate() {
                    let d = log[a][oi] - meso_was[w].1[i];
                    q += d;
                    by[r] += d;
                    meso_was[w].1[i] = log[a][oi];
                }
                if let Some(at) = since[1][w] {
                    let b = bin(start - at);
                    let r = &mut rows[x.kind];
                    let t = &mut r.bins[b][1];
                    t.seconds += dt;
                    t.left += own;
                    t.opposed[0] += by[0];
                    t.opposed[1] += by[1];
                    r.stepwise[b] += x.lanes * x.gap.capacity(q / dt) * dt;
                    let cells = meso.densities(LinkId(x.link)).len();
                    r.last[b] += meso.cell_vehicles(LinkId(x.link), cells - 1)[x.mi] * dt;
                }
            }
        }
        runs.push(rows);
    }
    let show = |c: &[Row; 2]| {
        for (k, kn) in KINDS.iter().enumerate() {
            let x = c[k];
            let (cm, ce) = (x.clears[0].max(1e-9), x.clears[1].max(1e-9));
            println!(
                "    {kn}: clears micro {:.1}, meso {:.1}; as one began, micro's share with a left-turner giving way {:.3}, meso's in its last cell {:.3}",
                x.clears[0],
                x.clears[1],
                x.giving_at / cm,
                x.last_at / ce
            );
            for b in 0..BINS {
                let (mi, me) = (x.bins[b][0], x.bins[b][1]);
                let label = if b + 1 < BINS { format!("{b}-{}", b + 1) } else { format!("{b} or more") };
                println!(
                    "      {label} s: seconds micro {:.3}, meso {:.3}; left sent micro {:.3}, meso {:.3}; opposed straight micro {:.3}, meso {:.3}; opposed right micro {:.3}, meso {:.3}; micro giving way {:.3} s; meso capacity {:.3}, in its last cell {:.3}",
                    mi.seconds / cm,
                    me.seconds / ce,
                    mi.left / cm,
                    me.left / ce,
                    mi.opposed[0] / cm,
                    me.opposed[0] / ce,
                    mi.opposed[1] / cm,
                    me.opposed[1] / ce,
                    x.giving_way[b] / cm,
                    x.stepwise[b] / ce,
                    x.last[b] / me.seconds.max(1e-9)
                );
            }
        }
    };
    println!("{minutes} min; by whole seconds since a left turn's crossings cleared in its permissive part, each a clear:");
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
