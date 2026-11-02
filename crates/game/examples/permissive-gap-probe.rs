//! What oncoming stream each tier's left-turners face in the permissive part of their green, on a
//! link from a gate to a signal or between signals, and what gaps micro's leaves them, over route
//! seeds, in the starter city from empty at the busiest hour over `minutes` of game time (default
//! 60): for each of `seeds` lens route seeds from 1 (default 6), the lens with walkers and meso
//! alone held for the crossings it has in use, stepped as the link probe steps them. A left turn is
//! permissive while its own line and any line of the movements it gives way to, by meso's, are
//! green or amber, as the left-at-red probe has it. Over that time each tier counts the vehicles of
//! the movements it gives way to sent on, micro's as they cross on to the link they go to and
//! meso's from its log, and its own left-turners sent on. Micro's gaps are the times between
//! successive such vehicles within one permissive spell, its start and end bounding the first and
//! last; each gap at or above the critical gap of meso's gap acceptance for the movement could pass
//! one left-turner and one more for every turn headway beyond it. The capacity meso's gap
//! acceptance gives a stream is taken at each tier's mean oncoming flow over the permissive time,
//! times the movement's lanes and that time, and for meso also step by step at the flow its log
//! sent that step, which stands in for the flow offered that meso's intake reads. Micro's seconds
//! with a left-turner named by its log as waiting to give way are counted too. It prints, for each
//! seed and on the mean over them, by the kind of link, each green's permissive seconds and, for
//! each tier, oncoming vehicles, their mean flow, the capacity at it, left-turners sent on, and for
//! micro its gaps, those at or above the critical gap, the left-turners they could pass and its
//! seconds with one giving way, and for meso the capacity step by step. A probe; output is evidence
//! about the engine, never about cities.
//!
//!     cargo run --release -p game --example permissive-gap-probe -- [minutes] [seeds]

use std::collections::HashMap;

use game::{
    busiest_hour, meso_city, Game, MacroDefaults, MesoDefaults, MicroDefaults, PedestrianDefaults, StarterCity, LENS_MAX_SPEED, MICRO_STEP,
};
use sim_core::micro::{Route, StopLine};
use sim_core::network::{LaneGraph, LinkId};
use sim_core::yielding::GapAcceptance;

const KINDS: [&str; 2] = ["from a gate", "between signals"];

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
}

/// One tier's sums over a kind of link's permissive time.
#[derive(Default, Clone, Copy)]
struct Tier {
    seconds: f64,
    oncoming: f64,
    capacity: f64,
    sent: f64,
    gaps: f64,
    taken_gaps: f64,
    could_pass: f64,
    giving_way: f64,
    stepwise: f64,
}

#[derive(Default, Clone, Copy)]
struct Row {
    greens: f64,
    micro: Tier,
    meso: Tier,
}

