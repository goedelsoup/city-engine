//! What letting micro's vehicles in, as they change toward their route, does to each tier's
//! sends over the hour by turn, on a link from a gate to a signal or between signals, over route seeds,
//! in the starter city from empty at the busiest hour over `minutes` of game time (default 60):
//! for each of `seeds` lens route seeds from 1 (default 6) and each plan, the lens with walkers
//! and meso alone held for the crossings it has in use, stepped as the link probe steps them. The
//! plans are the trials off; letting in, an off-by-default trial in which the nearest vehicle
//! wholly behind one refused a lane nearer its course holds back from its rear while it
//! comfortably can; waiting for course, an off-by-default trial in which a vehicle off course
//! stops at its lane's end, if it can, until it can change toward its route; and both. Each
//! signalled movement is a left turn, straight on or a right turn as the link probe numbers them.
//! Micro sends on a movement when a vehicle goes from its link on to the link it goes to; meso's
//! sends are its movement's log. Micro's log gives its missed turns, its vehicles gone out of the
//! city, its conflicts under 1 s of post-encroachment time and its crossings of a line on red. It
//! prints, for each seed and on the mean over them, by plan, those counts and, by the kind of link
//! and turn, the movements watched and each tier's sends a movement over the run.
//! A probe; output is evidence about the engine, never about cities.
//!
//!     cargo run --release -p game --example let-in-probe -- [minutes] [seeds]

use std::collections::HashMap;

use game::{
    busiest_hour, meso_city, Game, MacroDefaults, MesoDefaults, MicroDefaults, PedestrianDefaults, StarterCity, LENS_MAX_SPEED, MICRO_STEP,
};
use sim_core::network::{LaneGraph, LinkId};

const KINDS: [&str; 2] = ["from a gate", "between signals"];
const TURNS: [&str; 3] = ["left", "straight on", "right"];
const PLANS: [&str; 4] = ["trials off", "letting in", "waiting for course", "both"];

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

/// A movement watched: its link, index, kind of link and turn.
struct Move {
    link: usize,
    mi: usize,
    kind: usize,
    turn: usize,
}

/// One plan's run: by kind and turn, movements watched and each tier's sends; and micro's missed
/// turns, vehicles gone out, conflicts under 1 s and crossings on red.
#[derive(Default, Clone, Copy)]
struct Run {
    moves: [[f64; 3]; 2],
    sent: [[[f64; 2]; 3]; 2],
    missed: f64,
    exited: f64,
    conflicts: f64,
    on_red: f64,
}

fn add(a: &mut Run, b: &Run, f: f64) {
    for k in 0..2 {
        for t in 0..3 {
            a.moves[k][t] += b.moves[k][t] * f;
            for i in 0..2 {
                a.sent[k][t][i] += b.sent[k][t][i] * f;
            }
        }
    }
    a.missed += b.missed * f;
    a.exited += b.exited * f;
    a.conflicts += b.conflicts * f;
    a.on_red += b.on_red * f;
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
            g.set_let_in(plan % 2 == 1);
            g.set_wait_for_course(plan >= 2);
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
            let mut moves = Vec::new();
            let mut by_pair = HashMap::new();
            for l in 0..n {
                let link = gr.link(LinkId(l));
                if edge(link.to) {
                    continue;
                }
                for (mi, mv) in meso.movements(LinkId(l)).iter().enumerate() {
                    if mv.signal.is_none() {
                        continue;
                    }
                    let (kind, t) = (usize::from(!edge(link.from)), turn(&gr, LinkId(l), mv.to));
                    by_pair.insert((l, mv.to.0), moves.len());
                    moves.push(Move { link: l, mi, kind, turn: t });
                    run.moves[kind][t] += 1.0;
                }
            }
            let mut was: HashMap<u64, LinkId> = HashMap::new();
            let end = minutes * 60.0 - 1e-9;
            while g.lens().time() < end || meso.time() < end {
                if g.lens().time() <= meso.time() + 1e-9 && g.lens().time() < end {
                    g.frame(MICRO_STEP / LENS_MAX_SPEED);
                    let m = g.lens().micro();
                    let mut now_on = HashMap::new();
                    for v in m.vehicles() {
                        let l = gr.lane(v.lane).link;
                        if let Some(&from) = was.get(&v.id) {
                            if from != l {
                                if let Some(&w) = by_pair.get(&(from.0, l.0)) {
                                    let x: &Move = &moves[w];
                                    run.sent[x.kind][x.turn][0] += 1.0;
                                }
                            }
                        }
                        now_on.insert(v.id, l);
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
            }
            for x in &moves {
                run.sent[x.kind][x.turn][1] += meso.log().movement_sent[x.link][x.mi];
            }
            let log = g.lens().micro().log();
            run.missed = log.missed as f64;
            run.exited = log.exited as f64;
            run.conflicts = log.conflicts.iter().filter(|c| c.pet < 1.0).count() as f64;
            run.on_red = log.crossings.iter().filter(|c| c.on_red).count() as f64;
        }
        runs.push(by_plan);
    }
    let show = |c: &[Run; 4]| {
        for (pi, pn) in PLANS.iter().enumerate() {
            let x = &c[pi];
            println!(
                "   {pn}: micro missed {:.1}, gone out {:.1}, conflicts under 1 s {:.1}, crossings on red {:.1}",
                x.missed, x.exited, x.conflicts, x.on_red
            );
            for (k, kn) in KINDS.iter().enumerate() {
                for (t, tn) in TURNS.iter().enumerate() {
                    let d = x.moves[k][t].max(1.0);
                    println!(
                        "    {kn}, {tn}: {:.0} movements, sends a movement micro {:.2}, meso {:.2}",
                        x.moves[k][t],
                        x.sent[k][t][0] / d,
                        x.sent[k][t][1] / d
                    );
                }
            }
        }
    };
    println!("{minutes} min; each tier's sends by turn, by micro's plan:");
    let r = runs.len() as f64;
    let mut mean = [Run::default(); 4];
    for (i, run) in runs.iter().enumerate() {
        println!("  seed {}:", i + 1);
        show(run);
        for k in 0..4 {
            add(&mut mean[k], &run[k], 1.0 / r);
        }
    }
    println!("  mean:");
    show(&mean);
    Ok(())
}
