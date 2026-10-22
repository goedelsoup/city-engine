//! Runs the starter city on the lens, the whole city in view, and on meso alone, from its
//! busiest hour, and follows each permissive left turn over minutes 10 to 40. For each, on both
//! tiers: the left turns made on the arrow, with oncoming traffic held; in the permissive
//! green, its line green and an oncoming line not red; and after, on its amber. Beside the
//! permissive ones, the oncoming vehicles that went meanwhile, an hour, and Drew's capacity for
//! the turn's headways at that flow, the rate a lane always queued would serve were the
//! oncoming vehicles spaced at random. Then the vehicle-seconds each tier spent on vehicles
//! bound for a left turn, on the link before it, and on all; and, for each state of the turn's
//! line, the vehicles on the turn as it begins and the vehicle-seconds spent on the turn in it,
//! micro's split into those standing and by speed. SEED, if set, draws the lens's routes from
//! another seed than the game's.
//! A probe; output is evidence about the engine, never about cities.
//!
//!     cargo run --release -p game --example left-probe

use game::{busiest_hour, meso_city, Game, MacroDefaults, MesoDefaults, MicroDefaults, StarterCity};
use sim_core::meso::MesoSim;
use sim_core::micro::{Route, StopLine};
use sim_core::network::{LaneId, LinkId};
use sim_core::yielding::GapAcceptance;

/// Left turns made on the arrow, in the permissive green and on the amber, and the oncoming
/// vehicles that went in the permissive green.
#[derive(Default, Clone, Copy)]
struct Served {
    arrow: f64,
    permissive: f64,
    amber: f64,
    oncoming: f64,
}

/// What the left turn's line and its oncoming lines show at `t`: 0 its arrow, 1 its permissive
/// green, 2 its amber, 3 red.
fn state(left: &StopLine, oncoming: &[StopLine], t: f64) -> usize {
    if left.is_green(t) {
        if oncoming.iter().any(|s| !s.is_red(t)) {
            1
        } else {
            0
        }
    } else if left.is_amber(t) {
        2
    } else {
        3
    }
}

