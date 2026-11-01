//! What a queue moving off again as walkers clear costs on each tier, in the starter city from
//! empty at the busiest hour over `minutes` of game time (default 60): the lens with walkers, and
//! beside it two runs of meso alone, both held for the crossings the walkers have in use, one
//! with the lag after walkers and one without, stepped as the link probe steps them. Each time a
//! crossing's walkers clear, every movement it held whose line is green and that no other
//! crossing still holds is a release, and each tier follows it from then, on its own steps, until
//! a crossing holds the movement again, its line is no longer green or 20 s have passed. A
//! release is micro's restart if, on the lens's step its walkers cleared, a head stood within
//! 10 m of the end of a lane serving the movement and bound for it. For micro's restarts it
//! prints, by the kind of link, from a gate to a signal and between signals, and by the way the
//! movement turns, the vehicles each tier let through the movement a lane a second, by whole
//! seconds since the release, and in all a restart; then the same in all for the releases with
//! no head standing. A probe; output is evidence about the engine, never about cities.
//!
//!     cargo run --release -p game --example restart-cost-probe -- [minutes]

use std::collections::HashMap;

use game::{
    busiest_hour, meso_city, Game, MacroDefaults, MesoDefaults, MicroDefaults, PedestrianDefaults, StarterCity, LENS_MAX_SPEED, MICRO_STEP,
};
use sim_core::meso::MesoSim;
use sim_core::micro::{MicroSim, Route, StopLine};
use sim_core::network::{LaneGraph, LinkId};

const STANDING: f64 = 0.1;
const NEAR: f64 = 10.0;
const BINS: usize = 20;
const KINDS: [&str; 2] = ["from a gate to a signal", "between signals"];
const TURNS: [&str; 3] = ["left", "straight on", "right"];
const TIERS: [&str; 3] = ["micro", "meso with the lag after walkers", "meso without"];

/// A release being followed: its link kind and turn, its movement's lanes and line, when it
/// began and whether it was micro's restart.
#[derive(Clone, Copy)]
struct Spell {
    k: usize,
    r: usize,
    to: LinkId,
    lanes: f64,
    line: StopLine,
    since: f64,
    stood: bool,
}

/// By link kind, turn and whether micro's head stood: spells, and seconds open and vehicles let
/// through by whole seconds since the release.
#[derive(Clone)]
struct Tally {
    spells: [[[usize; 2]; 3]; 2],
    open: [[[[f64; BINS]; 2]; 3]; 2],
    passed: [[[[f64; BINS]; 2]; 3]; 2],
}

impl Default for Tally {
    fn default() -> Self {
        Tally { spells: [[[0; 2]; 3]; 2], open: [[[[0.0; BINS]; 2]; 3]; 2], passed: [[[[0.0; BINS]; 2]; 3]; 2] }
    }
}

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

/// Whether a head stands at the end of a lane of `from` leading on to `to`, bound for `to`.
fn standing(m: &MicroSim, from: LinkId, to: LinkId) -> bool {
    let g = m.graph();
    g.link(from).lanes.iter().filter(|&&lane| g.successors(lane).iter().any(|&n| g.lane(n).link == to)).any(|&lane| {
        let len = g.lane_length(lane);
        m.vehicles().iter().filter(|v| v.lane == lane).max_by(|a, b| a.s.total_cmp(&b.s)).is_some_and(|v| {
            v.v < STANDING
                && len - v.s <= NEAR
                && match v.route() {
                    Route::Path(p) => p.get(v.leg() + 1).is_some_and(|&n| g.lane(n).link == to),
                    Route::Follow => false,
                }
        })
    })
}

/// Whether a spell's movement is still open at `t`, by a tier's crossings.
fn open(s: &Spell, i: usize, walked: impl Fn(LinkId, bool) -> bool, t: f64) -> bool {
    s.line.is_green(t) && !walked(LinkId(i), true) && !walked(s.to, false) && t - s.since < BINS as f64
}

