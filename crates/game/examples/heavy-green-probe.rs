//! What the greens that leave many vehicles on a movement's link have about them, in the starter
//! city from empty at the busiest hour over `minutes` of game time (default 60): the lens with
//! walkers and meso alone held for the crossings it has in use, stepped as the link probe steps
//! them. For each signalled movement out of a link from a gate to a signal or between signals, a
//! green ends when its line, green or amber, turns red, and is named by micro's vehicles then on
//! the link bound for the movement, their next leg on to the link it goes to: none, one to four, or
//! five or more, the bands the left-behind probe reported. For each band, by the kind of link and
//! the way the movement turns, it prints the greens; micro's vehicles left as the green before
//! ended; those it sent on by the movement from that end to this one; the share of the green's
//! seconds a crossing held the movement, the one over its link's end or over the start of the link
//! it goes to; the seconds of the green, not so held, that micro's vehicle nearest the end bound for
//! the movement stood within 10 m of the end of a lane leading on to it with none ahead of it; the
//! vehicles on the link it goes to a kilometre of its lanes, over the green's seconds; and meso's
//! vehicles left on the link bound for the movement as it steps over the same green's end. For the
//! right turns it also prints the greens of five or more by link and by ten minutes. A probe;
//! output is evidence about the engine, never about cities.
//!
//!     cargo run --release -p game --example heavy-green-probe -- [minutes]

use std::collections::{BTreeMap, HashMap};

use game::{
    busiest_hour, meso_city, Game, MacroDefaults, MesoDefaults, MicroDefaults, PedestrianDefaults, StarterCity, LENS_MAX_SPEED, MICRO_STEP,
};
use sim_core::micro::Route;
use sim_core::network::{LaneGraph, LinkId};

const STOOD: f64 = 0.1;
const NEAR: f64 = 10.0;
const BANDS: [&str; 3] = ["none left", "one to four left", "five or more left"];
const KINDS: [&str; 2] = ["from a gate to a signal", "between signals"];
const TURNS: [&str; 3] = ["left", "straight on", "right"];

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

fn band(left: usize) -> usize {
    match left {
        0 => 0,
        1..=4 => 1,
        _ => 2,
    }
}

/// One movement's current green on micro, and the green that ended before it.
#[derive(Default, Clone)]
struct Green {
    open: f64,
    held: f64,
    stood: f64,
    density: f64,
    sent: usize,
    left_before: usize,
}

