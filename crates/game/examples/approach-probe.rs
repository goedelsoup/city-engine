//! Where on a link into a signal each tier's vehicles spend their time, by the way they turn
//! next, in the starter city from empty at the busiest hour over `minutes` of game time (default
//! 60): the lens with walkers and meso alone held for the crossings it has in use, stepped as the
//! link probe steps them. The links from a gate to a signal and between signals are cut into
//! meso's 20 m cells, counted back from the line. Each step, micro's vehicles on such a link are
//! counted in the cell their distance to their lane's end falls in, standing below 0.1 m/s or
//! moving, by the turn their next leg makes; meso's vehicles bound for each movement are counted
//! in each of its cells. It prints, by the kind of link and the turn, each tier's seconds in each
//! cell for each vehicle it sends on by that turn. Meso's vehicles still reaching speed are bound
//! for no movement and are not counted. A probe; output is evidence about the engine, never
//! about cities.
//!
//!     cargo run --release -p game --example approach-probe -- [minutes]

use std::collections::HashMap;

use game::{
    busiest_hour, meso_city, Game, MacroDefaults, MesoDefaults, MicroDefaults, PedestrianDefaults, StarterCity, LENS_MAX_SPEED, MESO_STEP,
    MICRO_STEP,
};
use sim_core::micro::Route;
use sim_core::network::{LaneGraph, LinkId};

const STOOD: f64 = 0.1;
const CELL: f64 = 20.0;
const CELLS: usize = 10;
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

/// By link kind and turn: each tier's vehicles sent, micro's seconds standing and moving and
/// meso's seconds, by cell back from the line.
#[derive(Default)]
struct Tally {
    micro_sent: [[f64; 3]; 2],
    meso_sent: [[f64; 3]; 2],
    stood: [[[f64; CELLS]; 3]; 2],
    moving: [[[f64; CELLS]; 3]; 2],
    meso: [[[f64; CELLS]; 3]; 2],
    cells: [usize; 2],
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
    let turns: Vec<Vec<usize>> = (0..n).map(|l| meso.movements(LinkId(l)).iter().map(|mv| turn(&gr, LinkId(l), mv.to)).collect()).collect();
    let mut tally = Tally::default();
    for (l, k) in kind.iter().enumerate() {
        if let Some(k) = *k {
            tally.cells[k] = tally.cells[k].max(meso.densities(LinkId(l)).len());
        }
    }
    let mut sent: Vec<Vec<f64>> = turns.iter().map(|t| vec![0.0; t.len()]).collect();
    let mut on: HashMap<u64, LinkId> = HashMap::new();
    for minute in 1..=minutes as usize {
        let t = minute as f64 * 60.0;
        while g.lens().time() + 1e-9 < t || meso.time() + 1e-9 < t {
            if g.lens().time() + 1e-9 < t && g.lens().time() <= meso.time() + 1e-9 {
                g.frame(MICRO_STEP / LENS_MAX_SPEED);
                let m = g.lens().micro();
                let mg = m.graph();
                let mut next = HashMap::new();
                for v in m.vehicles() {
                    let l = mg.lane(v.lane).link;
                    next.insert(v.id, l);
                    if let Some(&from) = on.get(&v.id) {
                        if from != l {
                            if let Some(k) = kind[from.0] {
                                tally.micro_sent[k][turn(&gr, from, l)] += 1.0;
                            }
                        }
                    }
                    let Some(k) = kind[l.0] else { continue };
                    let Route::Path(path) = v.route() else { continue };
                    let Some(to) = path.get(v.leg() + 1).map(|&x| mg.lane(x).link) else { continue };
                    let r = turn(&gr, l, to);
                    let c = (((mg.lane_length(v.lane) - v.s).max(0.0) / CELL) as usize).min(CELLS - 1);
                    if v.v < STOOD {
                        tally.stood[k][r][c] += MICRO_STEP;
                    } else {
                        tally.moving[k][r][c] += MICRO_STEP;
                    }
                }
                on = next;
                continue;
            }
            let m = g.lens().micro();
            for l in 0..n {
                for at_end in [false, true] {
                    meso.set_crossing_in_use(LinkId(l), at_end, m.crossing_walked(LinkId(l), at_end));
                }
            }
            for (l, k) in kind.iter().enumerate() {
                let Some(k) = *k else { continue };
                let cells = meso.densities(LinkId(l)).len();
                for c in 0..cells {
                    for (mi, x) in meso.cell_vehicles(LinkId(l), c).iter().enumerate() {
                        tally.meso[k][turns[l][mi]][(cells - 1 - c).min(CELLS - 1)] += x * MESO_STEP;
                    }
                }
            }
            meso.step();
            for (l, k) in kind.iter().enumerate() {
                let Some(k) = *k else { continue };
                for (mi, s) in sent[l].iter_mut().enumerate() {
                    let now = meso.log().movement_sent[l][mi];
                    tally.meso_sent[k][turns[l][mi]] += now - *s;
                    *s = now;
                }
            }
        }
    }
    println!("{minutes} min; each tier's seconds in each {CELL} m cell back from the line for each vehicle it sends on by the turn:");
    for (k, kn) in KINDS.iter().enumerate() {
        let cells = tally.cells[k];
        for (r, rn) in TURNS.iter().enumerate() {
            let (ms, es) = (tally.micro_sent[k][r], tally.meso_sent[k][r]);
            if ms < 1.0 || es < 1.0 {
                continue;
            }
            let row = |x: &[f64; CELLS], d: f64| x[..cells].iter().map(|v| format!("{:.2}", v / d)).collect::<Vec<_>>().join(" ");
            let all = |x: &[f64; CELLS]| x.iter().sum::<f64>();
            println!(
                "  {kn}, {rn}: micro {ms:.0} sent, {:.2} s each; meso {es:.1} sent, {:.2} s each",
                (all(&tally.stood[k][r]) + all(&tally.moving[k][r])) / ms,
                all(&tally.meso[k][r]) / es
            );
            println!("    micro standing {}", row(&tally.stood[k][r], ms));
            println!("    micro moving   {}", row(&tally.moving[k][r], ms));
            println!("    meso           {}", row(&tally.meso[k][r], es));
        }
    }
    Ok(())
}
