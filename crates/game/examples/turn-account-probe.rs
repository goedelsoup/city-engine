//! Where each tier's vehicles turning over the end of a link into a signal come from and go, in the
//! starter city from empty at the busiest hour over `minutes` of game time (default 60): the lens
//! with walkers and meso alone held for the crossings it has in use, stepped as the link probe
//! steps them. On each link from a gate to a signal or between signals, micro's vehicles are
//! counted as they come on to it, by the way their next leg turns over its end, and as they leave
//! it by that turn, and those on it at the end are counted by it; vehicles following no path are
//! counted apart. Meso's vehicles coming on to a link between signals are the vehicles its
//! movements into the link have sent, and on to a link from a gate those it has sent and holds at
//! the end; they are split by the link's turning shares. Its vehicles sent are its movements', and
//! those held at the end its movements' and those reaching speed, split by the shares. It prints,
//! by the kind of link and the turn, each tier's vehicles come on, its share of those on the link,
//! sent and held at the end, and micro's sent by the turn planned and the turn taken. A probe;
//! output is evidence about the engine, never about cities.
//!
//!     cargo run --release -p game --example turn-account-probe -- [minutes]

use std::collections::HashMap;

use game::{
    busiest_hour, meso_city, Game, MacroDefaults, MesoDefaults, MicroDefaults, PedestrianDefaults, StarterCity, LENS_MAX_SPEED, MICRO_STEP,
};
use sim_core::micro::Route;
use sim_core::network::{LaneGraph, LinkId};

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

/// By link kind and turn, for one tier: vehicles come on, sent and held at the end.
#[derive(Default, Clone, Copy)]
struct Row {
    came: f64,
    sent: f64,
    held: f64,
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
    let mut micro = [[Row::default(); 3]; 2];
    let mut pathless = [0.0; 2];
    // By link kind, micro's vehicles leaving by the turn planned as they came on and the turn
    // they took.
    let mut took = [[[0.0f64; 3]; 3]; 2];
    // Each micro vehicle's link and the turn its next leg takes over that link's end.
    let mut was: HashMap<u64, (LinkId, Option<usize>)> = HashMap::new();
    let end = minutes * 60.0 - 1e-9;
    while g.lens().time() < end || meso.time() < end {
        if g.lens().time() <= meso.time() + 1e-9 && g.lens().time() < end {
            g.frame(MICRO_STEP / LENS_MAX_SPEED);
            let m = g.lens().micro();
            let mut now = HashMap::new();
            for v in m.vehicles() {
                let l = gr.lane(v.lane).link;
                let before = was.get(&v.id).copied();
                if let Some((from, Some(r))) = before {
                    if from != l {
                        if let Some(k) = kind[from.0] {
                            micro[k][r].sent += 1.0;
                            took[k][r][turn(&gr, from, l)] += 1.0;
                        }
                    }
                }
                let r = match before {
                    Some((from, r)) if from == l => r,
                    _ => {
                        let r = match v.route() {
                            Route::Path(p) => p.get(v.leg() + 1).map(|&x| turn(&gr, l, gr.lane(x).link)),
                            Route::Follow => None,
                        };
                        if let Some(k) = kind[l.0] {
                            match r {
                                Some(r) => micro[k][r].came += 1.0,
                                None => pathless[k] += 1.0,
                            }
                        }
                        r
                    }
                };
                now.insert(v.id, (l, r));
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
        meso.step();
    }
    for (l, r) in was.values() {
        if let (Some(k), Some(r)) = (kind[l.0], r) {
            micro[k][*r].held += 1.0;
        }
    }
    // Meso: what each link's movements have sent into each link, and each link's account.
    let mut into = vec![0.0; n];
    for l in 0..n {
        for (mi, mv) in meso.movements(LinkId(l)).iter().enumerate() {
            into[mv.to.0] += meso.log().movement_sent[l].get(mi).copied().unwrap_or(0.0);
        }
    }
    let mut meso_rows = [[Row::default(); 3]; 2];
    let mut shares = [[0.0; 3]; 2];
    for l in 0..n {
        let Some(k) = kind[l] else { continue };
        let mvs = meso.movements(LinkId(l));
        let turns = meso.turns(LinkId(l));
        let held = meso.movement_vehicles(LinkId(l));
        let starting = meso.starting(LinkId(l));
        let sent: f64 = meso.log().movement_sent[l].iter().sum();
        let came = if k == 1 { into[l] } else { sent + held.iter().sum::<f64>() + starting };
        for (mi, mv) in mvs.iter().enumerate() {
            let r = turn(&gr, LinkId(l), mv.to);
            let row = &mut meso_rows[k][r];
            let share = turns.get(mi).copied().unwrap_or(0.0);
            row.came += came * share;
            row.sent += meso.log().movement_sent[l][mi];
            row.held += held[mi] + starting * share;
            shares[k][r] += came * share;
        }
    }
    println!("{minutes} min; vehicles turning over the end of a link into a signal, each tier's come on, share, sent and held at the end:");
    for (k, kn) in KINDS.iter().enumerate() {
        let (mt, et): (f64, f64) = ((0..3).map(|r| micro[k][r].came).sum(), (0..3).map(|r| shares[k][r]).sum());
        println!("  {kn}: come on micro {mt:.0}, meso {et:.1}; micro following no path {:.0}", pathless[k]);
        for (r, rn) in TURNS.iter().enumerate() {
            let (a, b) = (micro[k][r], meso_rows[k][r]);
            println!(
                "    {rn}: come on micro {:.0} ({:.3}), meso {:.1} ({:.3}); sent micro {:.0}, meso {:.1}; held at the end micro {:.0}, meso {:.1}",
                a.came,
                a.came / mt.max(1.0),
                b.came,
                b.came / et.max(1.0),
                a.sent,
                b.sent,
                a.held,
                b.held
            );
        }
        let row: Vec<String> =
            TURNS.iter().enumerate().map(|(r, rn)| format!("{rn} {:.0}", (0..3).map(|q| took[k][q][r]).sum::<f64>())).collect();
        println!("    micro sent by the turn taken: {}", row.join(", "));
        for (q, qn) in TURNS.iter().enumerate() {
            let row: Vec<String> = TURNS.iter().enumerate().map(|(r, rn)| format!("{rn} {:.0}", took[k][q][r])).collect();
            println!("    micro planned {qn}, took: {}", row.join(", "));
        }
    }
    Ok(())
}
