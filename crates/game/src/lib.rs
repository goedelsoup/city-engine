//! The headless game loop. A front end calls [`Game::frame`] once a frame with the real time
//! the frame took, reads the simulation through [`Game::sim`], and sends commands in; no model
//! code lives here or in the front end (decision §1).
//!
//! The loop runs the micro tier only, over the whole city: there is no lens yet, so nothing
//! hands over at a cordon (decision §2). [`meso_city`] loads the same city on the meso tier,
//! beside the loop rather than in it; macro does not exist yet. How vehicles drive comes from
//! the packs and gameplay-defaults.toml through the binding crate; where the streets go comes
//! from starter-city.toml.

pub mod city;
pub mod clock;

use std::path::Path;

use pack::defaults::{corpora_names, load_choices, ChoicesFile};
use pack::Pack;
use sim_core::idm::IdmParams;
use sim_core::meso::{FlowDensity, MesoSim};
use sim_core::micro::{MicroSim, Mobil, StopDecision};

pub use city::StarterCity;
pub use clock::{Clock, Tick};

/// The micro tier's step, s: traffic-design's idm-ring step (decision §4).
pub const MICRO_STEP: f64 = 0.05;

/// The meso tier's step, s (decision §4).
pub const MESO_STEP: f64 = 1.0;

/// The most micro steps one frame runs: 20 game seconds, so speed 20 at 60 frames a second
/// keeps up with room to spare and a stalled frame cannot freeze the game for long.
pub const MAX_STEPS_PER_FRAME: usize = 400;

/// The micro defaults the game drives with, each with the id of the set it came from.
#[derive(Debug, Clone)]
pub struct MicroDefaults {
    pub idm: (String, IdmParams),
    pub stop: (String, StopDecision),
    pub mobil: (String, Mobil),
}

impl MicroDefaults {
    /// Reads the game's micro picks from gameplay-defaults.toml and their values from
    /// traffic-design's pack, under `root`.
    pub fn load(root: &Path) -> Result<Self, String> {
        let (td, defaults) = traffic_design(root)?;
        Ok(MicroDefaults {
            idm: binding::game_micro_idm(&td, &defaults)?,
            stop: binding::game_stop_decision(&td, &defaults)?,
            mobil: binding::game_mobil(&td, &defaults)?,
        })
    }
}

/// The meso flow–density curve the game loads links with, with the id of the IDM set it is
/// the equilibrium of.
#[derive(Debug, Clone)]
pub struct MesoDefaults {
    pub flow_density: (String, FlowDensity),
}

impl MesoDefaults {
    /// Reads the game's meso pick from gameplay-defaults.toml and the IDM values it is built
    /// from from traffic-design's pack, under `root`.
    pub fn load(root: &Path) -> Result<Self, String> {
        let (td, defaults) = traffic_design(root)?;
        Ok(MesoDefaults { flow_density: binding::game_meso_flow_density(&td, &defaults)? })
    }
}

/// traffic-design's pack and the gameplay defaults, under `root`.
fn traffic_design(root: &Path) -> Result<(Pack, ChoicesFile), String> {
    let corpora = corpora_names(&root.join("corpora.toml"))?;
    let known: Vec<&str> = corpora.iter().map(String::as_str).collect();
    let defaults = load_choices(&root.join("gameplay-defaults.toml"), &known)?;
    let td = pack::load(&root.join("packs/traffic-design.json")).map_err(|e| e.to_string())?;
    Ok((td, defaults))
}

/// The city on the meso tier. The game loop does not run it yet: until the lens joins the two
/// tiers, it is a second way to load the same city, at [`MESO_STEP`].
pub fn meso_city(city: &StarterCity, defaults: &MesoDefaults) -> MesoSim {
    city.build_meso(|g| MesoSim::new(g, defaults.flow_density.1.clone(), MESO_STEP))
}

/// What one frame did.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Frame {
    pub tick: Tick,
    /// Game time after the frame, s.
    pub time: f64,
}

pub struct Game {
    sim: MicroSim,
    clock: Clock,
    defaults: MicroDefaults,
    city: StarterCity,
}

impl Game {
    /// The starter city under `root`, on the game's micro defaults.
    pub fn load(root: &Path) -> Result<Self, String> {
        let text = std::fs::read_to_string(root.join("starter-city.toml")).map_err(|e| format!("starter-city.toml: {e}"))?;
        let city = StarterCity::parse(&text).map_err(|e| format!("starter-city.toml: {e}"))?;
        Ok(Game::new(&city, MicroDefaults::load(root)?))
    }

    pub fn new(city: &StarterCity, defaults: MicroDefaults) -> Self {
        let mut sim = city.build(|g| MicroSim::new(g, defaults.idm.1, MICRO_STEP, defaults.stop.1));
        sim.set_lane_changes(defaults.mobil.1);
        Game { sim, clock: Clock::new(MICRO_STEP, MAX_STEPS_PER_FRAME), defaults, city: city.clone() }
    }

    /// Advances the city by the game time a frame of `real_dt` seconds owes.
    pub fn frame(&mut self, real_dt: f64) -> Frame {
        let tick = self.clock.tick(real_dt);
        for _ in 0..tick.steps {
            self.sim.step();
        }
        Frame { tick, time: self.sim.time() }
    }

