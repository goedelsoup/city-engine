//! What holds micro's straight-on vehicles in their green on a link into a signal, against meso's,
//! in the starter city from empty at the busiest hour over `minutes` of game time (default 60): the
//! lens with walkers and meso alone held for the crossings it has in use, stepped as the link probe
//! steps them. Each micro step, each vehicle on a link from a gate to a signal or between signals
//! whose next leg goes straight on, while its line is green, is counted as moving, at or above 0.1
//! m/s, or standing: for a crossing over its own turn in use, the one over its link's end or over
//! the start of the link it goes to; else by the vehicle nearest its lane's end, as the head:
//! itself, with its way open; a standing right-turner held for a crossing over its turn; another
//! standing right-turner; a standing straight-on vehicle; or a moving one. Each lane's turns are
//! read from its successors, and those carrying both straight-on and right-turning vehicles
//! counted. Each tier's straight-on vehicles sent are counted, micro's as they cross on to the next
//! link and meso's from its log, and meso's seconds a green its straight-on movement is held for a
//! crossing. It prints, by the kind of link, each tier's straight-on vehicles sent a green, micro's
//! seconds each in each class, the lanes shared, and meso's seconds held. A probe; output is
//! evidence about the engine, never about cities.
//!
//!     cargo run --release -p game --example straight-hold-probe -- [minutes]

use std::collections::HashMap;

use game::{
    busiest_hour, meso_city, Game, MacroDefaults, MesoDefaults, MicroDefaults, PedestrianDefaults, StarterCity, LENS_MAX_SPEED, MICRO_STEP,
};
use sim_core::micro::{Route, Vehicle};
use sim_core::network::{LaneGraph, LinkId};

