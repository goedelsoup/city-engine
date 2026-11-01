//! What each tier has left on a movement's link bound for it when the movement's green ends, in
//! the starter city from empty at the busiest hour over `minutes` of game time (default 60): the
//! lens with walkers and meso alone held for the crossings it has in use, stepped as the link
//! probe steps them. For each signalled movement out of a link from a gate to a signal or between
//! signals, a green ends when its line, green or amber, turns red. Micro's vehicles then on the
//! link bound for the movement, their next leg on to the link it goes to, are each named by their
//! distance from their lane's end, within 20 m, 20 to 60 m, 60 to 100 m, or farther; and by what
//! they were doing: on a lane that does not lead on to it; moving, at or above 0.1 m/s; or standing
//! behind a vehicle bound elsewhere, behind one bound for the movement, or with none ahead on its
//! lane. Meso's are its vehicles on the link bound for the movement, and those in its last cell, as
//! meso steps over the green's end. It also prints the share of each green's seconds a crossing
//! held the movement, the one over its link's end or over the start of the link it goes to, on
//! greens micro ends with none left and with some. A probe; output is evidence about the engine,
//! never about cities.
//!
//!     cargo run --release -p game --example left-behind-probe -- [minutes]

use std::collections::HashMap;

use game::{
    busiest_hour, meso_city, Game, MacroDefaults, MesoDefaults, MicroDefaults, PedestrianDefaults, StarterCity, LENS_MAX_SPEED, MICRO_STEP,
};
use sim_core::micro::{MicroSim, Route};
use sim_core::network::{LaneGraph, LinkId};

const STOOD: f64 = 0.1;
const BINS: [f64; 3] = [20.0, 60.0, 100.0];
const BIN_NAMES: [&str; 4] = ["within 20 m", "20-60 m", "60-100 m", "farther"];
const DOING: [&str; 5] =
    ["off course", "moving", "standing behind one bound elsewhere", "standing behind one bound for it", "standing, none ahead"];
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

/// The link a micro vehicle goes on to next, if it follows a path.
fn next_link(g: &LaneGraph, v: &sim_core::micro::Vehicle) -> Option<LinkId> {
    match v.route() {
        Route::Path(p) => p.get(v.leg() + 1).map(|&x| g.lane(x).link),
        Route::Follow => None,
    }
}

/// By link kind and turn: greens ended, micro's left by distance and what they were doing, meso's
/// left on the link and in its last cell, and the seconds walkers held greens micro ended with none
/// left and with some, and those greens' seconds.
#[derive(Default)]
struct Tally {
    greens: [[usize; 3]; 2],
    micro: [[[[f64; 5]; 4]; 3]; 2],
    meso_greens: [[usize; 3]; 2],
    meso: [[f64; 3]; 2],
    meso_last: [[f64; 3]; 2],
    held: [[[f64; 2]; 3]; 2],
    open: [[[f64; 2]; 3]; 2],
    ended: [[[usize; 2]; 3]; 2],
}

