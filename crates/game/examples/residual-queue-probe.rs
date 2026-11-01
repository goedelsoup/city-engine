//! What is left of a movement's queue when its green ends, on micro and on meso, in the starter
//! city from empty at the busiest hour over `minutes` of game time (default 60): the lens with
//! walkers and meso alone held for the crossings it has in use, stepped as the link probe steps
//! them. At each green's start and end on a movement out of a link from a gate to a signal or
//! between signals, micro's vehicles on the link bound for it, their next leg on to the link it
//! goes to, are read on the lens's step the line changes, all of them and those standing, and
//! meso's on the link and in its last cell bound for it as meso steps over the change. It prints,
//! by the kind of link and the way the movement turns, the greens, the share of them that end
//! with a vehicle bound for the movement standing on micro, and each tier's vehicles bound for
//! it at a green's start and at its end. A probe; output is evidence about the engine, never
//! about cities.
//!
//!     cargo run --release -p game --example residual-queue-probe -- [minutes]

use game::{
    busiest_hour, meso_city, Game, MacroDefaults, MesoDefaults, MicroDefaults, PedestrianDefaults, StarterCity, LENS_MAX_SPEED, MICRO_STEP,
};
use sim_core::micro::{MicroSim, Route};
use sim_core::network::{LaneGraph, LinkId};

const STANDING: f64 = 0.1;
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

/// Micro's vehicles on `from` bound for `to`: all, and those standing.
fn bound(m: &MicroSim, from: LinkId, to: LinkId) -> (usize, usize) {
    let g = m.graph();
    let on: Vec<_> = m
        .vehicles()
        .iter()
        .filter(|v| {
            g.lane(v.lane).link == from
                && match v.route() {
                    Route::Path(p) => p.get(v.leg() + 1).is_some_and(|&n| g.lane(n).link == to),
                    Route::Follow => false,
                }
        })
        .collect();
    (on.len(), on.iter().filter(|v| v.v < STANDING).count())
}

/// By link kind and turn, and at a green's start (0) or end (1): changes, micro's vehicles bound
/// and standing, micro's changes with one standing, and meso's changes, vehicles bound and in its
/// last cell.
#[derive(Default)]
struct Tally {
    n: [[[usize; 2]; 3]; 2],
    micro: [[[f64; 2]; 3]; 2],
    stood: [[[f64; 2]; 3]; 2],
    any: [[[usize; 2]; 3]; 2],
    meso_n: [[[usize; 2]; 3]; 2],
    meso: [[[f64; 2]; 3]; 2],
    last: [[[f64; 2]; 3]; 2],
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
    // Each signalled movement out of a link from a gate or between signals: its link, index,
    // kind and turn.
    let mut watched = Vec::new();
    for l in 0..n {
        let link = gr.link(LinkId(l));
        if edge(link.to) {
            continue;
        }
        let k = usize::from(!edge(link.from));
        for (mi, mv) in meso.movements(LinkId(l)).iter().enumerate() {
            if mv.signal.is_some() {
                watched.push((l, mi, k, turn(&gr, LinkId(l), mv.to)));
            }
        }
    }
    let mut tally = Tally::default();
    let mut micro_green: Vec<Option<bool>> = vec![None; watched.len()];
    let mut meso_green: Vec<Option<bool>> = vec![None; watched.len()];
    for minute in 1..=minutes as usize {
        let t = minute as f64 * 60.0;
        while g.lens().time() + 1e-9 < t || meso.time() + 1e-9 < t {
            if g.lens().time() + 1e-9 < t && g.lens().time() <= meso.time() + 1e-9 {
                g.frame(MICRO_STEP / LENS_MAX_SPEED);
                let m = g.lens().micro();
                for (w, &(l, mi, k, r)) in watched.iter().enumerate() {
                    let mv = &meso.movements(LinkId(l))[mi];
                    let green = mv.signal.as_ref().is_some_and(|s| s.is_green(m.time()));
                    if let Some(was) = micro_green[w] {
                        if was != green {
                            let e = usize::from(was);
                            let (all, stood) = bound(m, LinkId(l), mv.to);
                            tally.n[k][r][e] += 1;
                            tally.micro[k][r][e] += all as f64;
                            tally.stood[k][r][e] += stood as f64;
                            tally.any[k][r][e] += usize::from(stood > 0);
                        }
                    }
                    micro_green[w] = Some(green);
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
            for (w, &(l, mi, k, r)) in watched.iter().enumerate() {
                let link = LinkId(l);
                let green = meso.movements(link)[mi].signal.as_ref().is_some_and(|s| s.is_green(now));
                if let Some(was) = meso_green[w] {
                    if was != green {
                        let e = usize::from(was);
                        let last = meso.cell_vehicles(link, meso.densities(link).len() - 1);
                        tally.meso_n[k][r][e] += 1;
                        tally.meso[k][r][e] += meso.movement_vehicles(link)[mi];
                        tally.last[k][r][e] += last[mi];
                    }
                }
                meso_green[w] = Some(green);
            }
            meso.step();
        }
    }
    println!("{minutes} min; each tier's vehicles on the link bound for a movement as its green starts and ends:");
    for (k, kn) in KINDS.iter().enumerate() {
        for (r, rn) in TURNS.iter().enumerate() {
            let ends = tally.n[k][r][1];
            if ends == 0 {
                continue;
            }
            let at = |e: usize| {
                let (c, mc) = (tally.n[k][r][e].max(1) as f64, tally.meso_n[k][r][e].max(1) as f64);
                format!(
                    "micro {:.2}, {:.2} standing, meso {:.2}, {:.2} in its last cell",
                    tally.micro[k][r][e] / c,
                    tally.stood[k][r][e] / c,
                    tally.meso[k][r][e] / mc,
                    tally.last[k][r][e] / mc
                )
            };
            println!(
                "  {kn}, {rn}: {ends} greens, {:.3} ending with one standing on micro; at the start {}; at the end {}",
                tally.any[k][r][1] as f64 / ends as f64,
                at(0),
                at(1)
            );
        }
    }
    Ok(())
}