const STOOD: f64 = 0.1;
const KINDS: [&str; 2] = ["from a gate to a signal", "between signals"];
const WHY: [&str; 7] = [
    "moving",
    "standing for its own crossing",
    "head itself, way open",
    "head a right-turner held for walkers",
    "head another standing right-turner",
    "head a standing straight-on vehicle",
    "head moving",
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

/// The link a micro vehicle goes on to next, if it follows a path.
fn next_link(g: &LaneGraph, v: &Vehicle) -> Option<LinkId> {
    match v.route() {
        Route::Path(p) => p.get(v.leg() + 1).map(|&x| g.lane(x).link),
        Route::Follow => None,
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
    let gr = meso.graph().clone();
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
            } else {
                Some(usize::from(!edge(link.from)))
            }
        })
        .collect();
    // Each lane on such a link, by the turns its successors take: lanes, and those carrying both
    // straight-on and right-turning vehicles.
    let mut shared = [(0usize, 0usize); 2];
    for l in (0..n).filter(|&l| kind[l].is_some()) {
        for &lane in &gr.link(LinkId(l)).lanes {
            let turns: Vec<usize> = gr.successors(lane).iter().map(|&x| turn(&gr, LinkId(l), gr.lane(x).link)).collect();
            if turns.contains(&1) {
                let s = &mut shared[kind[l].unwrap()];
                s.0 += 1;
                s.1 += usize::from(turns.contains(&2));
            }
        }
    }
    // Each straight-on meso movement on such a link: its link, index, the link it goes to, line
    // and kind.
    let mut straight = Vec::new();
    for l in (0..n).filter(|&l| kind[l].is_some()) {
        for (mi, mv) in meso.movements(LinkId(l)).iter().enumerate() {
            if let Some(line) = mv.signal {
                if turn(&gr, LinkId(l), mv.to) == 1 {
                    straight.push((l, mi, mv.to, line, kind[l].unwrap()));
                }
            }
        }
    }
    let mut secs = [[0.0f64; 7]; 2];
    let (mut micro_sent, mut meso_sent, mut meso_held) = ([0.0f64; 2], [0.0; 2], [0.0; 2]);
    let mut greens = [0usize; 2];
    let mut was_green = vec![false; straight.len()];
    let mut was: HashMap<u64, LinkId> = HashMap::new();
    let end = minutes * 60.0 - 1e-9;
    while g.lens().time() < end || meso.time() < end {
        if g.lens().time() <= meso.time() + 1e-9 && g.lens().time() < end {
            g.frame(MICRO_STEP / LENS_MAX_SPEED);
            let m = g.lens().micro();
            let t = m.time();
            // Each lane's head: the vehicle nearest its end.
            let mut head: HashMap<usize, &Vehicle> = HashMap::new();
            for v in m.vehicles() {
                let h = head.entry(v.lane.0).or_insert(v);
                if v.s > h.s {
                    *h = v;
                }
            }
            let walked = |l: LinkId, to: LinkId| m.crossing_walked(l, true) || m.crossing_walked(to, false);
            let mut now = HashMap::new();
            for v in m.vehicles() {
                let l = gr.lane(v.lane).link;
                now.insert(v.id, l);
                if let Some(&from) = was.get(&v.id) {
                    if from != l {
                        if let Some(k) = kind[from.0] {
                            if turn(&gr, from, l) == 1 {
                                micro_sent[k] += 1.0;
                            }
                        }
                    }
                }
                let Some(k) = kind[l.0] else { continue };
                let Some(to) = next_link(&gr, v) else { continue };
                if turn(&gr, l, to) != 1 || !m.stop_line(v.lane).is_some_and(|s| s.is_green(t)) {
                    continue;
                }
                let why = if v.v >= STOOD {
                    0
                } else if walked(l, to) {
                    1
                } else {
                    let h = head[&v.lane.0];
                    let h_to = next_link(&gr, h);
                    let h_turn = h_to.map(|x| turn(&gr, l, x));
                    if h.id == v.id {
                        2
                    } else if h.v >= STOOD {
                        6
                    } else if h_turn == Some(2) && h_to.is_some_and(|x| walked(l, x)) {
                        3
                    } else if h_turn == Some(2) {
                        4
                    } else {
                        5
                    }
                };
                secs[k][why] += MICRO_STEP;
            }
            was = now;
            continue;
        }
        let m = g.lens().micro();
        for l in 0..n {
            for at_end in [false, true] {
                meso.set_crossing_in_use(LinkId(l), at_end, m.crossing_walked(LinkId(l), at_end));
            }
        }
        let now = meso.time();
        let before: Vec<f64> = straight.iter().map(|&(l, mi, ..)| meso.log().movement_sent[l].get(mi).copied().unwrap_or(0.0)).collect();
        let held: Vec<bool> =
            straight.iter().map(|&(l, _, to, ..)| meso.crossing_walked(LinkId(l), true) || meso.crossing_walked(to, false)).collect();
        meso.step();
        for (w, &(l, mi, _, line, k)) in straight.iter().enumerate() {
            let green = line.is_green(now);
            meso_sent[k] += meso.log().movement_sent[l][mi] - before[w];
            if green {
                if held[w] {
                    meso_held[k] += meso.dt();
                }
                if !was_green[w] {
                    greens[k] += 1;
                }
            }
            was_green[w] = green;
        }
    }
    println!("{minutes} min; straight-on vehicles on links into a signal while their line is green, micro's seconds each by what holds them, against meso:");
    for (k, kn) in KINDS.iter().enumerate() {
        let c = greens[k].max(1) as f64;
        println!(
            "  {kn}: {} greens; {} of {} lanes carrying straight-on vehicles also turn right; sent micro {:.0}, meso {:.1}; meso held for a crossing {:.2} s a green",
            greens[k],
            shared[k].1,
            shared[k].0,
            micro_sent[k],
            meso_sent[k],
            meso_held[k] / c
        );
        let row: Vec<String> = WHY.iter().zip(secs[k]).map(|(w, s)| format!("{w} {:.2}", s / micro_sent[k].max(1.0))).collect();
        println!("    micro's seconds each in the green: {}", row.join(", "));
    }
    Ok(())
}
