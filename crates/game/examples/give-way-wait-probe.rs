//! How long micro's left-turners wait to give way at a signal and why the wait outlasts the green,
//! in the starter city from empty at the busiest hour over `minutes` of game time (default 60),
//! with walkers, as the link probe runs the lens. On each lane that gives way at the end of a link
//! from a gate to a signal or between signals, a vehicle's wait begins on the first step micro's
//! log names it waiting to give way and ends on the first step it is not named: it got its gap if
//! its line is still green then, or the green ran out on it if not. Each time a vehicle leaves a
//! lane given way to for the next link, it passes the point; the passes on the lanes a waiting
//! vehicle gives way to, during its wait, give how many came, the longest gap between passes,
//! counting the wait's start and end as bounds, and whether any gap between two passes was as long
//! as the critical gap. For a wait the green ran out on it also gives whether the lines of the
//! lanes given way to were then green, amber or red and the seconds the vehicle then stayed on the
//! lane. It also counts the vehicles leaving a lane that gives way by whether its line was green,
//! amber or red. It prints these by the kind of link, with the critical gap and turn headway, and
//! each left lane's green beside the green of the lanes it gives way to. Each step of a wait is
//! also named by the first vehicle on the lanes given way to, the one nearest its lane's end: none
//! there; moving, at or above 0.1 m/s; or standing, and then turning right with the crossing over
//! the start of the link it goes to in use, where the waiting vehicle goes too, turning right with
//! only another crossing over its turn in use, the one over its own link's end or over the start of
//! a link the waiting vehicle does not go to, turning right with none in use, going straight on, or
//! otherwise. A probe; output is evidence about the engine, never about cities.
//!
//!     cargo run --release -p game --example give-way-wait-probe -- [minutes]

use std::collections::{BTreeSet, HashMap};

use game::{busiest_hour, Game, MacroDefaults, MesoDefaults, MicroDefaults, PedestrianDefaults, StarterCity, LENS_MAX_SPEED, MICRO_STEP};
use sim_core::micro::Route;
use sim_core::network::{LaneGraph, LaneId, LinkId};

