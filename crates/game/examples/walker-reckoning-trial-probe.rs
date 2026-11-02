//! What reckoning walker holds does to micro's left-turners in the permissive part of their green,
//! on a link from a gate to a signal or between signals, over route seeds, in the starter city from
//! empty at the busiest hour over `minutes` of game time (default 60): for each of `seeds` lens
//! route seeds from 1 (default 6), two lenses with walkers, one with the trial of walker holds
//! reckoned off and one with it on, and meso alone held for the crossings the first has in use,
//! stepped together as the link probe steps them; the walkers see no vehicle, so the crossings in
//! use are the same in both lenses. A left turn is permissive while its own line and any line of
//! the movements it gives way to, by meso's, are green or amber, as the left-at-red probe has it.
//! Over that time each counts its left-turners sent on, micro's as they cross on to the link they
//! go to and meso's from its log, and micro's seconds with a left-turner named by its log as
//! waiting to give way, those of them in which it names walkers as holding it there too, and those
//! with one it names as held for walkers. Over the whole run each lens counts, among the conflicts
//! its log records on the watched left turns, those where a left-turner went first and a vehicle of
//! a lane it gives way to came second, those of them with a post-encroachment time under 1 s and
//! under 2 s, and the least; and the vehicles that left the city. It prints, for each seed and on
//! the mean over them, by the kind of link, each green's permissive seconds and, off, on and for
//! meso, left-turners sent on, and for micro its seconds with one giving way, with walkers holding
//! it too, and held for walkers, and then each lens's conflicts and vehicles out. A probe; output
//! is evidence about the engine, never about cities.
//!
//!     cargo run --release -p game --example walker-reckoning-trial-probe -- [minutes] [seeds]

use std::collections::HashMap;

use game::{
    busiest_hour, meso_city, Game, MacroDefaults, MesoDefaults, MicroDefaults, PedestrianDefaults, StarterCity, LENS_MAX_SPEED, MICRO_STEP,
};
use sim_core::micro::{MicroSim, Route, StopLine};
use sim_core::network::{LaneGraph, LaneId, LinkId};

const KINDS: [&str; 2] = ["from a gate", "between signals"];
const TRIAL: [&str; 2] = ["off", "on"];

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
    fn permissive(&self, t: f64) -> bool {
        open(&self.line, t) && self.opposed.iter().any(|o| open(o, t))
    }
}

/// One tier's sums over a kind of link's permissive time.
#[derive(Default, Clone, Copy)]
struct Tier {
    seconds: f64,
    sent: f64,
    giving_way: f64,
    walkers_too: f64,
    held: f64,
}

#[derive(Default, Clone, Copy)]
struct Row {
    greens: f64,
    micro: [Tier; 2],
    meso: Tier,
}

/// One lens's conflicts with a left-turner first and a vehicle it gives way to second: their
/// count, those under 1 s and 2 s, the least post-encroachment time; and the vehicles out.
#[derive(Default, Clone, Copy)]
struct Close {
    conflicts: f64,
    under_1: f64,
    under_2: f64,
    least: f64,
    out: f64,
}

/// What one lens's step sees of the watched left turns: per vehicle, its link and the one it
/// goes to next.
type Seen = HashMap<u64, (LinkId, Option<LinkId>)>;

