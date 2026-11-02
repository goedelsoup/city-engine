//! Why micro's straight-on vehicles stay in a kerb lane behind a right-turner, in the starter city
//! from empty at the busiest hour over `minutes` of game time (default 60), with walkers, as the
//! link probe runs the lens. Each step, each vehicle on a link from a gate to a signal or between
//! signals that goes straight on over the link's end, stands, below 0.1 m/s, in the link's kerb
//! lane while that lane's line is green, with a standing vehicle ahead of it in the lane that turns
//! right there, is counted. Its second is named by the lane beside it: whether that lane is on its
//! course, leading on to the link its route takes next onto a lane there that leads on to the link
//! after, as micro's lane changes read a course; whether no vehicle there overlaps it; and why it
//! kept its lane, as micro's log gives MOBIL's reason, or that MOBIL did not weigh the lane. Each
//! second is also named by how the vehicle turns at the end of the next link. It prints these, by
//! the kind of link, and the lane changes straight-on vehicles made out of a kerb lane into a
//! signal, for their route or by MOBIL's incentive, and the links with the most such seconds, with
//! the lanes each of the first three's lanes leads to. A probe; output is evidence about the
//! engine, never about cities.
//!
//!     cargo run --release -p game --example kerb-lane-change-probe -- [minutes]

use std::collections::{HashMap, HashSet};

use game::{busiest_hour, Game, MacroDefaults, MesoDefaults, MicroDefaults, PedestrianDefaults, StarterCity, LENS_MAX_SPEED, MICRO_STEP};
use sim_core::micro::{Kept, Route};
use sim_core::network::{LaneGraph, LaneId, LinkId};

const STOOD: f64 = 0.1;
const KINDS: [&str; 2] = ["from a gate to a signal", "between signals"];
const NEXT: [&str; 4] = ["left", "straight on", "right", "out of the lens or the route's end"];
const WHY: [&str; 9] = [
    "lane beside off course, not weighed",
    "on course, MOBIL saw it busy",
    "on course, no room",
    "on course, it would brake past b_safe",
    "on course, its new follower would brake past b_safe",
    "on course, one crossing in behind would brake past b_safe",
    "on course, safe, incentive not above 0",
    "on course, not in the log",
    "no lane beside",
];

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

