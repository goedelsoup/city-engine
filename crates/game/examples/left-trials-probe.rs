//! How long micro's left-turners spend on the link to their left turn under each of micro's
//! left-turn trials, on a link from a gate to a signal or between signals, over route seeds, in
//! the starter city from empty at the busiest hour over `minutes` of game time (default 60): for
//! each of `seeds` lens route seeds from 1 (default 6), the lens with walkers, as the level has
//! it, with yield on amber (`Game::set_yield_on_amber`), with walker holds reckoned
//! (`Game::set_walker_holds_reckoned`), and with both. Left turns and left-turners are the
//! left-time probe's: micro's vehicles on the link bound for the link the left turn goes to,
//! standing below 0.1 m/s and moving otherwise, summed over each step times the step, and counted
//! sent as they cross on to that link; their vehicle-seconds over their sends is, by Little's law,
//! the mean time a left-turner spends on the link. Walkers do not see vehicles, so meso, handed
//! micro's crossings, is the same under every plan and is not run; the left-charge probe gives
//! its time counted in. For the lens as a whole it also counts the vehicle-seconds of every
//! vehicle on it, the vehicles that left it, its conflicts, arrivals at a conflict point by the
//! other stream, with a post-encroachment time under 1 s, and its drives over a half with
//! a walker on it. It prints, for each seed and on the mean over them, by plan, by the kind of
//! link, the left turns watched, the left sends and the seconds a send standing, moving and in
//! all, and the lens's vehicle-hours, vehicles out, conflicts under 1 s and drives over walkers.
//! A probe; output is evidence about the engine, never about cities.
//!
//!     cargo run --release -p game --example left-trials-probe -- [minutes] [seeds]

use std::collections::HashMap;

use game::{
    busiest_hour, meso_city, Game, MacroDefaults, MesoDefaults, MicroDefaults, PedestrianDefaults, StarterCity, LENS_MAX_SPEED, MICRO_STEP,
};
use sim_core::micro::{Route, Vehicle};
use sim_core::network::{LaneGraph, LinkId};

const KINDS: [&str; 2] = ["from a gate", "between signals"];
const PLANS: [&str; 4] = ["as the level has it", "yield on amber", "walker holds reckoned", "both"];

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

/// By kind of link: left turns watched, left sends, and vehicle-seconds of left-turners standing
/// and moving.
#[derive(Default, Clone, Copy)]
struct Row {
    lefts: f64,
    sent: f64,
    standing: f64,
    moving: f64,
}

/// One plan's run: its rows, and for the lens its vehicle-seconds, vehicles out, conflicts under
/// 1 s and drives over walkers.
#[derive(Default, Clone, Copy)]
struct Run {
    rows: [Row; 2],
    seconds: f64,
    out: f64,
    conflicts: f64,
    over_walkers: f64,
}

fn add(a: &mut Run, b: &Run, f: f64) {
    for k in 0..2 {
        a.rows[k].lefts += b.rows[k].lefts * f;
        a.rows[k].sent += b.rows[k].sent * f;
        a.rows[k].standing += b.rows[k].standing * f;
        a.rows[k].moving += b.rows[k].moving * f;
    }
    a.seconds += b.seconds * f;
    a.out += b.out * f;
    a.conflicts += b.conflicts * f;
    a.over_walkers += b.over_walkers * f;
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
    let meso = meso_city(&city, &meso_d, &macro_d, peak);
    let gr = meso.graph().clone();
    let n = gr.link_count();
    let edge = |j| {
        let q = gr.junction(j).position;
        q[0].min(q[1]) < city.grid.edge - 1e-6
            || q[0].max(q[1]) > city.grid.edge + (city.grid.columns.max(city.grid.rows) - 1) as f64 * city.grid.block + 1e-6
    };
    // Each left turn: its link and the link it goes to, by kind of link.
    let mut lefts = HashMap::new();
    for l in 0..n {
        let link = gr.link(LinkId(l));
        if edge(link.to) {
            continue;
        }
        for mv in meso.movements(LinkId(l)) {
            if mv.signal.is_some() && turn(&gr, LinkId(l), mv.to) == 0 {
                lefts.insert((l, mv.to.0), usize::from(!edge(link.from)));
            }
        }
    }
    let mut runs: Vec<[Run; 4]> = Vec::new();
    for seed in 1..=seeds {
        let mut by_plan = [Run::default(); 4];
        for (plan, run) in by_plan.iter_mut().enumerate() {
            let mut g = Game::with_seed(&city, micro_d.clone(), &meso_d, &macro_d, seed);
            g.set_walkers(&p)?;
            g.set_speed(LENS_MAX_SPEED);
            g.set_yield_on_amber(plan == 1 || plan == 3);
            g.set_walker_holds_reckoned(plan == 2 || plan == 3);
            for &k in lefts.values() {
                run.rows[k].lefts += 1.0;
            }
            let mut was: HashMap<u64, (LinkId, Option<LinkId>)> = HashMap::new();
            let end = minutes * 60.0 - 1e-9;
            while g.lens().time() < end {
                g.frame(MICRO_STEP / LENS_MAX_SPEED);
                let m = g.lens().micro();
                run.seconds += m.vehicles().len() as f64 * MICRO_STEP;
                let mut now_on = HashMap::new();
                for v in m.vehicles() {
                    let l = gr.lane(v.lane).link;
                    let next = next_link(&gr, v);
                    if let Some(&(from, Some(planned))) = was.get(&v.id) {
                        if from != l && planned == l {
                            if let Some(&k) = lefts.get(&(from.0, planned.0)) {
                                run.rows[k].sent += 1.0;
                            }
                        }
                    }
                    if let Some(&k) = next.and_then(|next| lefts.get(&(l.0, next.0))) {
                        if v.v < 0.1 {
                            run.rows[k].standing += MICRO_STEP;
                        } else {
                            run.rows[k].moving += MICRO_STEP;
                        }
                    }
                    now_on.insert(v.id, (l, next));
                }
                was = now_on;
            }
            let log = g.lens().micro().log();
            run.out = (log.exited + log.handed_off) as f64;
            run.conflicts = log.conflicts.iter().filter(|c| c.pet < 1.0).count() as f64;
            run.over_walkers = log.over_walkers as f64;
        }
        runs.push(by_plan);
    }
    let show = |c: &[Run; 4]| {
        for (plan, pn) in PLANS.iter().enumerate() {
            let x = &c[plan];
            println!(
                "    {pn}: lens vehicle-hours {:.1}, out {:.1}, conflicts under 1 s {:.1}, over walkers {:.1}",
                x.seconds / 3600.0,
                x.out,
                x.conflicts,
                x.over_walkers
            );
            for (k, kn) in KINDS.iter().enumerate() {
                let r = x.rows[k];
                let sent = r.sent.max(1e-9);
                println!(
                    "      {kn}, {:.0} left turns: sent {:.1}; seconds a send standing {:.2}, moving {:.2}, all {:.2}",
                    r.lefts,
                    r.sent,
                    r.standing / sent,
                    r.moving / sent,
                    (r.standing + r.moving) / sent
                );
            }
        }
    };
    println!("{minutes} min; micro's left-turners on the link to their left turn, by micro's left-turn trials:");
    let r = runs.len() as f64;
    let mut mean = [Run::default(); 4];
    for (i, run) in runs.iter().enumerate() {
        println!("  seed {}:", i + 1);
        show(run);
        for plan in 0..4 {
            add(&mut mean[plan], &run[plan], 1.0 / r);
        }
    }
    println!("  mean:");
    show(&mean);
    Ok(())
}