/// Counts one lens's step into `rows` at the trial `on`, for the permissive left turns `perm`.
fn count(
    m: &MicroSim,
    lefts: &[Left],
    by_pair: &HashMap<(usize, usize), usize>,
    perm: &[bool],
    was: &mut Seen,
    rows: &mut [Row; 2],
    on: usize,
) {
    let gr = m.graph();
    let mut now_on = HashMap::new();
    for v in m.vehicles() {
        let l = gr.lane(v.lane).link;
        if let Some(&(from, Some(planned))) = was.get(&v.id) {
            if from != l && planned == l {
                if let Some(&w) = by_pair.get(&(from.0, planned.0)).filter(|&&w| perm[w]) {
                    rows[lefts[w].kind].micro[on].sent += 1.0;
                }
            }
        }
        let next = match v.route() {
            Route::Path(path) => path.get(v.leg() + 1).map(|&x| gr.lane(x).link),
            Route::Follow => None,
        };
        now_on.insert(v.id, (l, next));
    }
    let watched = |id: &u64| now_on.get(id).and_then(|&(l, next)| by_pair.get(&(l.0, next?.0))).copied().filter(|&w| perm[w]);
    // Whether a left-turner is waiting to give way, and walkers would hold it too, or is held for
    // walkers.
    let mut waiting = vec![(false, false, false); lefts.len()];
    for (id, walked) in m.giving_way() {
        if let Some(w) = watched(id) {
            waiting[w].0 = true;
            waiting[w].1 |= *walked;
        }
    }
    for id in m.held_for_walkers() {
        if let Some(w) = watched(id) {
            waiting[w].2 = true;
        }
    }
    for (w, x) in lefts.iter().enumerate() {
        let t = &mut rows[x.kind].micro[on];
        if perm[w] {
            t.seconds += MICRO_STEP;
        }
        let (giving, too, held) = waiting[w];
        t.giving_way += f64::from(u8::from(giving)) * MICRO_STEP;
        t.walkers_too += f64::from(u8::from(too)) * MICRO_STEP;
        t.held += f64::from(u8::from(held)) * MICRO_STEP;
    }
    *was = now_on;
}