/// Left-turners a gap of `g` seconds could pass, one at the critical gap and one more each turn
/// headway beyond.
fn could_pass(gap: &GapAcceptance, g: f64) -> f64 {
    if g < gap.critical_gap {
        0.0
    } else {
        1.0 + ((g - gap.critical_gap) / gap.turn_headway).floor()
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
        // Which watched left turns each movement, as (link, link it goes to), is oncoming for.
        let mut oncoming_for: HashMap<(usize, usize), Vec<usize>> = HashMap::new();
        for (w, x) in lefts.iter().enumerate() {
            for &(a, oi, _) in &x.opposed {
                oncoming_for.entry((a, meso.movements(LinkId(a))[oi].to.0)).or_default().push(w);
            }
        }
        let by_pair: HashMap<(usize, usize), usize> = lefts.iter().enumerate().map(|(w, x)| ((x.link, x.to.0), w)).collect();
        let mut rows = [Row::default(); 2];
        let mut was_open = vec![false; lefts.len()];
        let mut was_perm = vec![false; lefts.len()];
        // When each left turn's permissive spell began or its last oncoming vehicle passed.
        let mut last = vec![0.0; lefts.len()];
        let mut was: HashMap<u64, (LinkId, Option<LinkId>)> = HashMap::new();
        let mut meso_was: Vec<(f64, Vec<f64>)> = lefts.iter().map(|x| (0.0, vec![0.0; x.opposed.len()])).collect();
        let end = minutes * 60.0 - 1e-9;
        while g.lens().time() < end || meso.time() < end {
            if g.lens().time() <= meso.time() + 1e-9 && g.lens().time() < end {
                g.frame(MICRO_STEP / LENS_MAX_SPEED);
                let m = g.lens().micro();
                let now = m.time();
                let mut perm = vec![false; lefts.len()];
                for (w, x) in lefts.iter().enumerate() {
                    let o = open(&x.line, now);
                    if o && !was_open[w] {
                        rows[x.kind].greens += 1.0;
                    }
                    was_open[w] = o;
                    perm[w] = x.permissive(now);
                    let t = &mut rows[x.kind].micro;
                    if perm[w] {
                        t.seconds += MICRO_STEP;
                        if !was_perm[w] {
                            last[w] = now;
                        }
                    } else if was_perm[w] {
                        let gap = now - last[w];
                        t.gaps += 1.0;
                        t.taken_gaps += f64::from(u8::from(gap >= x.gap.critical_gap));
                        t.could_pass += could_pass(&x.gap, gap);
                    }
                }
                let mut now_on = HashMap::new();
                for v in m.vehicles() {
                    let l = gr.lane(v.lane).link;
                    if let Some(&(from, Some(planned))) = was.get(&v.id) {
                        if from != l && planned == l {
                            if let Some(&w) = by_pair.get(&(from.0, planned.0)).filter(|&&w| perm[w]) {
                                rows[lefts[w].kind].micro.sent += 1.0;
                            }
                            for &w in oncoming_for.get(&(from.0, planned.0)).into_iter().flatten() {
                                if perm[w] {
                                    let x = &lefts[w];
                                    let t = &mut rows[x.kind].micro;
                                    let gap = now - last[w];
                                    t.oncoming += 1.0;
                                    t.gaps += 1.0;
                                    t.taken_gaps += f64::from(u8::from(gap >= x.gap.critical_gap));
                                    t.could_pass += could_pass(&x.gap, gap);
                                    last[w] = now;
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
                        waiting[w] = perm[w];
                    }
                }
                for (w, x) in lefts.iter().enumerate() {
                    if waiting[w] {
                        rows[x.kind].micro.giving_way += MICRO_STEP;
                    }
                }
                was_perm = perm;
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
                    let t = &mut rows[x.kind].meso;
                    t.seconds += dt;
                    t.oncoming += q;
                    t.sent += own;
                    t.stepwise += x.lanes * x.gap.capacity(q / dt) * dt;
                }
            }
        }
        // The capacity at each tier's mean oncoming flow, with every left turn's gap acceptance and
        // lanes as the first's: the starter city gives them all the same.
        let (gap, lanes) = (lefts[0].gap, lefts[0].lanes);
        for r in &mut rows {
            for t in [&mut r.micro, &mut r.meso] {
                t.capacity = lanes * gap.capacity(t.oncoming / t.seconds.max(1e-9)) * t.seconds;
            }
        }
        runs.push(rows);
    }
    let show = |c: &[Row; 2]| {
        for (k, kn) in KINDS.iter().enumerate() {
            let x = c[k];
            let gs = x.greens.max(1.0);
            let (mi, me) = (x.micro, x.meso);
            println!(
                "    {kn}: {:.0} greens, each permissive {:.2} s in micro and {:.2} in meso",
                x.greens,
                mi.seconds / gs,
                me.seconds / gs
            );
            println!(
                "      micro: oncoming {:.3} ({:.4} veh/s), capacity at that {:.3}, sent on {:.3}; gaps {:.3}, at or above the critical gap {:.3}, could pass {:.3}; {:.2} s with one giving way",
                mi.oncoming / gs,
                mi.oncoming / mi.seconds.max(1e-9),
                mi.capacity / gs,
                mi.sent / gs,
                mi.gaps / gs,
                mi.taken_gaps / gs,
                mi.could_pass / gs,
                mi.giving_way / gs
            );
            println!(
                "      meso:  oncoming {:.3} ({:.4} veh/s), capacity at that {:.3}, sent on {:.3}; capacity step by step {:.3}",
                me.oncoming / gs,
                me.oncoming / me.seconds.max(1e-9),
                me.capacity / gs,
                me.sent / gs,
                me.stepwise / gs
            );
        }
    };
    println!("{minutes} min; in each green's permissive part of a left turn, the oncoming stream, the capacity gap acceptance gives it, left-turners sent on and micro's gaps:");
    let r = runs.len() as f64;
    let mut mean = [Row::default(); 2];
    for (i, run) in runs.iter().enumerate() {
        println!("  seed {}:", i + 1);
        show(run);
        for k in 0..2 {
            let (a, b) = (&mut mean[k], run[k]);
            a.greens += b.greens / r;
            for (s, t) in [(&mut a.micro, b.micro), (&mut a.meso, b.meso)] {
                s.seconds += t.seconds / r;
                s.oncoming += t.oncoming / r;
                s.capacity += t.capacity / r;
                s.sent += t.sent / r;
                s.gaps += t.gaps / r;
                s.taken_gaps += t.taken_gaps / r;
                s.could_pass += t.could_pass / r;
                s.giving_way += t.giving_way / r;
                s.stepwise += t.stepwise / r;
            }
        }
    }
    println!("  mean:");
    show(&mean);
    Ok(())
}