    /// Game seconds per real second; 0 pauses.
    pub fn set_speed(&mut self, speed: f64) {
        self.clock.set_speed(speed);
    }

    pub fn speed(&self) -> f64 {
        self.clock.speed()
    }

    pub fn sim(&self) -> &MicroSim {
        &self.sim
    }

    pub fn defaults(&self) -> &MicroDefaults {
        &self.defaults
    }

    pub fn city(&self) -> &StarterCity {
        &self.city
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn game() -> Game {
        Game::load(&pack::repo_root().unwrap()).unwrap()
    }

    #[test]
    fn the_starter_city_fills_and_drains() {
        let mut g = game();
        g.set_speed(20.0);
        while g.sim().time() < 300.0 {
            g.frame(1.0 / 60.0);
        }
        let log = g.sim().log();
        assert!(log.exited > 100, "{} left", log.exited);
        assert!(log.min_gap > 0.0, "min gap {}", log.min_gap);
        assert!(!log.crossings.iter().any(|c| c.on_red), "a vehicle crossed on red");
        assert!(log.crossings.iter().any(|c| c.on_amber), "no vehicle went on amber");
        let lefts = log.crossings.iter().filter(|c| g.sim().graph().lane(c.lane).index == g.city().grid.lanes).count();
        assert!(lefts > 10, "{lefts} left turns");
        let least = log.conflicts.iter().map(|c| c.pet).fold(f64::INFINITY, f64::min);
        assert!(least >= g.city().signals.all_red, "least post-encroachment time {least:.2} s");
    }

    fn meso() -> MesoSim {
        let root = pack::repo_root().unwrap();
        meso_city(game().city(), &MesoDefaults::load(&root).unwrap())
    }

    #[test]
    fn the_starter_city_fills_and_drains_on_the_meso_tier() {
        let mut m = meso();
        m.run_until(300.0);
        let log = m.log();
        assert!(log.exited > 100.0, "{:.1} left", log.exited);
        assert!(m.waiting() < 1e-9, "{:.2} waiting at the edge", m.waiting());
        assert!((log.entered - log.exited - m.vehicles()).abs() < 1e-6, "{log:?}, {:.3} in the city", m.vehicles());
        assert!(log.peak_occupancy <= 1.0 + 1e-12);
    }

    #[test]
    fn the_two_tiers_carry_the_starter_city_in_about_the_same_time() {
        // Time in the city is vehicle-seconds over vehicles entered, by Little's law, over ten
        // minutes from empty. The tiers agree to 5%: a check of the engine on itself, not of
        // either tier against a city.
        let g = game();
        let d = g.defaults();
        let mut micro = g.city().build(|graph| MicroSim::new(graph, d.idm.1, MICRO_STEP, d.stop.1));
        micro.set_lane_changes(d.mobil.1);
        let mut vehicle_seconds = 0.0;
        while micro.time() + 1e-9 < 600.0 {
            micro.step();
            vehicle_seconds += micro.vehicles().len() as f64 * MICRO_STEP;
        }
        let micro = vehicle_seconds / micro.log().inserted as f64;
        let mut m = meso();
        m.run_until(600.0);
        let meso = m.log().vehicle_seconds / m.log().entered;
        assert!((meso / micro - 1.0).abs() < 0.05, "micro {micro:.1} s, meso {meso:.1} s");
    }

    #[test]
    fn no_two_phases_are_green_at_once_and_each_has_its_change_interval_after_it() {
        use city::Phase::*;
        let g = game();
        let s = &g.city().signals;
        let phases = [EastWestLeft, EastWest, NorthSouthLeft, NorthSouth];
        for (n, &p) in phases.iter().enumerate() {
            let (_, end) = s.green(p);
            let (next, _) = s.green(phases[(n + 1) % 4]);
            let gap = (next - end).rem_euclid(s.cycle);
            assert!((gap - s.amber - s.all_red).abs() < 1e-9, "{p:?} ends {gap} s before the next phase");
        }
    }

    #[test]
    fn the_starter_city_amber_leaves_no_dilemma_zone() {
        // At v0 no vehicle drives faster, and in the engine a junction has no width, so its
        // rear clears one vehicle length past the line.
        let g = game();
        let (p, stop) = (g.defaults().idm.1, g.defaults().stop.1);
        let need = stop.dilemma_free_amber(p.v0, p.length);
        assert!(g.city().signals.amber >= need, "amber {} s against {need:.2} s", g.city().signals.amber);
    }

    #[test]
    fn the_frame_rate_does_not_change_the_city() {
        // Two minutes of real time at speed 1, at 30 and at 60 frames a second.
        let run = |fps: f64| {
            let mut g = game();
            for _ in 0..(120.0 * fps) as usize {
                g.frame(1.0 / fps);
            }
            let v: Vec<(u64, f64, f64)> = g.sim().vehicles().iter().map(|v| (v.id, v.s, v.v)).collect();
            (g.sim().time(), v)
        };
        let (a, b) = (run(30.0), run(60.0));
        assert!((a.0 - 120.0).abs() < 1e-6, "game time {}", a.0);
        assert_eq!(a, b);
    }
}