fn main() -> Result<(), String> {
    let root = pack::repo_root()?;
    let text = std::fs::read_to_string(root.join("starter-city.toml")).map_err(|e| e.to_string())?;
    let mut city = StarterCity::parse(&text)?;
    let (micro_d, meso_d, macro_d) = (MicroDefaults::load(&root)?, MesoDefaults::load(&root)?, MacroDefaults::load(&root)?);
    let peak = busiest_hour(&city, &macro_d);
    city.demand.starts_at = peak as f64;
    let mut game = match std::env::var("SEED") {
        Ok(s) => Game::with_seed(&city, micro_d, &meso_d, &macro_d, s.parse().map_err(|_| format!("not a seed: {s}"))?),
        Err(_) => Game::new(&city, micro_d, &meso_d, &macro_d),
    };
    game.set_speed(game::LENS_MAX_SPEED);
    let mut meso = meso_city(&city, &meso_d, &macro_d, peak);
    let gm = game.lens().micro().graph().clone();
    // Each left turn: its lane, its line, the lanes it gives way to and their lines, its gap,
    // and on meso its movement and those it gives way to, as (link, movement index).
    struct Left {
        lane: LaneId,
        line: StopLine,
        to: Vec<LaneId>,
        lines: Vec<StopLine>,
        gap: GapAcceptance,
        movement: (usize, usize),
        opposing: Vec<(usize, usize)>,
    }
    let micro = game.lens().micro();
    let index = |link: LinkId, to: LinkId| meso.movements(link).iter().position(|m| m.to == to).unwrap();
    let lefts: Vec<Left> = (0..gm.lane_count())
        .filter_map(|l| {
            let lane = LaneId(l);
            let (to, gap) = micro.yields_to(lane)?;
            let link = gm.lane(lane).link;
            let m = index(link, gm.lane(gm.successors(lane)[0]).link);
            let y = meso.movements(link)[m].yields.as_ref().expect("meso gives way on the same movement");
            Some(Left {
                lane,
                line: *micro.stop_line(lane).expect("a left turn has a line"),
                to: to.to_vec(),
                lines: to.iter().map(|&o| *micro.stop_line(o).expect("an oncoming lane has a line")).collect(),
                gap,
                movement: (link.0, m),
                opposing: y.to.iter().map(|&(a, b)| (a.0, index(a, b))).collect(),
            })
        })
        .collect();
    let next = |route: &Route, link: usize| match route {
        Route::Path(p) => p.iter().map(|&x| gm.lane(x).link.0).skip_while(|&x| x != link).find(|&x| x != link),
        _ => None,
    };
    let (warm, end) = (600.0, 2400.0);
    let (mut on_micro, mut on_meso) = (vec![Served::default(); lefts.len()], vec![Served::default(); lefts.len()]);
    let mut permissive_s = vec![0.0; lefts.len()];
    // Vehicle-seconds bound for a left turn on the link before it, and in all, micro then meso.
    let (mut micro_vs, mut meso_vs) = ((0.0, 0.0), (0.0, 0.0));
    let mut micro_in_lane = 0.0;
    // Vehicles on the turn at the start of each state, summed over its starts, micro then meso,
    // and the starts counted.
    let mut at_start = [[0.0f64; 3]; 4];
    let mut last_state: Vec<Option<usize>> = vec![None; lefts.len()];
    // Vehicle-seconds on the turn by the state its line was in, micro then meso.
    let mut by_state = [[0.0f64; 2]; 4];
    // Of micro's, the vehicle-seconds standing, below 1 m/s.
    let mut standing = [0.0f64; 4];
    // Micro's vehicle-seconds on the turn by state and speed: below 1, 5, 10 and 15 m/s, and above.
    let mut speeds = [[0.0f64; 5]; 4];
    let mut seen = 0;
    let sent = |meso: &MesoSim, (l, m): (usize, usize)| meso.log().movement_sent[l].get(m).copied().unwrap_or(0.0);
    while game.lens().time() + 1e-9 < end {
        let before = game.lens().time();
        let micro = game.lens().micro();
        let bound_micro: f64 = lefts
            .iter()
            .map(|x| {
                let (from, to) = (x.movement.0, gm.lane(gm.successors(x.lane)[0]).link.0);
                micro.vehicles().iter().filter(|v| gm.lane(v.lane).link.0 == from && next(v.route(), from) == Some(to)).count() as f64
            })
            .sum();
        let per_lane: Vec<(usize, f64, f64)> = lefts
            .iter()
            .map(|x| {
                let on = || micro.vehicles().iter().filter(|v| v.lane == x.lane);
                (state(&x.line, &x.lines, before), on().count() as f64, on().filter(|v| v.v < 1.0).count() as f64)
            })
            .collect();
        let in_lane: f64 = per_lane.iter().map(|p| p.1).sum();
        let binned: Vec<(usize, usize)> = lefts
            .iter()
            .flat_map(|x| {
                let st = state(&x.line, &x.lines, before);
                micro
                    .vehicles()
                    .iter()
                    .filter(move |v| v.lane == x.lane)
                    .map(move |v| (st, [1.0, 5.0, 10.0, 15.0].iter().filter(|&&b| v.v >= b).count()))
            })
            .collect();
        let all_micro = micro.vehicles().len() as f64;
        game.frame(1.0 / 60.0);
        let now = game.lens().time();
        let counting = before >= warm;
        if counting {
            micro_vs.0 += bound_micro * (now - before);
            micro_in_lane += in_lane * (now - before);
            for &(st, b) in &binned {
                speeds[st][b] += now - before;
            }
            for &(st, n, still) in &per_lane {
                by_state[st][0] += n * (now - before);
                standing[st] += still * (now - before);
            }
            micro_vs.1 += all_micro * (now - before);
        }
        while meso.time() + 1e-9 < now {
            let t = meso.time();
            let was: Vec<(f64, f64)> =
                lefts.iter().map(|x| (sent(&meso, x.movement), x.opposing.iter().map(|&o| sent(&meso, o)).sum())).collect();
            meso.step();
            if t < warm {
                continue;
            }
            for (i, x) in lefts.iter().enumerate() {
                let (went, oncoming) =
                    (sent(&meso, x.movement) - was[i].0, x.opposing.iter().map(|&o| sent(&meso, o)).sum::<f64>() - was[i].1);
                let s = &mut on_meso[i];
                match state(&x.line, &x.lines, t) {
                    0 => s.arrow += went,
                    1 => {
                        s.permissive += went;
                        s.oncoming += oncoming;
                    }
                    2 => s.amber += went,
                    _ => {}
                }
            }
            for x in &lefts {
                by_state[state(&x.line, &x.lines, t)][1] += meso.movement_vehicles(LinkId(x.movement.0))[x.movement.1] * meso.dt();
            }
            let b: f64 = lefts.iter().map(|x| meso.movement_vehicles(LinkId(x.movement.0))[x.movement.1]).sum();
            meso_vs.0 += b * meso.dt();
            meso_vs.1 += meso.vehicles() * meso.dt();
        }
        if counting {
            for (i, x) in lefts.iter().enumerate() {
                let st = state(&x.line, &x.lines, now);
                if last_state[i].is_some_and(|w| w != st) {
                    let micro_n = game.lens().micro().vehicles().iter().filter(|v| v.lane == x.lane).count() as f64;
                    at_start[st][0] += micro_n;
                    at_start[st][1] += meso.movement_vehicles(LinkId(x.movement.0))[x.movement.1];
                    at_start[st][2] += 1.0;
                }
                last_state[i] = Some(st);
            }
        }
        let crossings = &game.lens().micro().log().crossings;
        if counting {
            for (i, x) in lefts.iter().enumerate() {
                if state(&x.line, &x.lines, before) == 1 {
                    permissive_s[i] += now - before;
                }
                for c in &crossings[seen..] {
                    // A crossing logs the end of its step; the state is the step's start.
                    let st = state(&x.line, &x.lines, c.t - 1e-6 - game.lens().micro().dt());
                    let s = &mut on_micro[i];
                    if c.lane == x.lane {
                        match st {
                            0 => s.arrow += 1.0,
                            1 => s.permissive += 1.0,
                            2 => s.amber += 1.0,
                            _ => {}
                        }
                    } else if x.to.contains(&c.lane) && st == 1 {
                        s.oncoming += 1.0;
                    }
                }
            }
        }
        seen = crossings.len();
    }
    println!("per left turn, minutes 10-40, micro | meso: on the arrow, in the permissive green, on the amber; oncoming an hour of permissive green, and Drew's capacity at it");
    let (mut tm, mut te) = (Served::default(), Served::default());
    let (mut drew_m, mut drew_e) = (0.0, 0.0);
    let hour = |n: f64, s: f64| n / s.max(1e-9) * 3600.0;
    for (i, x) in lefts.iter().enumerate() {
        let (m, e, p) = (on_micro[i], on_meso[i], permissive_s[i]);
        let (qm, qe) = (hour(m.oncoming, p), hour(e.oncoming, p));
        let (dm, de) = (x.gap.capacity(qm / 3600.0) * 3600.0, x.gap.capacity(qe / 3600.0) * 3600.0);
        println!(
            "lane {:3} | {:4.0} {:4.0} {:4.0} {:5.0} {:4.0} | {:5.1} {:5.1} {:5.1} {:5.0} {:4.0}",
            x.lane.0, m.arrow, m.permissive, m.amber, qm, dm, e.arrow, e.permissive, e.amber, qe, de
        );
        for (t, s) in [(&mut tm, m), (&mut te, e)] {
            t.arrow += s.arrow;
            t.permissive += s.permissive;
            t.amber += s.amber;
            t.oncoming += s.oncoming;
        }
        drew_m += dm * p;
        drew_e += de * p;
    }
    let p: f64 = permissive_s.iter().sum();
    println!(
        "all: micro {:.0} on arrows, {:.0} permissive, {:.0} on amber, {:.0} an hour permissive against Drew's {:.0} | meso {:.1}, {:.1}, {:.1}, {:.0} against {:.0}",
        tm.arrow, tm.permissive, tm.amber, hour(tm.permissive, p), drew_m / p, te.arrow, te.permissive, te.amber, hour(te.permissive, p), drew_e / p
    );
    println!(
        "vehicle-seconds, minutes 10-40: bound for a left turn on the link before it, micro {:.0}, {:.0} of them in the left-turn lane, meso {:.0}; all, micro {:.0}, meso {:.0}",
        micro_vs.0, micro_in_lane, meso_vs.0, micro_vs.1, meso_vs.1
    );
    for (st, name) in ["the arrow", "the permissive green", "the amber", "red"].iter().enumerate() {
        let [m, e, n] = at_start[st];
        println!(
            "on the turn as {name} begins, a left turn's mean: micro {:.2}, meso {:.2}, over {n:.0} starts; vehicle-seconds on the turn in it, micro {:.0}, {:.0} of them standing, meso {:.0}",
            m / n.max(1.0),
            e / n.max(1.0),
            by_state[st][0],
            standing[st],
            by_state[st][1]
        );
    }
    for (st, row) in speeds.iter().enumerate() {
        println!("micro vehicle-seconds on the turn in state {st} by speed, <1 <5 <10 <15 >=15 m/s: {:?}", row.map(|x| x.round()));
    }
    Ok(())
}