/// One green as it ended on micro: its movement, band, time, and what it had about it.
struct Ended {
    w: usize,
    band: usize,
    at: f64,
    green: Green,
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
    let n = meso.graph().link_count();
    let gr = meso.graph().clone();
    let edge = |j| {
        let q = gr.junction(j).position;
        q[0].min(q[1]) < city.grid.edge - 1e-6
            || q[0].max(q[1]) > city.grid.edge + (city.grid.columns.max(city.grid.rows) - 1) as f64 * city.grid.block + 1e-6
    };
    // Each signalled movement out of a link from a gate or between signals: its link, index, the
    // link it goes to, its line, kind and turn.
    let mut watched = Vec::new();
    for l in 0..n {
        let link = gr.link(LinkId(l));
        if edge(link.to) {
            continue;
        }
        let k = usize::from(!edge(link.from));
        for (mi, mv) in meso.movements(LinkId(l)).iter().enumerate() {
            if let Some(line) = mv.signal {
                watched.push((l, mi, mv.to, line, k, turn(&gr, LinkId(l), mv.to)));
            }
        }
    }
    let by_pair: HashMap<(usize, usize), usize> = watched.iter().enumerate().map(|(w, x)| ((x.0, x.2 .0), w)).collect();
    let lane_km: Vec<f64> = (0..n).map(|l| gr.link(LinkId(l)).lanes.len() as f64 * gr.link(LinkId(l)).length / 1000.0).collect();
    let mut green = vec![Green::default(); watched.len()];
    let mut ended: Vec<Ended> = Vec::new();
    let mut meso_left: Vec<Vec<f64>> = vec![Vec::new(); watched.len()];
    let (mut micro_open, mut meso_open) = (vec![false; watched.len()], vec![false; watched.len()]);
    let mut was: HashMap<u64, LinkId> = HashMap::new();
    for minute in 1..=minutes as usize {
        let t = minute as f64 * 60.0;
        while g.lens().time() + 1e-9 < t || meso.time() + 1e-9 < t {
            if g.lens().time() + 1e-9 < t && g.lens().time() <= meso.time() + 1e-9 {
                g.frame(MICRO_STEP / LENS_MAX_SPEED);
                let m = g.lens().micro();
                let mg = m.graph();
                let now = m.time();
                // Each movement's vehicles on its link bound for it, and its head: the one nearest
                // its lane's end, with that distance and whether it stands, at the front of a lane
                // leading on to the link it goes to.
                let mut bound = vec![0usize; watched.len()];
                let mut head: Vec<Option<(f64, bool)>> = vec![None; watched.len()];
                let mut on_link = vec![0usize; n];
                let mut front: HashMap<usize, (f64, u64)> = HashMap::new();
                for v in m.vehicles() {
                    on_link[mg.lane(v.lane).link.0] += 1;
                    let f = front.entry(v.lane.0).or_insert((v.s, v.id));
                    if v.s > f.0 {
                        *f = (v.s, v.id);
                    }
                }
                let mut now_on = HashMap::new();
                for v in m.vehicles() {
                    let l = mg.lane(v.lane).link;
                    now_on.insert(v.id, l);
                    if let Some(&from) = was.get(&v.id) {
                        if from != l {
                            if let Some(&w) = by_pair.get(&(from.0, l.0)) {
                                green[w].sent += 1;
                            }
                        }
                    }
                    let to = match v.route() {
                        Route::Path(p) => p.get(v.leg() + 1).map(|&x| mg.lane(x).link),
                        Route::Follow => None,
                    };
                    let Some(&w) = to.and_then(|to| by_pair.get(&(l.0, to.0))) else { continue };
                    bound[w] += 1;
                    let gap = mg.lane_length(v.lane) - v.s;
                    if head[w].is_none_or(|h| gap < h.0) {
                        let leads = mg.successors(v.lane).iter().any(|&x| Some(mg.lane(x).link) == to);
                        let first = front[&v.lane.0].1 == v.id;
                        head[w] = Some((gap, leads && first && v.v < STOOD));
                    }
                }
                was = now_on;
                for (w, &(l, _, to, line, ..)) in watched.iter().enumerate() {
                    let open = line.is_green(now) || line.is_amber(now);
                    if open {
                        let gw = &mut green[w];
                        gw.open += MICRO_STEP;
                        gw.density += MICRO_STEP * on_link[to.0] as f64 / lane_km[to.0];
                        if m.crossing_walked(LinkId(l), true) || m.crossing_walked(to, false) {
                            gw.held += MICRO_STEP;
                        } else if head[w].is_some_and(|h| h.1 && h.0 <= NEAR) {
                            gw.stood += MICRO_STEP;
                        }
                    } else if micro_open[w] {
                        ended.push(Ended { w, band: band(bound[w]), at: now, green: green[w].clone() });
                        green[w] = Green { left_before: bound[w], ..Green::default() };
                    }
                    micro_open[w] = open;
                }
                continue;
            }
            let m = g.lens().micro();
            for l in 0..n {
                for at_end in [false, true] {
                    meso.set_crossing_in_use(LinkId(l), at_end, m.crossing_walked(LinkId(l), at_end));
                }
            }
            let now = meso.time();
            for (w, &(l, mi, _, line, ..)) in watched.iter().enumerate() {
                let open = line.is_green(now) || line.is_amber(now);
                if meso_open[w] && !open {
                    meso_left[w].push(meso.movement_vehicles(LinkId(l))[mi]);
                }
                meso_open[w] = open;
            }
            meso.step();
        }
    }
    // By kind, turn and band: greens, and sums of left before, sent, open, held, stood, density,
    // and meso's left with the greens it has.
    let mut sums = [[[[0.0; 9]; 3]; 3]; 2];
    let mut seen = vec![0usize; watched.len()];
    let mut heavy_links: [BTreeMap<usize, usize>; 2] = Default::default();
    let mut heavy_times: [BTreeMap<usize, usize>; 2] = Default::default();
    for e in &ended {
        let (l, _, _, _, k, r) = watched[e.w];
        let i = seen[e.w];
        seen[e.w] += 1;
        let x = &mut sums[k][r][e.band];
        let gr = &e.green;
        for (j, v) in [1.0, gr.left_before as f64, gr.sent as f64, gr.open, gr.held, gr.stood, gr.density].into_iter().enumerate() {
            x[j] += v;
        }
        if let Some(&ml) = meso_left[e.w].get(i) {
            x[7] += ml;
            x[8] += 1.0;
        }
        if r == 2 && e.band == 2 {
            *heavy_links[k].entry(l).or_default() += 1;
            *heavy_times[k].entry((e.at / 600.0) as usize).or_default() += 1;
        }
    }
    println!("{minutes} min; each movement's greens by micro's vehicles left on the link bound for it as they end:");
    for (k, kn) in KINDS.iter().enumerate() {
        for (r, rn) in TURNS.iter().enumerate() {
            println!("  {kn}, {rn}:");
            for (b, bn) in BANDS.iter().enumerate() {
                let x = sums[k][r][b];
                if x[0] < 1.0 {
                    continue;
                }
                println!(
                    "    {bn}: {:.0} greens; {:.2} left as the green before ended, {:.2} sent, walkers held {:.3} of it, head stood open {:.2} s, {:.1} veh/km a lane on the next link; meso left {:.2}",
                    x[0],
                    x[1] / x[0],
                    x[2] / x[0],
                    x[4] / x[3],
                    x[5] / x[0],
                    x[6] / x[3],
                    x[7] / x[8].max(1.0)
                );
            }
        }
        let links: Vec<String> = heavy_links[k].iter().map(|(l, c)| format!("{l}: {c}")).collect();
        let times: Vec<String> = heavy_times[k].iter().map(|(t, c)| format!("{}-{} min: {c}", t * 10, t * 10 + 10)).collect();
        let all = watched.iter().filter(|x| x.4 == k && x.5 == 2).count();
        println!("  {kn}, right turns of five or more by link, of {all}: {}", links.join(", "));
        println!("  {kn}, right turns of five or more by ten minutes: {}", times.join(", "));
    }
    Ok(())
}
