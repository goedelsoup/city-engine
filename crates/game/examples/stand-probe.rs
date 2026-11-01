//! How micro's vehicles stand on the links into a signal, on the link probe's run: the lens with
//! the whole city in view, from empty at the busiest hour, no walkers, over `minutes` of game
//! time (default 10), read after each of its steps. For the links from a gate and those between
//! signals it sums the vehicle-seconds stood, below 0.1 m/s, by lane from the kerb and by 20 m of
//! distance back from the line, meso's cells; the gap a vehicle stands at behind another stood
//! in its lane, its mean and quartiles, against s0; and how far back the queue in each lane
//! reached, the rearmost stood vehicle's distance from the line, on the mean of the steps with
//! one stood in that lane; the frontmost stood vehicle's distance from the line, its front's,
//! mean and quartiles; and for each head stood when its lane's own line turns green, the seconds
//! from the green to its moving off, at 0.1 m/s, and to its front's crossing the line, mean and
//! quartiles. SEED, if set, draws the lens's routes from another seed than the
//! game's. A probe; output is evidence about the engine, never about cities.
//!
//!     [SEED=n] cargo run --release -p game --example stand-probe -- [minutes]

use game::{busiest_hour, meso_city, Game, MacroDefaults, MesoDefaults, MicroDefaults, StarterCity, LENS_MAX_SPEED, MICRO_STEP};
use sim_core::network::LinkId;

/// Below this speed a micro vehicle counts as stood, m/s.
const STOOD: f64 = 0.1;
/// The length of meso's cells on these links, m.
const BIN: f64 = 20.0;

