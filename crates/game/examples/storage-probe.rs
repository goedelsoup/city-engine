//! How much each tier stores near a line as a movement's green starts, in the starter city from
//! empty at the busiest hour over `minutes` of game time (default 60): the lens with walkers and
//! meso alone held for the crossings it has in use, stepped as the link probe steps them. At each
//! green's start on a signalled movement out of a link from a gate to a signal or between
//! signals, micro's vehicles on the link bound for it, their next leg on to the link it goes to,
//! are counted by their distance to their lane's end, and with the vehicles of any way within
//! 20 m of the end of a lane leading on to it; meso's vehicles bound for it are counted by the
//! distance from its cells' downstream ends to the line, on its next step. It prints, by the kind
//! of link and the way the movement turns: each tier's bound vehicles by distance; the lanes
//! leading on to the movement on micro; and how full the last 20 m is as a share of jam density,
//! micro's over those lanes and meso's over the lanes of the movement's group. A probe; output is
//! evidence about the engine, never about cities.
//!
//!     cargo run --release -p game --example storage-probe -- [minutes]

use game::{
    busiest_hour, meso_city, Game, MacroDefaults, MesoDefaults, MicroDefaults, PedestrianDefaults, StarterCity, LENS_MAX_SPEED, MICRO_STEP,
};
use sim_core::micro::Route;
use sim_core::network::{LaneGraph, LaneId, LinkId};

const NEAR: f64 = 20.0;
const BINS: [&str; 5] = ["0–20 m", "20–40 m", "40–60 m", "60–100 m", "farther"];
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

/// The bin of a distance `d` m back from the line.
fn bin(d: f64) -> usize {
    match d {
        d if d < 20.0 => 0,
        d if d < 40.0 => 1,
        d if d < 60.0 => 2,
        d if d < 100.0 => 3,
        _ => 4,
    }
}

/// By link kind and turn: greens, each tier's bound vehicles by bin, micro's lanes leading on to
/// the movement, and each tier's last 20 m as a share of jam.
#[derive(Default)]
struct Tally {
    greens: [[usize; 3]; 2],
    meso_greens: [[usize; 3]; 2],
    micro: [[[f64; 5]; 3]; 2],
    meso: [[[f64; 5]; 3]; 2],
    lanes: [[f64; 3]; 2],
    micro_full: [[f64; 3]; 2],
    meso_full: [[f64; 3]; 2],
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
    let jam = meso.flow_density().jam();
    let edge = |j| {
        let q = gr.junction(j).position;
        q[0].min(q[1]) < city.grid.edge - 1e-6
            || q[0].max(q[1]) > city.grid.edge + (city.grid.columns.max(city.grid.rows) - 1) as f64 * city.grid.block + 1e-6
    };
    let mg = g.lens().micro().graph().clone();
    // Each signalled movement out of a link from a gate or between signals: its link, index, the
    // link it goes to, its line, kind, turn, and micro's lanes leading on to it.
    let mut watched = Vec::new();
    for l in 0..n {
        let link = gr.link(LinkId(l));
        if edge(link.to) {
            continue;
        }
        let k = usize::from(!edge(link.from));
        for (mi, mv) in meso.movements(LinkId(l)).iter().enumerate() {
            if let Some(line) = mv.signal {
                let lanes: Vec<LaneId> = (0..mg.lane_count())
                    .map(LaneId)
                    .filter(|&x| mg.lane(x).link == LinkId(l) && mg.successors(x).iter().any(|&y| mg.lane(y).link == mv.to))
                    .collect();
                watched.push((l, mi, mv.to, line, k, turn(&gr, LinkId(l), mv.to), lanes));
            }
        }
    }
    let mut tally = Tally::default();
    let mut was_green: Vec<Option<bool>> = vec![None; watched.len()];
    let mut pending = vec![false; watched.len()];
    for minute in 1..=minutes as usize {
        let t = minute as f64 * 60.0;
        while g.lens().time() + 1e-9 < t || meso.time() + 1e-9 < t {
            if g.lens().time() + 1e-9 < t && g.lens().time() <= meso.time() + 1e-9 {
                g.frame(MICRO_STEP / LENS_MAX_SPEED);
                let m = g.lens().micro();
                let now = m.time();
                for (w, (l, _, to, line, k, r, lanes)) in watched.iter().enumerate() {
                    let green = line.is_green(now);
                    if was_green[w] == Some(false) && green {
                        let (k, r) = (*k, *r);
                        tally.greens[k][r] += 1;
                        tally.lanes[k][r] += lanes.len() as f64;
                        let mut near = 0.0;
                        for v in m.vehicles() {
                            if mg.lane(v.lane).link != LinkId(*l) {
                                continue;
                            }
                            let d = mg.lane_length(v.lane) - v.s;
                            if d < NEAR && lanes.contains(&v.lane) {
                                near += 1.0;
                            }
                            let bound = match v.route() {
                                Route::Path(p) => p.get(v.leg() + 1).is_some_and(|&x| mg.lane(x).link == *to),
                                Route::Follow => false,
                            };
                            if bound {
                                tally.micro[k][r][bin(d)] += 1.0;
                            }
                        }
                        tally.micro_full[k][r] += near / (lanes.len() as f64 * NEAR * jam);
                        pending[w] = true;
                    }
                    was_green[w] = Some(green);
                }
                continue;
            }
            let m = g.lens().micro();
            for l in 0..n {
                for at_end in [false, true] {
                    meso.set_crossing_in_use(LinkId(l), at_end, m.crossing_walked(LinkId(l), at_end));
                }
            }
            for (w, (l, mi, _, _, k, r, _)) in watched.iter().enumerate() {
                if !pending[w] {
                    continue;
                }
                pending[w] = false;
                let (link, k, r) = (LinkId(*l), *k, *r);
                let cells = meso.densities(link).len();
                let len = meso.cell_length(link);
                tally.meso_greens[k][r] += 1;
                for c in 0..cells {
                    let d = (cells - 1 - c) as f64 * len;
                    tally.meso[k][r][bin(d + 1e-6)] += meso.cell_vehicles(link, c).get(*mi).copied().unwrap_or(0.0);
                }
                tally.meso_full[k][r] += meso.last_group_density(link, *mi) / jam;
            }
            meso.step();
        }
    }
    println!("{minutes} min; at a green's start, bound vehicles by distance back from the line, and the last {NEAR} m as a share of jam ({:.2} m a vehicle):", 1.0 / jam);
    for (k, kn) in KINDS.iter().enumerate() {
        for (r, rn) in TURNS.iter().enumerate() {
            let (c, e) = (tally.greens[k][r] as f64, tally.meso_greens[k][r] as f64);
            if c < 1.0 || e < 1.0 {
                continue;
            }
            let row = |x: &[f64; 5], d: f64| BINS.iter().zip(x).map(|(b, v)| format!("{b} {:.2}", v / d)).collect::<Vec<_>>().join(", ");
            println!(
                "  {kn}, {rn}: {c:.0} greens; micro's {:.2} lanes {:.2} full, meso's group {:.2} full",
                tally.lanes[k][r] / c,
                tally.micro_full[k][r] / c,
                tally.meso_full[k][r] / e
            );
            println!("    micro {:.2}: {}", tally.micro[k][r].iter().sum::<f64>() / c, row(&tally.micro[k][r], c));
            println!("    meso  {:.2}: {}", tally.meso[k][r].iter().sum::<f64>() / e, row(&tally.meso[k][r], e));
        }
    }
    Ok(())
}