fn main() -> Result<(), String> {
    let minutes: f64 = std::env::args().nth(1).map_or(Ok(60.0), |a| a.parse().map_err(|e| format!("{a}: {e}")))?;
    let root = pack::repo_root()?;
    let text = std::fs::read_to_string(root.join("starter-city.toml")).map_err(|e| e.to_string())?;
    let mut city = StarterCity::parse(&text)?;
    let (micro_d, meso_d, macro_d) = (MicroDefaults::load(&root)?, MesoDefaults::load(&root)?, MacroDefaults::load(&root)?);
    let peak = busiest_hour(&city, &macro_d);
    city.demand.starts_at = peak as f64;
    let mut g = Game::new(&city, micro_d, &meso_d, &macro_d);
    let p = PedestrianDefaults::load(&root)?;
    if !p.meso_holds {
        return Err("meso-walker-holds does not hand meso the crossings".into());
    }
    g.set_walkers(&p)?;
    g.set_speed(LENS_MAX_SPEED);
    let mut mesos: [MesoSim; 2] = [meso_city(&city, &meso_d, &macro_d, peak), meso_city(&city, &meso_d, &macro_d, peak)];
    mesos[0].set_lag_after_walkers(true);
    let n = mesos[0].graph().link_count();
    let gr = mesos[0].graph().clone();
    let movements: Vec<Vec<_>> = (0..n).map(|i| mesos[0].movements(LinkId(i)).to_vec()).collect();
    let edge = |j| {
        let q = gr.junction(j).position;
        q[0].min(q[1]) < city.grid.edge - 1e-6
            || q[0].max(q[1]) > city.grid.edge + (city.grid.columns.max(city.grid.rows) - 1) as f64 * city.grid.block + 1e-6
    };
    let kind = |l: usize| -> Option<usize> {
        let link = gr.link(LinkId(l));
        if edge(link.to) {
            None
        } else if edge(link.from) {
            Some(0)
        } else {
            Some(1)
        }
    };
    // The movements each link's start crossing holds: those onto it.
    let into: Vec<Vec<(usize, usize)>> = (0..n)
        .map(|j| {
            (0..n)
                .flat_map(|i| movements[i].iter().enumerate().filter(|(_, mv)| mv.to.0 == j).map(move |(m, _)| (i, m)).collect::<Vec<_>>())
                .collect()
        })
        .collect();
    // The movements released as a crossing goes from in use to not.
    let released = |l: usize, at_end: bool| -> Vec<(usize, usize)> {
        if at_end {
            (0..movements[l].len()).map(|m| (l, m)).collect()
        } else {
            into[l].clone()
        }
    };
    // A spell for a release at `t`, if its line is green and it is from a gate or between signals.
    let spell = |i: usize, m: usize, t: f64, stood: bool| -> Option<Spell> {
        let mv = &movements[i][m];
        let (k, line) = (kind(i)?, mv.signal?);
        line.is_green(t).then(|| Spell { k, r: turn(&gr, LinkId(i), mv.to), to: mv.to, lanes: mv.lanes as f64, line, since: t, stood })
    };
    let mut tallies = [Tally::default(), Tally::default(), Tally::default()];
    let mut spells: [HashMap<(usize, usize), Spell>; 3] = [HashMap::new(), HashMap::new(), HashMap::new()];
    let (mut micro_was, mut meso_was) = (vec![[false; 2]; n], vec![[false; 2]; n]);
    let mut stood_at: HashMap<(usize, usize), bool> = HashMap::new();
    let mut crossings_seen = 0;
    for minute in 1..=minutes as usize {
        let t = minute as f64 * 60.0;
        while g.lens().time() + 1e-9 < t || mesos[0].time() + 1e-9 < t {
            if g.lens().time() + 1e-9 < t && g.lens().time() <= mesos[0].time() + 1e-9 {
                g.frame(MICRO_STEP / LENS_MAX_SPEED);
                let m = g.lens().micro();
                let now = m.time();
                // Vehicles let through this step, off a lane of a followed movement's link on to
                // the link it goes on to.
                let log = &m.log().crossings;
                for c in &log[crossings_seen..] {
                    let Some(v) = m.vehicle(c.vehicle) else { continue };
                    let (i, to) = (m.graph().lane(c.lane).link.0, m.graph().lane(v.lane).link);
                    let Some(mi) = movements[i].iter().position(|mv| mv.to == to) else { continue };
                    if let Some(s) = spells[0].get(&(i, mi)) {
                        let b = ((c.t - MICRO_STEP - s.since).max(0.0) as usize).min(BINS - 1);
                        tallies[0].passed[s.k][s.r][usize::from(s.stood)][b] += 1.0 / s.lanes;
                    }
                }
                crossings_seen = log.len();
                spells[0].retain(|&(i, _), s| open(s, i, |l, e| m.crossing_walked(l, e), now));
                for (l, was) in micro_was.iter_mut().enumerate() {
                    for at_end in [false, true] {
                        let walked = m.crossing_walked(LinkId(l), at_end);
                        if was[usize::from(at_end)] && !walked {
                            for (i, mi) in released(l, at_end) {
                                let stood = standing(m, LinkId(i), movements[i][mi].to);
                                stood_at.insert((i, mi), stood);
                                if let Some(s) = spell(i, mi, now, stood).filter(|s| open(s, i, |l, e| m.crossing_walked(l, e), now)) {
                                    tallies[0].spells[s.k][s.r][usize::from(stood)] += 1;
                                    spells[0].insert((i, mi), s);
                                }
                            }
                        }
                        was[usize::from(at_end)] = walked;
                    }
                }
                for s in spells[0].values() {
                    tallies[0].open[s.k][s.r][usize::from(s.stood)][((now - MICRO_STEP - s.since).max(0.0) as usize).min(BINS - 1)] +=
                        MICRO_STEP;
                }
                continue;
            }
            let m = g.lens().micro();
            let now = mesos[0].time();
            let mut fresh = Vec::new();
            for (l, was) in meso_was.iter_mut().enumerate() {
                for at_end in [false, true] {
                    let walked = m.crossing_walked(LinkId(l), at_end);
                    for meso in mesos.iter_mut() {
                        meso.set_crossing_in_use(LinkId(l), at_end, walked);
                    }
                    if was[usize::from(at_end)] && !walked {
                        fresh.extend(released(l, at_end));
                    }
                    was[usize::from(at_end)] = walked;
                }
            }
            for (tier, meso) in mesos.iter_mut().enumerate() {
                let (sp, tally) = (&mut spells[tier + 1], &mut tallies[tier + 1]);
                sp.retain(|&(i, _), s| open(s, i, |l, e| meso.crossing_walked(l, e), now));
                for &(i, mi) in &fresh {
                    let stood = stood_at.get(&(i, mi)).copied().unwrap_or(false);
                    if let Some(s) = spell(i, mi, now, stood).filter(|s| open(s, i, |l, e| meso.crossing_walked(l, e), now)) {
                        tally.spells[s.k][s.r][usize::from(stood)] += 1;
                        sp.insert((i, mi), s);
                    }
                }
                let before: Vec<((usize, usize), f64)> = sp.keys().map(|&(i, mi)| ((i, mi), meso.log().movement_sent[i][mi])).collect();
                meso.step();
                for ((i, mi), b) in before {
                    let s = sp[&(i, mi)];
                    let bin = ((now - s.since) as usize).min(BINS - 1);
                    tally.open[s.k][s.r][usize::from(s.stood)][bin] += meso.dt();
                    tally.passed[s.k][s.r][usize::from(s.stood)][bin] += (meso.log().movement_sent[i][mi] - b) / s.lanes;
                }
            }
        }
    }
    println!("{minutes} min; vehicles let through a lane a second open, by whole seconds since walkers cleared on micro's restarts, then a restart in all:");
    for (k, kn) in KINDS.iter().enumerate() {
        for (r, rn) in TURNS.iter().enumerate() {
            if tallies[0].spells[k][r][1] < 20 {
                continue;
            }
            println!("  {kn}, {rn}:");
            for (tier, name) in TIERS.iter().enumerate() {
                let tl = &tallies[tier];
                let cells: Vec<String> =
                    (0..BINS)
                        .map(|b| {
                            if tl.open[k][r][1][b] > 0.0 {
                                format!("{:.3}", tl.passed[k][r][1][b] / tl.open[k][r][1][b])
                            } else {
                                "-".into()
                            }
                        })
                        .collect();
                let (spells, open, passed) =
                    (tl.spells[k][r][1], tl.open[k][r][1].iter().sum::<f64>(), tl.passed[k][r][1].iter().sum::<f64>());
                println!(
                    "    {name}: {}; {spells} restarts, open {:.2} s, {:.3} a lane each",
                    cells.join(" "),
                    open / spells as f64,
                    passed / spells as f64
                );
            }
        }
    }
    println!("releases with no head standing on micro, a release in all:");
    for (k, kn) in KINDS.iter().enumerate() {
        for (r, rn) in TURNS.iter().enumerate() {
            if tallies[0].spells[k][r][0] < 20 {
                continue;
            }
            let row: Vec<String> = TIERS
                .iter()
                .enumerate()
                .map(|(tier, name)| {
                    let tl = &tallies[tier];
                    let (spells, open, passed) =
                        (tl.spells[k][r][0], tl.open[k][r][0].iter().sum::<f64>(), tl.passed[k][r][0].iter().sum::<f64>());
                    format!("{name} {spells}, open {:.2} s, {:.3} a lane", open / spells as f64, passed / spells as f64)
                })
                .collect();
            println!("  {kn}, {rn}: {}", row.join("; "));
        }
    }
    Ok(())
}