/// Micro's vehicles on `from` bound for `to`, each by distance bin and what it was doing.
fn left_behind(m: &MicroSim, from: LinkId, to: LinkId) -> Vec<(usize, usize)> {
    let g = m.graph();
    let mut out = Vec::new();
    for v in m.vehicles() {
        if g.lane(v.lane).link != from || next_link(g, v) != Some(to) {
            continue;
        }
        let gap = g.lane_length(v.lane) - v.s;
        let bin = BINS.iter().position(|&b| gap <= b).unwrap_or(BINS.len());
        let doing = if !g.successors(v.lane).iter().any(|&x| g.lane(x).link == to) {
            0
        } else if v.v >= STOOD {
            1
        } else {
            let ahead = m.vehicles().iter().filter(|x| x.lane == v.lane && x.s > v.s).min_by(|a, b| a.s.total_cmp(&b.s));
            match ahead {
                Some(a) if next_link(g, a) == Some(to) => 3,
                Some(_) => 2,
                None => 4,
            }
        };
        out.push((bin, doing));
    }
    out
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
    let mut tally = Tally::default();
    let (mut micro_open, mut meso_open) = (vec![false; watched.len()], vec![false; watched.len()]);
    // Each movement's seconds open and held by walkers on its current green, on micro.
    let mut green = vec![(0.0, 0.0); watched.len()];
    let mut counts: HashMap<usize, f64> = HashMap::new();
    for minute in 1..=minutes as usize {
        let t = minute as f64 * 60.0;
        while g.lens().time() + 1e-9 < t || meso.time() + 1e-9 < t {
            if g.lens().time() + 1e-9 < t && g.lens().time() <= meso.time() + 1e-9 {
                g.frame(MICRO_STEP / LENS_MAX_SPEED);
                let m = g.lens().micro();
                let now = m.time();
                for (w, &(l, _, to, line, k, r)) in watched.iter().enumerate() {
                    let open = line.is_green(now) || line.is_amber(now);
                    if open {
                        green[w].0 += MICRO_STEP;
                        if m.crossing_walked(LinkId(l), true) || m.crossing_walked(to, false) {
                            green[w].1 += MICRO_STEP;
                        }
                    } else if micro_open[w] {
                        let left = left_behind(m, LinkId(l), to);
                        tally.greens[k][r] += 1;
                        for &(b, d) in &left {
                            tally.micro[k][r][b][d] += 1.0;
                        }
                        let some = usize::from(!left.is_empty());
                        tally.ended[k][r][some] += 1;
                        tally.open[k][r][some] += green[w].0;
                        tally.held[k][r][some] += green[w].1;
                        *counts.entry(left.len()).or_default() += f64::from(u8::from(r == 2 && k == 0));
                        green[w] = (0.0, 0.0);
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
            for (w, &(l, mi, _, line, k, r)) in watched.iter().enumerate() {
                let open = line.is_green(now) || line.is_amber(now);
                if meso_open[w] && !open {
                    let link = LinkId(l);
                    tally.meso_greens[k][r] += 1;
                    tally.meso[k][r] += meso.movement_vehicles(link)[mi];
                    tally.meso_last[k][r] += meso.cell_vehicles(link, meso.densities(link).len() - 1).get(mi).copied().unwrap_or(0.0);
                }
                meso_open[w] = open;
            }
            meso.step();
        }
    }
    println!("{minutes} min; vehicles on the link bound for the movement as its green ends, a green:");
    for (k, kn) in KINDS.iter().enumerate() {
        for (r, rn) in TURNS.iter().enumerate() {
            let (gm, ge) = (tally.greens[k][r], tally.meso_greens[k][r]);
            if gm == 0 || ge == 0 {
                continue;
            }
            let all: f64 = tally.micro[k][r].iter().flatten().sum();
            println!(
                "  {kn}, {rn}: {gm} greens; micro {:.3}, meso {:.3} and {:.3} in its last cell",
                all / gm as f64,
                tally.meso[k][r] / ge as f64,
                tally.meso_last[k][r] / ge as f64
            );
            for (b, bn) in BIN_NAMES.iter().enumerate() {
                let row: Vec<String> =
                    DOING.iter().enumerate().map(|(d, dn)| format!("{dn} {:.3}", tally.micro[k][r][b][d] / gm as f64)).collect();
                println!("    {bn}: {}", row.join(", "));
            }
            let share = |s: usize| tally.held[k][r][s] / tally.open[k][r][s].max(1e-9);
            println!(
                "    walkers held the green {:.3} of its seconds on the {} greens micro ended with none left, {:.3} on the {} with some",
                share(0),
                tally.ended[k][r][0],
                share(1),
                tally.ended[k][r][1]
            );
        }
    }
    let mut c: Vec<_> = counts.into_iter().filter(|x| x.1 > 0.0).collect();
    c.sort_by_key(|x| x.0);
    println!(
        "micro's right turns from a gate, greens by vehicles left: {}",
        c.iter().map(|(k, v)| format!("{k}: {v:.0}")).collect::<Vec<_>>().join(", ")
    );
    Ok(())
}