const KINDS: [&str; 2] = ["from a gate to a signal", "between signals"];
const ENDS: [&str; 2] = ["got its gap", "the green ran out"];
const LINES: [&str; 3] = ["green", "amber", "red"];
const STOOD: f64 = 0.1;
const FIRST: [&str; 7] = [
    "none there",
    "moving",
    "standing, turning right, the crossing over the start of the link both go to in use",
    "standing, turning right, only the crossing over its own link's end in use",
    "standing, turning right, no crossing in use",
    "standing, straight on",
    "standing, otherwise",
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

/// A wait under way: its lane, when it began and its seconds by the first vehicle on the lanes
/// it gives way to.
type Wait = (LaneId, f64, [f64; 7]);

/// By link kind and how the wait ended: waits, seconds waited, passes during them, longest gaps,
/// waits with a gap between passes as long as the critical gap; and for those the green ran
/// out on, the lines given way to by state and seconds then on the lane; and seconds waited by
/// the first vehicle on the lanes given way to.
#[derive(Default)]
struct Tally {
    waits: [[usize; 2]; 2],
    secs: [[f64; 2]; 2],
    passes: [[f64; 2]; 2],
    longest: [[f64; 2]; 2],
    a_gap: [[usize; 2]; 2],
    lines: [[usize; 3]; 2],
    after: [f64; 2],
    after_n: [usize; 2],
    first: [[[f64; 7]; 2]; 2],
    left_by: [[usize; 3]; 2],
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
    let edge = |j| {
        let q = gr.junction(j).position;
        q[0].min(q[1]) < city.grid.edge - 1e-6
            || q[0].max(q[1]) > city.grid.edge + (city.grid.columns.max(city.grid.rows) - 1) as f64 * city.grid.block + 1e-6
    };
    // Each lane that gives way at the end of a watched link: its kind and the lanes it gives
    // way to.
    let mut yielding: HashMap<usize, (usize, Vec<LaneId>)> = HashMap::new();
    let mut gap = None;
    let mut windows = BTreeSet::new();
    {
        let m = g.lens().micro();
        for lane in 0..gr.lane_count() {
            let link = gr.link(gr.lane(LaneId(lane)).link);
            if edge(link.to) {
                continue;
            }
            let Some((to, y)) = m.yields_to(LaneId(lane)) else { continue };
            gap = Some(y);
            yielding.insert(lane, (usize::from(!edge(link.from)), to.to_vec()));
            let w = |l: LaneId| m.stop_line(l).map(|s| format!("lane {} {:.1}-{:.1}", gr.lane(l).index, s.green_start, s.green_end));
            let own = w(LaneId(lane)).unwrap_or_default();
            let given: Vec<String> = to.iter().filter_map(|&o| w(o)).collect();
            windows.insert(format!("{own} against {}", given.join(", ")));
        }
    }
    let gap = gap.ok_or("no lane gives way")?;
    let mut tally = Tally::default();
    let mut passes: HashMap<usize, Vec<f64>> = HashMap::new();
    let mut waiting: HashMap<u64, Wait> = HashMap::new();
    // Vehicles the green ran out on while they waited: their lane, kind and when.
    let mut caught: HashMap<u64, (LaneId, usize, f64)> = HashMap::new();
    let mut was: HashMap<u64, LaneId> = HashMap::new();
    while g.lens().time() < minutes * 60.0 - 1e-9 {
        g.frame(MICRO_STEP / LENS_MAX_SPEED);
        let m = g.lens().micro();
        let t = m.time();
        let mut now = HashMap::new();
        for v in m.vehicles() {
            now.insert(v.id, v.lane);
            if let Some(&from) = was.get(&v.id) {
                if gr.lane(from).link != gr.lane(v.lane).link {
                    passes.entry(from.0).or_default().push(t);
                    if let (Some((k, _)), Some(s)) = (yielding.get(&from.0), m.stop_line(from)) {
                        let state = if s.is_green(t) {
                            0
                        } else if s.is_amber(t) {
                            1
                        } else {
                            2
                        };
                        tally.left_by[*k][state] += 1;
                    }
                }
            }
        }
        for (id, &(lane, k, at)) in &caught {
            if now.get(id) != Some(&lane) {
                tally.after[k] += t - at;
                tally.after_n[k] += 1;
            }
        }
        caught.retain(|id, x| now.get(id) == Some(&x.0));
        let named: HashMap<u64, LaneId> =
            m.giving_way().iter().filter_map(|&(id, _)| now.get(&id).filter(|l| yielding.contains_key(&l.0)).map(|&l| (id, l))).collect();
        let ended: Vec<(u64, Wait)> = waiting.iter().filter(|(id, _)| !named.contains_key(id)).map(|(&id, &w)| (id, w)).collect();
        for (id, (lane, start, first)) in ended {
            waiting.remove(&id);
            let (k, to) = &yielding[&lane.0];
            let k = *k;
            let line = m.stop_line(lane);
            let out = usize::from(line.is_some_and(|s| !s.is_green(t)));
            let mut times: Vec<f64> =
                to.iter().flat_map(|o| passes.get(&o.0).into_iter().flatten()).copied().filter(|&x| x > start && x <= t).collect();
            times.sort_by(f64::total_cmp);
            let mut bounds = vec![start];
            bounds.extend(&times);
            bounds.push(t);
            let longest = bounds.windows(2).map(|w| w[1] - w[0]).fold(0.0, f64::max);
            tally.waits[k][out] += 1;
            for (a, b) in tally.first[k][out].iter_mut().zip(first) {
                *a += b;
            }
            tally.secs[k][out] += t - start;
            tally.passes[k][out] += times.len() as f64;
            tally.longest[k][out] += longest;
            tally.a_gap[k][out] += usize::from(times.windows(2).any(|w| w[1] - w[0] >= gap.critical_gap));
            if out == 1 {
                let state = to
                    .iter()
                    .filter_map(|&o| m.stop_line(o))
                    .map(|s| {
                        if s.is_green(t) {
                            0
                        } else if s.is_amber(t) {
                            1
                        } else {
                            2
                        }
                    })
                    .min()
                    .unwrap_or(0);
                tally.lines[k][state] += 1;
                if now.get(&id) == Some(&lane) {
                    caught.insert(id, (lane, k, t));
                }
            }
        }
        let next_of = |v: &sim_core::micro::Vehicle| match v.route() {
            Route::Path(p) => p.get(v.leg() + 1).map(|&x| gr.lane(x).link),
            Route::Follow => None,
        };
        for (&id, &lane) in &named {
            let to = &yielding[&lane.0].1;
            let own_next = m.vehicle(id).and_then(next_of);
            let head = m
                .vehicles()
                .iter()
                .filter(|v| to.contains(&v.lane))
                .min_by(|a, b| (gr.lane_length(a.lane) - a.s).total_cmp(&(gr.lane_length(b.lane) - b.s)));
            let class = match head {
                None => 0,
                Some(v) if v.v >= STOOD => 1,
                Some(v) => {
                    let l = gr.lane(v.lane).link;
                    match next_of(v).map(|n| (n, turn(&gr, l, n))) {
                        Some((n, 2)) if m.crossing_walked(n, false) && own_next == Some(n) => 2,
                        Some((n, 2)) if m.crossing_walked(l, true) || m.crossing_walked(n, false) => 3,
                        Some((_, 2)) => 4,
                        Some((_, 1)) => 5,
                        _ => 6,
                    }
                }
            };
            waiting.entry(id).or_insert((lane, t, [0.0; 7])).2[class] += MICRO_STEP;
        }
        was = now;
    }
    println!(
        "{minutes} min; critical gap {:.2} s, turn headway {:.2} s; each left lane's green against those of the lanes it gives way to:",
        gap.critical_gap, gap.turn_headway
    );
    for w in &windows {
        println!("  {w}");
    }
    for (k, kn) in KINDS.iter().enumerate() {
        let row: Vec<String> = LINES.iter().enumerate().map(|(s, sn)| format!("{sn} {}", tally.left_by[k][s])).collect();
        println!("  {kn}: vehicles leaving a lane that gives way, by its line: {}", row.join(", "));
        for (e, en) in ENDS.iter().enumerate() {
            let n = tally.waits[k][e];
            if n == 0 {
                continue;
            }
            let c = n as f64;
            println!(
                "    {en}: {n} waits, {:.2} s each; {:.2} passes on the lanes given way to, {:.2} s the longest gap; {} with a gap between passes as long as the critical gap",
                tally.secs[k][e] / c,
                tally.passes[k][e] / c,
                tally.longest[k][e] / c,
                tally.a_gap[k][e]
            );
            let row: Vec<String> = FIRST.iter().enumerate().map(|(f, fname)| format!("{fname} {:.2}", tally.first[k][e][f] / c)).collect();
            println!("      seconds each by the first vehicle on the lanes given way to: {}", row.join(", "));
        }
        let row: Vec<String> = LINES.iter().enumerate().map(|(s, sn)| format!("{sn} {}", tally.lines[k][s])).collect();
        println!(
            "    where the green ran out: the lines given way to {}; the vehicle then stayed {:.2} s on the lane, over {} that left",
            row.join(", "),
            tally.after[k] / tally.after_n[k].max(1) as f64,
            tally.after_n[k]
        );
    }
    Ok(())
}
