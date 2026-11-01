//! Where meso's lag after walkers restarts a queue, against where micro's queue head moves off
//! again, in the starter city from empty at the busiest hour over `minutes` of game time (default
//! 60), the lens with walkers and meso alone held for the crossings they have in use, with the
//! lag after walkers, stepped as the link probe steps them. Each time a crossing's walkers clear,
//! every movement it held whose line is green and that no other crossing still holds is a
//! release. For each it asks meso's test of a queue at the line, the density of its lane group's
//! last cell past the curve's critical density, which starts the head lag from the release, and
//! micro's, a head standing within 10 m of the end of a lane serving the movement and bound for
//! it, which moves off from a stand, read on the lens's step its walkers cleared. It prints the
//! releases by the kind of link, from a gate to a signal and between signals, and by the way the
//! movement turns, as both tests answer them, and the most the lag could withhold on those meso
//! restarts: the movement's lanes at the curve's capacity over the head lag's held seconds to the
//! green's end. Then the same over the run's last third. A probe; output is evidence about the
//! engine, never about cities.
//!
//!     cargo run --release -p game --example lag-restart-probe -- [minutes]

use std::collections::HashMap;

use game::{
    busiest_hour, meso_city, Game, MacroDefaults, MesoDefaults, MicroDefaults, PedestrianDefaults, StarterCity, LENS_MAX_SPEED, MICRO_STEP,
};
use sim_core::micro::{MicroSim, Route};
use sim_core::network::{LaneGraph, LinkId};

const STANDING: f64 = 0.1;
const NEAR: f64 = 10.0;
const KINDS: [&str; 2] = ["from a gate to a signal", "between signals"];
const TURNS: [&str; 3] = ["left", "straight on", "right"];

/// Releases by link kind and turn: by micro's test (head standing) then meso's (past critical),
/// and the vehicles the lag could withhold on meso's restarts, by micro's test.
#[derive(Default, Clone)]
struct Tally {
    n: [[[[usize; 2]; 2]; 3]; 2],
    withheld: [[[f64; 2]; 3]; 2],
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

fn print(name: &str, tally: &Tally) {
    println!("{name}: releases on a green, as micro's test (head standing) and meso's (last cell past critical) answer them");
    for (k, kn) in KINDS.iter().enumerate() {
        for (r, rn) in TURNS.iter().enumerate() {
            let n = &tally.n[k][r];
            let all: usize = n.iter().flatten().sum();
            if all == 0 {
                continue;
            }
            println!(
                "  {kn}, {rn}: {all}; both {}, micro only {}, meso only {}, neither {}; meso could withhold {:.1} veh where micro's head stood, {:.1} where none did",
                n[1][1], n[1][0], n[0][1], n[0][0], tally.withheld[k][r][1], tally.withheld[k][r][0]
            );
        }
    }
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
    let mut meso = meso_city(&city, &meso_d, &macro_d, peak);
    meso.set_lag_after_walkers(true);
    let lag = meso_d.head_lag.as_ref().map(|h| h.1.clone()).ok_or("the game charges no head lag")?;
    let (critical, cap) = (meso.flow_density().critical(), meso.flow_density().capacity());
    let n = meso.graph().link_count();
    let gr = meso.graph().clone();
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
    // The links each link's start crossing holds: those with a movement onto it.
    let into: Vec<Vec<(usize, usize)>> = (0..n)
        .map(|j| {
            (0..n)
                .flat_map(|i| meso.movements(LinkId(i)).iter().enumerate().filter(move |(_, mv)| mv.to.0 == j).map(move |(m, _)| (i, m)))
                .collect()
        })
        .collect();
    let (mut all, mut late) = (Tally::default(), Tally::default());
    let (mut was, mut micro_was) = (vec![[false; 2]; n], vec![[false; 2]; n]);
    let mut stood_at: HashMap<(usize, usize), bool> = HashMap::new();
    for minute in 1..=minutes as usize {
        let t = minute as f64 * 60.0;
        while g.lens().time() + 1e-9 < t || meso.time() + 1e-9 < t {
            if g.lens().time() + 1e-9 < t && g.lens().time() <= meso.time() + 1e-9 {
                g.frame(MICRO_STEP / LENS_MAX_SPEED);
                // Micro's test is read the frame its walkers clear, before its head moves off.
                let m = g.lens().micro();
                for l in 0..n {
                    for at_end in [false, true] {
                        let now = m.crossing_walked(LinkId(l), at_end);
                        if micro_was[l][usize::from(at_end)] && !now {
                            let held: Vec<(usize, usize)> =
                                if at_end { (0..meso.movements(LinkId(l)).len()).map(|mv| (l, mv)).collect() } else { into[l].clone() };
                            for (i, mi) in held {
                                stood_at.insert((i, mi), standing(m, LinkId(i), meso.movements(LinkId(i))[mi].to));
                            }
                        }
                        micro_was[l][usize::from(at_end)] = now;
                    }
                }
                continue;
            }
            let m = g.lens().micro();
            let mut released = Vec::new();
            for l in 0..n {
                for at_end in [false, true] {
                    let now = m.crossing_walked(LinkId(l), at_end);
                    meso.set_crossing_in_use(LinkId(l), at_end, now);
                    if was[l][usize::from(at_end)] && !now {
                        if at_end {
                            released.extend((0..meso.movements(LinkId(l)).len()).map(|mv| (l, mv)));
                        } else {
                            released.extend(into[l].iter().copied());
                        }
                    }
                    was[l][usize::from(at_end)] = now;
                }
            }
            released.sort_unstable();
            released.dedup();
            let time = meso.time();
            for (i, mi) in released {
                let mv = meso.movements(LinkId(i))[mi].clone();
                let (Some(k), Some(s)) = (kind(i), mv.signal) else { continue };
                if meso.crossing_walked(LinkId(i), true) || meso.crossing_walked(mv.to, false) {
                    continue;
                }
                let (green, tau) =
                    ((s.green_end - s.green_start).rem_euclid(s.cycle), ((time - s.offset) - s.green_start).rem_euclid(s.cycle));
                if tau <= 0.0 || tau >= green {
                    continue;
                }
                let r = turn(&gr, LinkId(i), mv.to);
                let stood = usize::from(stood_at.get(&(i, mi)).copied().unwrap_or(false));
                let past = meso.last_group_density(LinkId(i), mi) > critical;
                let withheld = if past { mv.lanes as f64 * cap * lag.held_by(green - tau) } else { 0.0 };
                for tally in std::iter::once(&mut all).chain((time >= minutes * 40.0).then_some(&mut late)) {
                    tally.n[k][r][stood][usize::from(past)] += 1;
                    tally.withheld[k][r][stood] += withheld;
                }
            }
            meso.step();
        }
    }
    println!("{minutes} min; meso's critical density {critical:.4} veh/m a lane, capacity {cap:.4} veh/s a lane");
    print(&format!("over {minutes} min"), &all);
    print(&format!("from minute {:.0}", minutes * 2.0 / 3.0), &late);
    Ok(())
}