fn main() -> Result<(), String> {
    let minutes: f64 = std::env::args().nth(1).map_or(Ok(10.0), |a| a.parse().map_err(|e| format!("{a}: {e}")))?;
    let root = pack::repo_root()?;
    let text = std::fs::read_to_string(root.join("starter-city.toml")).map_err(|e| e.to_string())?;
    let mut city = StarterCity::parse(&text)?;
    let (micro_d, meso_d, macro_d) = (MicroDefaults::load(&root)?, MesoDefaults::load(&root)?, MacroDefaults::load(&root)?);
    let peak = busiest_hour(&city, &macro_d);
    city.demand.starts_at = peak as f64;
    let mut g = match std::env::var("SEED") {
        Ok(s) => Game::with_seed(&city, micro_d, &meso_d, &macro_d, s.parse().map_err(|_| format!("not a seed: {s}"))?),
        Err(_) => Game::new(&city, micro_d, &meso_d, &macro_d),
    };
    g.set_speed(LENS_MAX_SPEED);
    // The kind of each link as the link probe has it: 0 from a gate, 1 between signals, 2 to a
    // gate, a gate lying at the city's edge, beyond every junction of the grid.
    let gr = meso_city(&city, &meso_d, &macro_d, peak).graph().clone();
    let edge = |j| {
        let p = gr.junction(j).position;
        p[0].min(p[1]) < city.grid.edge - 1e-6
            || p[0].max(p[1]) > city.grid.edge + (city.grid.columns.max(city.grid.rows) - 1) as f64 * city.grid.block + 1e-6
    };
    let kinds: Vec<usize> = (0..gr.link_count())
        .map(|l| {
            let link = gr.link(LinkId(l));
            if edge(link.from) {
                0
            } else if edge(link.to) {
                2
            } else {
                1
            }
        })
        .collect();
    // For each kind into a signal: stood seconds by lane and bin, gaps behind a stood vehicle,
    // and the summed reach of each lane's queue with the steps it was read on.
    let lanes = 3;
    let bins = 10;
    let mut stood = vec![vec![vec![0.0; bins]; lanes]; 2];
    let mut gaps: Vec<Vec<f64>> = vec![Vec::new(); 2];
    let mut reach = vec![vec![(0.0, 0usize); lanes]; 2];
    let s0 = g.lens().micro().idm().s0;
    let mut heads: Vec<Vec<f64>> = vec![Vec::new(); 2];
    // Heads stood at a green's start: id, kind, the green's start, when it moved off.
    let mut waiting: std::collections::HashMap<u64, (usize, f64, Option<f64>, sim_core::network::LinkId)> = Default::default();
    let (mut moved, mut crossed): (Vec<Vec<f64>>, Vec<Vec<f64>>) = (vec![Vec::new(); 2], vec![Vec::new(); 2]);
    while g.lens().time() < minutes * 60.0 - 1e-9 {
        let before = g.lens().time();
        g.frame(MICRO_STEP / LENS_MAX_SPEED);
        let dt = g.lens().time() - before;
        let m = g.lens().micro();
        let mg = m.graph();
        // Each lane's stood vehicles, by distance back from the line.
        let mut by_lane: std::collections::HashMap<usize, Vec<f64>> = std::collections::HashMap::new();
        for v in m.vehicles() {
            let lane = mg.lane(v.lane);
            let k = kinds[lane.link.0];
            if k == 2 || v.v >= STOOD || lane.index >= lanes {
                continue;
            }
            let back = mg.lane_length(v.lane) - v.s;
            stood[k][lane.index][((back / BIN) as usize).min(bins - 1)] += dt;
            by_lane.entry(v.lane.0).or_default().push(back);
        }
        for (&id, backs) in by_lane.iter_mut() {
            let lane = mg.lane(sim_core::network::LaneId(id));
            let k = kinds[lane.link.0];
            backs.sort_by(f64::total_cmp);
            for w in backs.windows(2) {
                gaps[k].push(w[1] - w[0] - m.vehicle_length());
            }
            heads[k].push(backs[0]);
            let r = &mut reach[k][lane.index];
            r.0 += backs[backs.len() - 1];
            r.1 += 1;
        }
        // Heads stood as their lane's line turns green this step, and those already waiting.
        let now = m.time();
        for v in m.vehicles() {
            let lane = mg.lane(v.lane);
            if let Some(w) = waiting.get_mut(&v.id) {
                if w.3 != lane.link {
                    let w = waiting.remove(&v.id).unwrap();
                    crossed[w.0].push(now - w.1);
                    if let Some(at) = w.2 {
                        moved[w.0].push(at - w.1);
                    }
                    continue;
                }
                if w.2.is_none() && v.v >= STOOD {
                    w.2 = Some(now);
                }
                continue;
            }
            let k = kinds[lane.link.0];
            if k == 2 || v.v >= STOOD {
                continue;
            }
            let Some(line) = m.stop_line(v.lane) else { continue };
            let u = line.until_green(now - dt);
            if u > 0.0
                && u <= dt + 1e-9
                && line.is_green(now)
                && by_lane.get(&v.lane.0).is_some_and(|b| b[0] == mg.lane_length(v.lane) - v.s)
            {
                waiting.insert(v.id, (k, now - dt + u, None, lane.link));
            }
        }
    }
    let entered = g.lens().entered();
    println!("{minutes} min, entered {entered:.1}; s0 {s0:.3} m");
    let quart = |xs: &mut Vec<f64>, unit: &str| {
        xs.sort_by(f64::total_cmp);
        let q = |f: f64| xs.get(((xs.len().max(1) - 1) as f64 * f) as usize).copied().unwrap_or(f64::NAN);
        format!(
            "{:.3} {unit} on the mean, quartiles {:.3}, {:.3}, {:.3} {unit}, of {}",
            xs.iter().sum::<f64>() / xs.len().max(1) as f64,
            q(0.25),
            q(0.5),
            q(0.75),
            xs.len()
        )
    };
    for (k, name) in ["from a gate to a signal", "between signals"].iter().enumerate() {
        println!("{name}: the head stood, its front, from the line {} vehicle-steps", quart(&mut heads[k], "m"));
        println!("{name}: a head stood at the green moved off after it {} heads", quart(&mut moved[k], "s"));
        println!("{name}: and crossed the line after it {} heads", quart(&mut crossed[k], "s"));
    }
    for (k, name) in ["from a gate to a signal", "between signals"].iter().enumerate() {
        let mut gp = gaps[k].clone();
        gp.sort_by(f64::total_cmp);
        let q = |f: f64| gp.get(((gp.len() - 1) as f64 * f) as usize).copied().unwrap_or(f64::NAN);
        println!(
            "{name}: gap behind a stood vehicle {:.3} m on the mean, quartiles {:.3}, {:.3}, {:.3} m, over {} vehicle-steps",
            gp.iter().sum::<f64>() / gp.len().max(1) as f64,
            q(0.25),
            q(0.5),
            q(0.75),
            gp.len()
        );
        for lane in 0..lanes {
            let row: Vec<String> = stood[k][lane].iter().map(|x| format!("{:.3}", x / entered)).collect();
            let (sum, steps) = reach[k][lane];
            println!(
                "  lane {lane} from the kerb: stood {:.3} s a vehicle, by 20 m back from the line {}; the queue reached {:.1} m back on the mean",
                stood[k][lane].iter().sum::<f64>() / entered,
                row.join(" "),
                sum / steps.max(1) as f64
            );
        }
    }
    Ok(())
}
