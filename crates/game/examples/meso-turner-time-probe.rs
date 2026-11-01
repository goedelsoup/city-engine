//! Where meso's vehicles spend their time on the links into a signal, by the movement they are
//! bound for, in the starter city from empty at the busiest hour over `minutes` of game time
//! (default 60): meso alone held for the crossings the lens with walkers has in use, stepped as
//! the link probe steps them. Each step, the vehicles on a link from a gate to a signal or
//! between signals bound for each movement are counted in its last cell or in the cells before
//! it, and by the movement's state: its line not green; green while a crossing holds it, the one
//! over its link's end or over the start of the link it goes to; or open. It prints each, by the
//! kind of link and the way the movement turns, in seconds for each vehicle the movement sends
//! on, with the cells the links have. Vehicles still reaching speed are bound for no movement and
//! are not counted. A probe; output is evidence about the engine, never about cities.
//!
//!     cargo run --release -p game --example meso-turner-time-probe -- [minutes]

use game::{
    busiest_hour, meso_city, Game, MacroDefaults, MesoDefaults, MicroDefaults, PedestrianDefaults, StarterCity, LENS_MAX_SPEED, MESO_STEP,
    MICRO_STEP,
};
use sim_core::network::{LaneGraph, LinkId};

const KINDS: [&str; 2] = ["from a gate to a signal", "between signals"];
const TURNS: [&str; 3] = ["left", "straight on", "right"];
const WHY: [&str; 3] = ["line not green", "held for walkers", "open"];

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
    // By kind, turn, state, and whether in the last cell: vehicle-seconds.
    let mut secs = [[[[0.0; 2]; 3]; 3]; 2];
    let mut cells = [Vec::new(), Vec::new()];
    for (l, k) in kind.iter().enumerate() {
        if let Some(k) = *k {
            cells[k].push(meso.densities(LinkId(l)).len());
        }
    }
    for minute in 1..=minutes as usize {
        let t = minute as f64 * 60.0;
        while g.lens().time() + 1e-9 < t || meso.time() + 1e-9 < t {
            if g.lens().time() + 1e-9 < t && g.lens().time() <= meso.time() + 1e-9 {
                g.frame(MICRO_STEP / LENS_MAX_SPEED);
                continue;
            }
            let m = g.lens().micro();
            for l in 0..n {
                for at_end in [false, true] {
                    meso.set_crossing_in_use(LinkId(l), at_end, m.crossing_walked(LinkId(l), at_end));
                }
            }
            let now = meso.time();
            for (l, k) in kind.iter().enumerate() {
                let Some(k) = *k else { continue };
                let link = LinkId(l);
                let all = meso.movement_vehicles(link);
                let last = meso.cell_vehicles(link, meso.densities(link).len() - 1);
                for (mi, mv) in meso.movements(link).iter().enumerate() {
                    let Some(line) = mv.signal else { continue };
                    let why = if !line.is_green(now) {
                        0
                    } else if meso.crossing_walked(link, true) || meso.crossing_walked(mv.to, false) {
                        1
                    } else {
                        2
                    };
                    let r = turn(&gr, link, mv.to);
                    secs[k][r][why][1] += last[mi] * MESO_STEP;
                    secs[k][r][why][0] += (all[mi] - last[mi]) * MESO_STEP;
                }
            }
            meso.step();
        }
    }
    println!("{minutes} min; meso's seconds on the links into a signal for each vehicle sent on by each turn, in the cells before the last and in the last:");
    for (k, kn) in KINDS.iter().enumerate() {
        let (lo, hi) = (cells[k].iter().min().unwrap_or(&0), cells[k].iter().max().unwrap_or(&0));
        println!("  {kn}, {lo} to {hi} cells a link:");
        for (r, rn) in TURNS.iter().enumerate() {
            let sent: f64 = (0..n)
                .filter(|&l| kind[l] == Some(k))
                .map(|l| {
                    let ms = meso.movements(LinkId(l));
                    ms.iter()
                        .zip(&meso.log().movement_sent[l])
                        .filter(|(mv, _)| turn(&gr, LinkId(l), mv.to) == r)
                        .map(|(_, x)| x)
                        .sum::<f64>()
                })
                .sum();
            if sent < 1.0 {
                continue;
            }
            let all: f64 = secs[k][r].iter().flatten().sum();
            let row: Vec<String> = WHY
                .iter()
                .enumerate()
                .map(|(w, wn)| format!("{wn} {:.2} and {:.2}", secs[k][r][w][0] / sent, secs[k][r][w][1] / sent))
                .collect();
            println!("    {rn}: {sent:.1} sent, {:.2} s each: {}", all / sent, row.join(", "));
        }
    }
    Ok(())
}