/// Whether `lane` goes on along `path` from leg `at`, as micro's course reads it: it leads to
/// the path's next lane, or to a lane on that lane's link that leads on to the link after.
fn on_course(g: &LaneGraph, path: &[LaneId], at: usize, lane: LaneId) -> bool {
    let Some(&next) = path.get(at + 1) else { return false };
    let succ = g.successors(lane);
    if succ.contains(&next) {
        return true;
    }
    let link = g.lane(next).link;
    let after = path.get(at + 2).map(|&l| g.lane(l).link);
    succ.iter().any(|&l| g.lane(l).link == link && after.is_none_or(|a| g.successors(l).iter().any(|&m| g.lane(m).link == a)))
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
    g.set_walkers(&PedestrianDefaults::load(&root)?)?;
    g.set_speed(LENS_MAX_SPEED);
    let gr = g.lens().micro().graph().clone();
    let n = gr.link_count();
    let edge = |j| {
        let q = gr.junction(j).position;
        q[0].min(q[1]) < city.grid.edge - 1e-6
            || q[0].max(q[1]) > city.grid.edge + (city.grid.columns.max(city.grid.rows) - 1) as f64 * city.grid.block + 1e-6
    };
    let kind: Vec<Option<usize>> = (0..n)
        .map(|l| {
            let link = gr.link(LinkId(l));
            if edge(link.to) {
                None
            } else if edge(link.from) {
                Some(0)
            } else {
                Some(1)
            }
        })
        .collect();
    let len = g.lens().micro().vehicle_length();
    let mut secs = [[0.0; 9]; 2];
    let mut room = [[0.0; 2]; 2];
    let mut by_next = [[0.0; 4]; 2];
    let mut incentive: [Vec<f64>; 2] = [Vec::new(), Vec::new()];
    let mut by_link: HashMap<usize, f64> = HashMap::new();
    let mut stood_ids: [HashSet<u64>; 2] = [HashSet::new(), HashSet::new()];
    let mut changes = [[0usize; 2]; 2];
    let mut straight_left = [0usize; 2];
    let mut was: HashMap<u64, LinkId> = HashMap::new();
    while g.lens().time() < minutes * 60.0 - 1e-9 {
        g.frame(MICRO_STEP / LENS_MAX_SPEED);
        let m = g.lens().micro();
        let t = m.time();
        let next_link = |v: &sim_core::micro::Vehicle, k: usize| match v.route() {
            Route::Path(p) => p.get(v.leg() + k).map(|&x| gr.lane(x).link),
            Route::Follow => None,
        };
        let mut on: HashMap<usize, Vec<(f64, f64, Option<usize>)>> = HashMap::new();
        for v in m.vehicles() {
            let l = gr.lane(v.lane).link;
            on.entry(v.lane.0).or_default().push((v.s, v.v, next_link(v, 1).map(|to| turn(&gr, l, to))));
        }
        let mut now = HashMap::new();
        for v in m.vehicles() {
            let l = gr.lane(v.lane).link;
            now.insert(v.id, l);
            if let Some(&from) = was.get(&v.id) {
                if from != l {
                    if let Some(k) = kind[from.0] {
                        if turn(&gr, from, l) == 1 {
                            straight_left[k] += 1;
                        }
                    }
                }
            }
        }
        was = now;
        let kept: HashMap<(u64, usize), Kept> = m.kept_lanes().iter().map(|&(id, lane, k)| ((id, lane.0), k)).collect();
        for &(id, from, to, for_route) in m.changed_lanes() {
            let l = gr.lane(from).link;
            let (Some(k), Some(v)) = (kind[l.0], m.vehicle(id)) else { continue };
            if gr.lane(from).index != 0 || gr.lane(to).link != l {
                continue;
            }
            if next_link(v, 1).is_some_and(|nx| turn(&gr, l, nx) == 1) {
                changes[k][usize::from(for_route)] += 1;
            }
        }
        for v in m.vehicles() {
            let l = gr.lane(v.lane).link;
            let Some(k) = kind[l.0] else { continue };
            if gr.lane(v.lane).index != 0 || v.v >= STOOD {
                continue;
            }
            let Route::Path(p) = v.route() else { continue };
            let Some(to) = next_link(v, 1) else { continue };
            if turn(&gr, l, to) != 1 || !m.stop_line(v.lane).is_some_and(|s| s.is_green(t)) {
                continue;
            }
            let behind_right = on[&v.lane.0].iter().any(|x| x.0 > v.s && x.1 < STOOD && x.2 == Some(2));
            if !behind_right {
                continue;
            }
            stood_ids[k].insert(v.id);
            *by_link.entry(l.0).or_default() += MICRO_STEP;
            let nx = match next_link(v, 2) {
                Some(after) if kind[to.0].is_some() => turn(&gr, to, after),
                _ => 3,
            };
            by_next[k][nx] += MICRO_STEP;
            let why = match gr.link(l).lanes.get(1).copied() {
                None => 8,
                Some(beside) => {
                    let fits = on.get(&beside.0).is_none_or(|xs| xs.iter().all(|x| x.0 - v.s >= len || v.s - x.0 >= len));
                    room[k][usize::from(fits)] += MICRO_STEP;
                    if !on_course(&gr, p, v.leg(), beside) {
                        0
                    } else {
                        match kept.get(&(v.id, beside.0)) {
                            Some(Kept::Busy) => 1,
                            Some(Kept::NoRoom) => 2,
                            Some(Kept::OwnBraking) => 3,
                            Some(Kept::Follower) => 4,
                            Some(Kept::Across) => 5,
                            Some(Kept::Incentive(x)) => {
                                incentive[k].push(*x);
                                6
                            }
                            None => 7,
                        }
                    }
                }
            };
            secs[k][why] += MICRO_STEP;
        }
    }
    println!("{minutes} min; straight-on vehicles standing in a kerb lane on its green behind a standing right-turner:");
    for (k, kn) in KINDS.iter().enumerate() {
        let all: f64 = secs[k].iter().sum();
        println!(
            "  {kn}: {all:.0} s over {} vehicles, of {} leaving straight on; {:.2} s each that stood",
            stood_ids[k].len(),
            straight_left[k],
            all / stood_ids[k].len().max(1) as f64
        );
        for (w, wn) in WHY.iter().enumerate() {
            if secs[k][w] > 0.0 {
                println!("    {wn}: {:.0} s", secs[k][w]);
            }
        }
        if !incentive[k].is_empty() {
            incentive[k].sort_by(f64::total_cmp);
            println!("    median incentive where it was not above 0: {:.3} m/s²", incentive[k][incentive[k].len() / 2]);
        }
        println!("    no vehicle beside overlapping it {:.0} s, one overlapping {:.0} s", room[k][1], room[k][0]);
        let row: Vec<String> = NEXT.iter().enumerate().map(|(x, xn)| format!("{xn} {:.0} s", by_next[k][x])).collect();
        println!("    by its turn at the next link's end: {}", row.join(", "));
        println!("    straight-on changes out of a kerb lane: {} by MOBIL's incentive, {} for the route", changes[k][0], changes[k][1]);
    }
    let mut links: Vec<_> = by_link.into_iter().collect();
    links.sort_by(|a, b| b.1.total_cmp(&a.1));
    let row: Vec<String> = links.iter().take(8).map(|(l, s)| format!("{l} {s:.0} s")).collect();
    println!("  the links with the most: {}", row.join(", "));
    for (l, _) in links.iter().take(3) {
        let lanes: Vec<String> = gr
            .link(LinkId(*l))
            .lanes
            .iter()
            .map(|&x| {
                let to: Vec<String> = gr.successors(x).iter().map(|&y| format!("{}.{}", gr.lane(y).link.0, gr.lane(y).index)).collect();
                format!("{l}.{} to {}", gr.lane(x).index, to.join(" "))
            })
            .collect();
        println!("    {}", lanes.join("; "));
    }
    Ok(())
}