/// One lens's conflicts with a left-turner of a watched link first, from its log.
fn close(m: &MicroSim, watched: &[bool], out: f64) -> Close {
    let mut c = Close { least: f64::INFINITY, out, ..Close::default() };
    let gives_way = |a: LaneId, b: LaneId| m.yields_to(a).is_some_and(|(to, _)| to.contains(&b));
    for x in m.log().conflicts.iter().filter(|x| watched[m.graph().lane(x.lanes.0).link.0] && gives_way(x.lanes.0, x.lanes.1)) {
        c.conflicts += 1.0;
        c.under_1 += f64::from(u8::from(x.pet < 1.0));
        c.under_2 += f64::from(u8::from(x.pet < 2.0));
        c.least = c.least.min(x.pet);
    }
    c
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
        let mut games = Vec::new();
        for on in [false, true] {
            let mut g = Game::with_seed(&city, micro_d.clone(), &meso_d, &macro_d, seed);
            g.set_walkers(&p)?;
            g.set_speed(LENS_MAX_SPEED);
            g.set_walker_holds_reckoned(on);
            games.push(g);
        }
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
                    y.to.iter().filter_map(|&(a, b)| meso.movements(a).iter().find(|o| o.to == b).and_then(|o| o.signal)).collect();
                lefts.push(Left { link: l, mi, to: mv.to, line, kind: usize::from(!edge(link.from)), opposed });
            }
        }
        let mut watched = vec![false; n];
        for x in &lefts {
            watched[x.link] = true;
        }
        let by_pair: HashMap<(usize, usize), usize> = lefts.iter().enumerate().map(|(w, x)| ((x.link, x.to.0), w)).collect();
        let mut rows = [Row::default(); 2];
        let mut was_open = vec![false; lefts.len()];
        let mut was = [Seen::new(), Seen::new()];
        let mut meso_was = vec![0.0; lefts.len()];
        let end = minutes * 60.0 - 1e-9;
        let lens_time = |games: &[Game]| games[0].lens().time();
        while lens_time(&games) < end || meso.time() < end {
            if lens_time(&games) <= meso.time() + 1e-9 && lens_time(&games) < end {
                for g in &mut games {
                    g.frame(MICRO_STEP / LENS_MAX_SPEED);
                }
                let now = games[0].lens().micro().time();
                let mut perm = vec![false; lefts.len()];
                for (w, x) in lefts.iter().enumerate() {
                    let o = open(&x.line, now);
                    if o && !was_open[w] {
                        rows[x.kind].greens += 1.0;
                    }
                    was_open[w] = o;
                    perm[w] = x.permissive(now);
                }
                for (on, g) in games.iter().enumerate() {
                    count(g.lens().micro(), &lefts, &by_pair, &perm, &mut was[on], &mut rows, on);
                }
                continue;
            }
            let m = games[0].lens().micro();
            for l in 0..n {
                for at_end in [false, true] {
                    meso.set_crossing_in_use(LinkId(l), at_end, m.crossing_walked(LinkId(l), at_end));
                }
            }
            meso.step();
            let (now, dt) = (meso.time(), meso.dt());
            for (w, x) in lefts.iter().enumerate() {
                let sent = meso.log().movement_sent[x.link][x.mi];
                let own = sent - meso_was[w];
                meso_was[w] = sent;
                if x.permissive(now) {
                    let t = &mut rows[x.kind].meso;
                    t.seconds += dt;
                    t.sent += own;
                }
            }
        }
        let closes: Vec<Close> = games.iter().map(|g| close(g.lens().micro(), &watched, g.lens().exited())).collect();
        runs.push((rows, [closes[0], closes[1]]));
    }
    let show = |c: &[Row; 2], k: &[Close; 2]| {
        for (i, kn) in KINDS.iter().enumerate() {
            let x = c[i];
            let gs = x.greens.max(1.0);
            let (off, on, me) = (x.micro[0], x.micro[1], x.meso);
            println!(
                "    {kn}: {:.0} greens, each permissive {:.2} s in micro and {:.2} in meso; left-turners sent on off {:.3}, on {:.3}, meso {:.3}; seconds with one giving way off {:.2}, on {:.2}, walkers holding it too off {:.2}, on {:.2}; held for walkers off {:.2}, on {:.2}",
                x.greens,
                off.seconds / gs,
                me.seconds / gs,
                off.sent / gs,
                on.sent / gs,
                me.sent / gs,
                off.giving_way / gs,
                on.giving_way / gs,
                off.walkers_too / gs,
                on.walkers_too / gs,
                off.held / gs,
                on.held / gs
            );
        }
        for (t, k) in TRIAL.iter().zip(k) {
            println!(
                "    {t}: {:.1} conflicts with a left-turner first and one it gives way to second, {:.1} under 1 s, {:.1} under 2 s, least {:.2} s; {:.1} vehicles out",
                k.conflicts, k.under_1, k.under_2, k.least, k.out
            );
        }
    };
    println!("{minutes} min; in each green's permissive part of a left turn, left-turners sent on and micro's seconds with one giving way, with walker holds reckoned off and on, and each lens's close conflicts on the left turns:");
    let r = runs.len() as f64;
    let mut mean = ([Row::default(); 2], [Close { least: f64::INFINITY, ..Close::default() }; 2]);
    for (i, (run, closes)) in runs.iter().enumerate() {
        println!("  seed {}:", i + 1);
        show(run, closes);
        for k in 0..2 {
            let (a, b) = (&mut mean.0[k], run[k]);
            a.greens += b.greens / r;
            let [off, on] = &mut a.micro;
            for (s, t) in [(off, b.micro[0]), (on, b.micro[1]), (&mut a.meso, b.meso)] {
                s.seconds += t.seconds / r;
                s.sent += t.sent / r;
                s.giving_way += t.giving_way / r;
                s.walkers_too += t.walkers_too / r;
                s.held += t.held / r;
            }
            let (a, b) = (&mut mean.1[k], closes[k]);
            a.conflicts += b.conflicts / r;
            a.under_1 += b.under_1 / r;
            a.under_2 += b.under_2 / r;
            a.least = a.least.min(b.least);
            a.out += b.out / r;
        }
    }
    println!("  mean (the least over all seeds):");
    show(&mean.0, &mean.1);
    Ok(())
}
