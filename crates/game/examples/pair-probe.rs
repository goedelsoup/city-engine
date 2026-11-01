//! How soon micro's lane changes follow what came before them, on the link probe's run: the lens
//! with the whole city in view, from empty at the busiest hour, no walkers, over `minutes` of game
//! time (default 10), read after each of its steps. Each change is taken from micro's own record
//! and split by whether it came within a third of a game second, a frame of 1/60 s at the lens's
//! top speed, of the vehicle's coming on to the link, of its last change going back to the lane
//! that change left, or of its last change going on the same way; and by whether it was made for
//! the vehicle's route or by MOBIL's incentive, and its lanes from the kerb; with how soon after
//! that each came, at the least and at the median. SEED, if set, draws
//! the lens's routes from another seed than the game's. A probe; output is evidence about the
//! engine, never about cities.
//!
//!     [SEED=n] cargo run --release -p game --example pair-probe -- [minutes]

use std::collections::{BTreeMap, HashMap};

use game::{busiest_hour, Game, MacroDefaults, MesoDefaults, MicroDefaults, StarterCity, LENS_MAX_SPEED, MICRO_STEP};
use sim_core::network::{LaneId, LinkId};

/// A frame of 1/60 s at the lens's top speed, in game seconds.
const FRAME: f64 = LENS_MAX_SPEED / 60.0;

fn main() -> Result<(), String> {
    let minutes: f64 = std::env::args().nth(1).map_or(Ok(10.0), |a| a.parse().map_err(|e| format!("{a}: {e}")))?;
    let root = pack::repo_root()?;
    let text = std::fs::read_to_string(root.join("starter-city.toml")).map_err(|e| e.to_string())?;
    let mut city = StarterCity::parse(&text)?;
    let (micro_d, meso_d, macro_d) = (MicroDefaults::load(&root)?, MesoDefaults::load(&root)?, MacroDefaults::load(&root)?);
    city.demand.starts_at = busiest_hour(&city, &macro_d) as f64;
    let mut g = match std::env::var("SEED") {
        Ok(s) => Game::with_seed(&city, micro_d, &meso_d, &macro_d, s.parse().map_err(|_| format!("not a seed: {s}"))?),
        Err(_) => Game::new(&city, micro_d, &meso_d, &macro_d),
    };
    g.set_speed(LENS_MAX_SPEED);
    // Each vehicle's link and when it was first seen on it, and its last change: when, the lane
    // left and the lane taken.
    let mut on: HashMap<u64, (LinkId, f64)> = HashMap::new();
    let mut last: HashMap<u64, (f64, LaneId, LaneId)> = HashMap::new();
    let mut by: BTreeMap<(&str, &str, String), Vec<f64>> = BTreeMap::new();
    let mut changes = 0usize;
    while g.lens().time() < minutes * 60.0 - 1e-9 {
        let before = g.lens().micro().time();
        g.frame(MICRO_STEP / LENS_MAX_SPEED);
        let m = g.lens().micro();
        assert!(m.time() - before <= MICRO_STEP * 1.5, "a frame ran more than one step; the probe reads only the last");
        let (t, gr) = (m.time(), m.graph());
        for v in m.vehicles() {
            let link = gr.lane(v.lane).link;
            if on.get(&v.id).is_none_or(|&(l, _)| l != link) {
                on.insert(v.id, (link, t));
            }
        }
        for &(id, from, to, by_route) in m.changed_lanes() {
            changes += 1;
            let link = gr.lane(from).link;
            let came = on.get(&id).filter(|&&(l, _)| l == link).map(|&(_, at)| at);
            let soon = |at: f64| t - at < FRAME - 1e-9;
            let (what, after) = match last.get(&id) {
                Some(&(at, f, t2)) if soon(at) && f == to && t2 == from => {
                    ("within a third of a second of its last change, going back", t - at)
                }
                Some(&(at, f, t2)) if soon(at) && gr.lane(f).link == link && t2 == from => {
                    ("within a third of a second of its last change, going on", t - at)
                }
                _ => match came {
                    Some(at) if soon(at) => ("within a third of a second of coming on to the link", t - at),
                    Some(at) => ("later", t - at),
                    None => ("on a link it was not seen on", 0.0),
                },
            };
            let lanes = format!("{}->{} of {}", gr.lane(from).index, gr.lane(to).index, gr.link(link).lanes.len());
            by.entry((what, if by_route { "route" } else { "MOBIL" }, lanes)).or_default().push(after);
            last.insert(id, (t, from, to));
        }
    }
    println!("{minutes} min: {changes} lane changes");
    for ((what, how, lanes), mut after) in by {
        after.sort_by(f64::total_cmp);
        println!(
            "  {what}, {how}, lanes {lanes}: {}, after {:.2} s at the least and {:.2} s at the median",
            after.len(),
            after[0],
            after[after.len() / 2]
        );
    }
    Ok(())
}
