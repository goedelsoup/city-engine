//! Whether meso's movements send its vehicles in its turning shares, in the starter city from empty
//! at the busiest hour over `minutes` of game time (default 60): the lens with walkers and meso
//! alone held for the crossings it has in use, stepped as the link probe steps them. For each link
//! from a gate to a signal or between signals, meso's vehicles bound for each movement, those it
//! sent and those left in the link's cells for it at the end, are set against their sum over the
//! link's movements in the link's shares, by the way the movement turns; and its vehicles sent and
//! bound on to links between signals against what the shares give. Beside them, each tier's
//! vehicles entered at the gates and come on to links from a gate: meso's from its log and its
//! sends, micro's from its log and as they come on. A probe; output is evidence about the engine,
//! never about cities.
//!
//!     cargo run --release -p game --example meso-share-probe -- [minutes]

use std::collections::HashMap;

use game::{
    busiest_hour, meso_city, Game, MacroDefaults, MesoDefaults, MicroDefaults, PedestrianDefaults, StarterCity, LENS_MAX_SPEED, MICRO_STEP,
};
use sim_core::network::{LaneGraph, LinkId};

const KINDS: [&str; 2] = ["from a gate", "between signals"];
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
    // Each link's kind: 0 from a gate to a signal, 1 between signals, 2 to a gate.
    let kind: Vec<usize> = (0..n)
        .map(|l| {
            let link = gr.link(LinkId(l));
            if edge(link.to) {
                2
            } else {
                usize::from(!edge(link.from))
            }
        })
        .collect();
    let mut micro_on = 0.0;
    let mut was: HashMap<u64, LinkId> = HashMap::new();
    let end = minutes * 60.0 - 1e-9;
    while g.lens().time() < end || meso.time() < end {
        if g.lens().time() <= meso.time() + 1e-9 && g.lens().time() < end {
            g.frame(MICRO_STEP / LENS_MAX_SPEED);
            let mut now = HashMap::new();
            for v in g.lens().micro().vehicles() {
                let l = gr.lane(v.lane).link;
                if kind[l.0] == 0 && was.get(&v.id) != Some(&l) {
                    micro_on += 1.0;
                }
                now.insert(v.id, l);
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
    // By kind and turn: sent, left for it at the end, and owed by the shares.
    let mut rows = [[[0.0; 3]; 3]; 2];
    // By kind: sent and bound on to links between signals, and what the shares give.
    let mut hops = [[0.0; 3]; 2];
    let mut gate_sent = 0.0;
    for l in 0..n {
        let k = kind[l];
        let mvs = meso.movements(LinkId(l));
        let sent = &meso.log().movement_sent[l];
        let sent_at = |mi: usize| sent.get(mi).copied().unwrap_or(0.0);
        if k == 0 {
            gate_sent += (0..mvs.len()).map(sent_at).sum::<f64>();
        }
        if k == 2 {
            continue;
        }
        let left = meso.movement_vehicles(LinkId(l));
        let shares = meso.turns(LinkId(l));
        let bound: f64 = (0..mvs.len()).map(|mi| sent_at(mi) + left.get(mi).copied().unwrap_or(0.0)).sum();
        for (mi, mv) in mvs.iter().enumerate() {
            let r = turn(&gr, LinkId(l), mv.to);
            let held = left.get(mi).copied().unwrap_or(0.0);
            let owed = bound * shares.get(mi).copied().unwrap_or(0.0);
            rows[k][r][0] += sent_at(mi);
            rows[k][r][1] += held;
            rows[k][r][2] += owed;
            if kind[mv.to.0] == 1 {
                hops[k][0] += sent_at(mi);
                hops[k][1] += sent_at(mi) + held;
                hops[k][2] += owed;
            }
        }
    }
    let gate_held: f64 = (0..n).filter(|&l| kind[l] == 0).map(|l| meso.link_vehicles(LinkId(l))).sum();
    println!("{minutes} min; meso's vehicles bound for each movement, sent and left at the end, against its shares:");
    for (k, kn) in KINDS.iter().enumerate() {
        for (r, rn) in TURNS.iter().enumerate() {
            let [s, h, o] = rows[k][r];
            println!("  {kn}, {rn}: sent {s:.1}, left {h:.1}, bound {:.1}, owed {o:.1}", s + h);
        }
        let [s, b, o] = hops[k];
        println!("  {kn}, on to links between signals: sent {s:.1}, bound {b:.1}, owed {o:.1}");
    }
    let ml = g.lens().micro().log();
    println!(
        "entered at the gates: meso {:.1}, micro {}; on links from a gate: meso sent on {gate_sent:.1} and holds {gate_held:.1}, {:.1} in all; micro came on {micro_on:.0}",
        meso.log().entered,
        ml.inserted,
        gate_sent + gate_held
    );
    Ok(())
}
