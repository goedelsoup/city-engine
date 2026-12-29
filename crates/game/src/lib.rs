//! The headless game loop. A front end calls [`Game::frame`] once a frame with the real time
//! the frame took, reads the simulation through [`Game::lens`], and sends commands in, among
//! them where the camera looks; no model code lives here or in the front end (decision §1).
//!
//! The loop runs the lens (decision §2): meso over the whole city, and micro on the links in
//! view, with vehicles handed over at the cordon between them. Above [`LENS_MAX_SPEED`] the lens
//! empties and the whole city runs on meso, and it comes back when the game slows (decision §4).
//! Every [`ASSIGNMENT_INTERVAL`] of game time, macro routes the city's trips to user
//! equilibrium and sets meso's turning shares from the result (decision §2), and the lens draws
//! the routes of vehicles entering it from those shares. An assignment runs on a thread of its
//! own, off the frame, and its routes take effect [`ASSIGNMENT_LAG`] of game time after it
//! starts; a frame that reaches that time before the thread is done waits for it, so what the
//! game does never depends on how fast the machine is. An assignment of the hour's trips starts
//! from the routes in effect, so while nothing it reads has changed it stops at once, or after a step. The city's demand follows the time of
//! day: each gate's trips are those of the sites behind it, from their land use and size by
//! ITE's average rates, and each game hour it sends that hour's share of them by its sites' land
//! use, and the next hour's assignment, started as the hour before begins, takes effect as it
//! turns. The trips go to the other gates' exits by the
//! game's trip distribution, so which way vehicles turn is the assignment's. How vehicles drive and choose routes
//! comes from the packs and gameplay-defaults.toml through the binding crate; where the streets
//! go and what lies beyond them come from starter-city.toml.

pub mod city;
pub mod clock;

use std::path::Path;
use std::sync::Arc;
use std::thread::{self, JoinHandle};

use pack::defaults::{corpora_names, load_choices, ChoicesFile};
use pack::Pack;
use serde::{Deserialize, Serialize};
use sim_core::assign::{self, Assignment, Bpr, ControlDelay, Convergence, Crosswalk, PedestrianTurns, Trips};
use sim_core::capture::{Use, UseTrips};
use sim_core::emission::{energy_sum, line_level, AsphaltAlbedo, Lden, NonExhaustPm25, RollingNoise};
use sim_core::health::NoiseRisk;
use sim_core::idm::{CurveSpeed, IdmParams, SpeedLimit};
use sim_core::lens::Lens;
use sim_core::meso::{FlowDensity, HeadLag, MesoSim, StartUp};
use sim_core::micro::{MicroSim, Mobil, StopDecision};
use sim_core::mode_choice::{vehicles_per_ite_vehicle, Commute, Traveller, WorkModeChoice};
use sim_core::network::{JunctionId, LaneGraph, LinkId};
use sim_core::pavement::{Design, Improvement, Pavement, Treatment};
use sim_core::rng::SplitMix64;
use sim_core::social_force::{Crowd, DesiredSpeed, SocialForce};
use sim_core::transformer::{Aging, Thermal};
use sim_core::trips::{departures, distribute, hour_of_day, Intensity, ModeShares, StartTimeProfile, TripRate};
use sim_core::ttc::Ttc;
use sim_core::walkway::Walkers;
use sim_core::water::BreakRate;
use sim_core::webster::{self, Webster};
use sim_core::yielding::{GapAcceptance, PedestrianGap};

pub use binding::{BankModes, KerbSplit, LoadCycle, PeakDraw};
pub use city::{
    BlockDesignDensity, BlockSize, Control, Crossing, Demand, DesignDensity, Deterrence, End, Falloff, Land, Part, Permit, Place, Segment,
    StarterCity, Street, StreetLimits,
};
pub use clock::{Clock, Tick};

/// The micro tier's step, s: traffic-design's idm-ring step (decision §4).
pub const MICRO_STEP: f64 = 0.05;

/// The meso tier's step, s (decision §4).
pub const MESO_STEP: f64 = 1.0;

/// The most micro steps one frame runs: 20 game seconds, so speed 20 at 60 frames a second
/// keeps up with room to spare and a stalled frame cannot freeze the game for long.
pub const MAX_STEPS_PER_FRAME: usize = 400;

/// The fastest game speed at which the lens runs micro. Above it the whole city runs on meso.
/// It is the speed the frame budget is sized for, an engine setting, not a model value or a
/// gameplay default: what it trades is frame time, not how traffic behaves.
pub const LENS_MAX_SPEED: f64 = 20.0;

/// Game seconds between macro assignments (decision §4).
pub const ASSIGNMENT_INTERVAL: f64 = 300.0;

/// Game seconds from an assignment's start to when its routes take effect: an engine setting,
/// like [`ASSIGNMENT_CONVERGENCE`], trading how old the routes are against the real time an
/// assignment has to run in off the frame. At the interval, one runs at a time.
pub const ASSIGNMENT_LAG: f64 = ASSIGNMENT_INTERVAL;

/// Game seconds before the hour turns that the next hour's assignment starts, at most: an
/// engine setting, like [`ASSIGNMENT_LAG`]. At an hour it starts as the hour before begins, so
/// an assignment from nothing has the whole hour to run in. Nothing in the game changes what
/// an assignment reads, the network and its signals, so its routes are those it would find
/// later.
pub const ASSIGNMENT_LEAD: f64 = 3600.0;

/// Game seconds before streets being built open that the city with them open starts being laid,
/// off the frame: an engine setting, like [`ASSIGNMENT_LEAD`]. Laying the starter city takes
/// about a second and a half, so ten minutes of game time leaves it the time it needs at any
/// speed the lens runs at.
pub const LAY_LEAD: f64 = 600.0;

/// When an assignment stops: an engine setting, trading how near equilibrium the routes are
/// against the time it takes, not a model value or a gameplay default. Kept at 1e-4 on
/// 2026-10-22 although on a large grid of near-equal routes it leaves arc flows open, to about
/// a quarter of all flow at 70 by 70 junctions: routes only set meso's turning shares, and the
/// game always routes the same way, so its runs repeat.
pub const ASSIGNMENT_CONVERGENCE: Convergence = Convergence { max_iterations: 200, relative_gap: 1e-4 };

/// How many more times an assignment is run at the capacities its flows give a movement that
/// gives way, at most: an engine setting, like [`ASSIGNMENT_CONVERGENCE`].
pub const ASSIGNMENT_ROUNDS: usize = 10;

/// Seeds the lens's draws of routes for vehicles entering it.
const LENS_SEED: u64 = 1;

/// Seeds the draws of each water main's growth coefficient.
const WATER_SEED: u64 = 1;

/// Seeds the draws of each transformer's loss ratio.
const POWER_SEED: u64 = 1;
/// The seed each transformer's oil time constant is drawn from, a stream of its own so the loss
/// ratios' draws do not move.
const POWER_OIL_SEED: u64 = 2;
/// The seed each transformer's founding peak is drawn from under `doe-triangle`, a stream of
/// its own so neither of the other two moves.
const POWER_PEAK_SEED: u64 = 3;
/// How many minutes a transformer's day is stepped by.
const TRANSFORMER_STEP: f64 = 60.0;

/// A Julian year, s, as the packs' `yr`.
const YEAR: f64 = 365.25 * 86_400.0;

/// Seeds the walkers' arrivals, destinations and desired speeds, apart from the lens's draws,
/// so walkers change nothing vehicles do.
const WALKER_SEED: u64 = 2;

/// How near a walker comes to a waypoint, m, before it counts as there and takes its next way,
/// or waits there for a closed crossing: an engine setting of the walkers' routing, as
/// [`ASSIGNMENT_CONVERGENCE`] is of the assignment's, not a claim about how people walk.
pub const WALKER_REACH: f64 = 1.5;

/// The micro defaults the game drives with, each with the id of the set it came from.
#[derive(Debug, Clone)]
pub struct MicroDefaults {
    pub idm: (String, IdmParams),
    /// The a a queue's head moves off with, from the same set, if it carries one, and the clear
    /// distance ahead within which a vehicle ends it.
    pub free_start: Option<(f64, f64)>,
    pub stop: (String, StopDecision),
    pub mobil: (String, Mobil),
    /// How a vehicle changes lane to reach its route's turn.
    pub for_route: String,
    /// Whether a vehicle holds back to let in a vehicle off course beside it ahead.
    pub let_in: bool,
    /// Whether a vehicle off course refused a lane nearer its turn slows to fall in behind it.
    pub fall_in: bool,
    /// How a bend in a street by points is driven.
    pub bend: BendDefaults,
    /// Whether a vehicle too near a giving-way line to stop comfortably still gives way while it
    /// can stop at b_safe.
    pub give_way_at_b_safe: bool,
    /// How a permissive left turn gives way.
    pub left_turn: (String, GapAcceptance),
}

/// How the starter city's permissive left turns give way, by the set for an approach with a
/// left-turn lane: every approach in it has one.
fn starter_city_left_turn(td: &Pack) -> Result<(String, GapAcceptance), String> {
    binding::left_turn_gap(td, true)
}

impl MicroDefaults {
    /// Reads the game's micro picks from gameplay-defaults.toml and their values from
    /// traffic-design's pack, under `root`.
    pub fn load(root: &Path) -> Result<Self, String> {
        MicroDefaults::load_under(root, None)
    }

    /// As [`load`](Self::load), the IDM set's v0 the speed drivers choose under `limit`, if the
    /// streets are signed with one.
    pub fn load_under(root: &Path, limit: Option<SpeedLimit>) -> Result<Self, String> {
        let (td, defaults) = traffic_design(root)?;
        Ok(MicroDefaults {
            idm: binding::game_micro_idm_under(&td, &defaults, limit)?,
            free_start: binding::game_micro_free_start(&td, &defaults)?,
            stop: binding::game_stop_decision(&td, &defaults)?,
            mobil: binding::game_mobil(&td, &defaults)?,
            for_route: binding::game_route_lane_changes(&defaults)?,
            let_in: binding::game_let_in(&defaults)?,
            fall_in: binding::game_fall_in(&defaults)?,
            give_way_at_b_safe: binding::game_give_way_at_b_safe(&defaults)?,
            left_turn: starter_city_left_turn(&td)?,
            bend: {
                let (set, speed) = binding::game_bend_speed(&td, &defaults)?;
                BendDefaults {
                    set,
                    speed,
                    radius: binding::game_bend_radius(&defaults)?,
                    head_radius: binding::game_cul_de_sac_radius(&defaults)?,
                }
            },
        })
    }
}

/// How a bend in a street by points is driven: the pieces either side of it are capped, on both
/// tiers, at the speed the pack's fastest-path speed–radius relation gives for its radius, in the
/// cross-slope set named by the gameplay default `bend-speed-cross-slope`, with its id; a bend
/// the street gives no radius for is taken at `radius` m (gameplay default `bend-radius`), and a
/// cul-de-sac's head, where a street ends within a block and turns back on itself, at
/// `head_radius` m (gameplay default `cul-de-sac-radius`). The relation is a roundabout design
/// relation whose corpus says it overpredicts on a curve drivers are slowing into; taking it for
/// a street's bend, or its turning head, is the engine's choice.
#[derive(Debug, Clone)]
pub struct BendDefaults {
    pub set: String,
    pub speed: CurveSpeed,
    pub radius: f64,
    pub head_radius: f64,
}

/// The meso flow–density curve the game loads links with, with the id of the IDM set it is
/// the equilibrium of, the stop decision by which meso uses the amber, with its set's id, and
/// what a vehicle leaving a queue pays to reach speed, with the IDM set's id, what a queue pays
/// for a head slower than the cars behind it, if anything, with the IDM set's id, how a
/// permissive left turn gives way, with its set's id, and whether a vehicle giving way is
/// charged the wait for its gap.
#[derive(Debug, Clone)]
pub struct MesoDefaults {
    pub flow_density: (String, FlowDensity),
    pub amber: (String, StopDecision),
    pub start_up: (String, StartUp),
    pub head_lag: Option<(String, HeadLag)>,
    pub stood_slowing: Option<(String, f64)>,
    pub approach_slowing: Option<(String, IdmParams)>,
    pub left_turn: (String, GapAcceptance),
    pub giving_way_delay: bool,
}

impl MesoDefaults {
    /// Reads the game's meso picks from gameplay-defaults.toml, and the IDM and stop-decision
    /// values they are built from from traffic-design's pack, under `root`.
    pub fn load(root: &Path) -> Result<Self, String> {
        MesoDefaults::load_under(root, None)
    }

    /// As [`load`](Self::load), every curve and charge built from the IDM set built with its v0
    /// the speed drivers choose under `limit`, if the streets are signed with one.
    pub fn load_under(root: &Path, limit: Option<SpeedLimit>) -> Result<Self, String> {
        let (td, defaults) = traffic_design(root)?;
        binding::meso_model(&td)?;
        binding::game_meso_merge_shares(&defaults)?;
        binding::game_meso_lane_group_diverge(&defaults)?;
        Ok(MesoDefaults {
            flow_density: binding::game_meso_flow_density(&td, &defaults, limit)?,
            amber: binding::game_meso_amber(&td, &defaults)?,
            start_up: binding::game_meso_start_up(&td, &defaults, limit)?,
            head_lag: binding::game_meso_head_lag(&td, &defaults, limit)?,
            stood_slowing: binding::game_meso_stood_slowing(&td, &defaults, limit)?,
            approach_slowing: binding::game_meso_approach_slowing(&td, &defaults, limit)?,
            left_turn: starter_city_left_turn(&td)?,
            giving_way_delay: binding::game_meso_giving_way_delay(&defaults)?,
        })
    }
}

/// The game's micro and meso defaults with its streets signed with a limit in km/h, if one is
/// given: the limit, the share of a desired speed's excess over it that drivers give up
/// ([`binding::game_speed_limit`]), and the micro and meso sets built under it.
#[derive(Debug, Clone)]
pub struct SpeedLimitDefaults {
    pub km_h: Option<f64>,
    pub limit: Option<SpeedLimit>,
    pub micro: MicroDefaults,
    pub meso: MesoDefaults,
}

impl SpeedLimitDefaults {
    /// Reads the limit's share from gameplay-defaults.toml and builds the micro and meso
    /// defaults under a limit of `km_h`, under `root`. Refused if `km_h` is not above 0.
    pub fn load(root: &Path, km_h: Option<f64>) -> Result<Self, String> {
        let limit = km_h.map(|k| traffic_design(root).and_then(|(_, d)| binding::game_speed_limit(&d, k))).transpose()?;
        Ok(SpeedLimitDefaults { km_h, limit, micro: MicroDefaults::load_under(root, limit)?, meso: MesoDefaults::load_under(root, limit)? })
    }
}

/// How walkers move on the micro tier, with the id of the social force set the values are read
/// from, and the desired speeds walkers draw; how long a crossing shows WALK, s, and the speed
/// its clearance is timed at, m/s; and how many walkers come in at each end of the walkway, a
/// second.
#[derive(Debug, Clone)]
pub struct PedestrianDefaults {
    pub social_force: (String, SocialForce),
    pub desired_speed: DesiredSpeed,
    pub walk: f64,
    pub clearance_speed: f64,
    pub arrivals: f64,
    /// Whether a vehicle gives way to a walker heading for the half of a crossing beside its
    /// link's lanes as well as to one on it.
    pub yield_heading: bool,
    /// Whether meso's movements are held for crossings in use too.
    pub meso_holds: bool,
}

impl PedestrianDefaults {
    /// Reads the game's pedestrian picks from gameplay-defaults.toml and their values from
    /// traffic-design's pack, under `root`.
    pub fn load(root: &Path) -> Result<Self, String> {
        let (td, defaults) = traffic_design(root)?;
        let (set, p, speed) = binding::game_social_force(&td, &defaults)?;
        let (walk, clearance_speed) = binding::game_walk_signals(&td, &defaults)?;
        let arrivals = binding::game_walker_arrivals(&defaults)?;
        let yield_heading = binding::game_vehicle_yielding(&defaults)?;
        let meso_holds = binding::game_meso_walker_holds(&defaults)?;
        Ok(PedestrianDefaults { social_force: (set, p), desired_speed: speed, walk, clearance_speed, arrivals, yield_heading, meso_holds })
    }

    /// Whether `city`'s signals give each crossing its WALK and then time to clear it at the
    /// clearance speed before the conflicting traffic is released: WALK from the start of the
    /// green it runs beside, and its clearance to the end of that green's amber and all-red.
    pub fn check(&self, city: &StarterCity) -> Result<(), String> {
        let s = &city.signals;
        let (_, crossings) = city.walkway();
        for c in crossings {
            let (start, end) = s.green(c.phase);
            let need = self.walk + c.length / self.clearance_speed;
            let given = end + s.amber + s.all_red - start;
            if need > given + 1e-9 {
                return Err(format!(
                    "a crossing of {:.1} m beside {:?} needs {need:.1} s for its walk and clearance, and its green, amber and all-red give {given:.1}",
                    c.length, c.phase
                ));
            }
        }
        Ok(())
    }
}

/// What the macro tier reckons the pedestrians over each crossing from: how many walkers come in
/// at each end of the walkway, a second, how long a crossing shows WALK, s, and the speed its
/// clearance is timed at, m/s, as [`PedestrianDefaults`] has them.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CrossingWalkers {
    pub arrivals: f64,
    pub walk: f64,
    pub clearance_speed: f64,
}

impl CrossingWalkers {
    fn load(td: &Pack, defaults: &pack::defaults::ChoicesFile) -> Result<Self, String> {
        let (walk, clearance_speed) = binding::game_walk_signals(td, defaults)?;
        Ok(CrossingWalkers { arrivals: binding::game_walker_arrivals(defaults)?, walk, clearance_speed })
    }
}

/// The volume-delay function the game's macro tier routes trips on, with the id of the set it
/// came from.
#[derive(Debug, Clone)]
pub struct MacroDefaults {
    pub bpr: (String, Bpr),
    /// The control delay charged at each line in place of BPR's slowing, with the id of the set
    /// it came from, or none, for a lone driver's wait at red on top of it.
    pub control_delay: Option<(String, ControlDelay)>,
    /// The pedestrian adjustment that scales the capacity of each movement across a walked
    /// crossing, with the id of the set it came from, or none, with the walkers it reckons each
    /// crossing's pedestrians from.
    pub pedestrian_turns: Option<(String, PedestrianTurns)>,
    pub walkers: CrossingWalkers,
    /// When the trips of each land use start, by its ITE code, with the sets they came from.
    pub demand: (String, Vec<(String, StartTimeProfile)>),
    /// Where the city's trips go: the friction factor [`settled`] sets on the city for
    /// [`city_trips`] to spread its trips by, and when the times it reads have settled.
    pub distribution: binding::TripDistribution,
    /// How many trips a site makes, by its ITE land-use code, with the picks they came from.
    pub generation: (String, Vec<(String, TripRate)>),
    /// How a block's trips divide among its kerbs: the gameplay default kerb-split, frontage,
    /// or equal for comparison.
    pub kerb_split: KerbSplit,
}

impl MacroDefaults {
    /// Reads the game's macro picks from gameplay-defaults.toml, BPR's a and b from
    /// traffic-design's pack, the start-time shares and trip rates from land-use-activity's, and
    /// the gravity model's friction factor from travel-demand's, under `root`.
    pub fn load(root: &Path) -> Result<Self, String> {
        let (td, defaults) = traffic_design(root)?;
        let lua = pack::load(&root.join("packs/land-use-activity.json")).map_err(|e| e.to_string())?;
        let travel = pack::load(&root.join("packs/travel-demand.json")).map_err(|e| e.to_string())?;
        let generation = binding::game_trip_generation(&lua, &defaults)?;
        let codes: Vec<&str> = generation.1.iter().map(|(code, _)| code.as_str()).collect();
        Ok(MacroDefaults {
            bpr: binding::game_assignment(&td, &defaults)?,
            control_delay: binding::game_control_delay(&td, &defaults)?,
            pedestrian_turns: binding::game_pedestrian_turns(&td, &defaults)?,
            walkers: CrossingWalkers::load(&td, &defaults)?,
            demand: binding::game_demand_profiles(&lua, &defaults, &codes)?,
            distribution: binding::game_trip_distribution(&travel, &defaults)?,
            generation,
            kerb_split: binding::game_kerb_split(&defaults)?,
        })
    }

    /// The weekday trips that leave `site`, a site or a block's use: half its trip ends, by its
    /// land use's rate.
    pub fn departures(&self, site: &(impl Land + ?Sized)) -> Result<f64, String> {
        let (intensity, size) = site.size();
        Ok(departures(self.rate(site.land_use())?.trip_ends(intensity, size)?))
    }

    /// The rate `land_use`'s trips are generated at.
    pub fn rate(&self, land_use: &str) -> Result<&TripRate, String> {
        self.generation
            .1
            .iter()
            .find(|(code, _)| code == land_use)
            .map(|(_, rate)| rate)
            .ok_or_else(|| format!("no trip rate for land use {land_use}"))
    }

    /// When the trips of `land_use` start.
    pub fn profile(&self, land_use: &str) -> Result<&StartTimeProfile, String> {
        self.demand
            .1
            .iter()
            .find(|(code, _)| code == land_use)
            .map(|(_, p)| p)
            .ok_or_else(|| format!("no start-time shares for land use {land_use}"))
    }

    /// The trips that leave `site` in `hour` of a weekday: its departures at its land use's
    /// share of that hour.
    pub fn departures_in(&self, site: &(impl Land + ?Sized), hour: usize) -> Result<f64, String> {
        Ok(self.profile(site.land_use())?.trips(self.departures(site)?, hour))
    }

    /// Whether every site and every block's use in `city` has a land use with a rate, counted
    /// in the rate's intensity, and with start-time shares.
    pub fn check(&self, city: &StarterCity) -> Result<(), String> {
        city.demand.sites.iter().try_for_each(|site| self.departures_in(site, 0).map(|_| ()))?;
        city.demand.blocks.iter().try_for_each(|block| self.departures_in(block, 0).map(|_| ()))
    }
}

/// What the game's vehicles emit as they drive: the non-exhaust PM2.5 factors, with the id of
/// the set they came from, and light vehicles' rolling noise, with the ids of the sets giving
/// its coefficients and its reference speed; and how its streets' asphalt reflects sunlight as
/// it ages, with the id of its set.
#[derive(Debug, Clone)]
pub struct EnvironmentDefaults {
    pub pm25: (String, NonExhaustPm25),
    pub noise: ([String; 2], RollingNoise),
    pub albedo: (String, AsphaltAlbedo),
}

impl EnvironmentDefaults {
    /// Reads the game's emission picks from gameplay-defaults.toml and their factors from
    /// urban-environment-health's pack, under `root`.
    pub fn load(root: &Path) -> Result<Self, String> {
        let (_, defaults) = traffic_design(root)?;
        let ueh = pack::load(&root.join("packs/urban-environment-health.json")).map_err(|e| e.to_string())?;
        Ok(EnvironmentDefaults {
            pm25: binding::game_non_exhaust_pm25(&ueh)?,
            noise: binding::game_rolling_noise(&ueh)?,
            albedo: binding::game_asphalt_albedo(&ueh, &defaults)?,
        })
    }
}

/// What the game needs to take road noise to a dwelling's façade and to a health risk: light
/// vehicles' rolling noise, with the ids of its sets, the day–evening–night level's periods and
/// penalties, how that level raises the risk of ischaemic heart disease, with the effect's id,
/// and how it annoys the residents, Guski 2017's curve read around the pack.
#[derive(Debug, Clone)]
pub struct NoiseExposureDefaults {
    pub rolling: ([String; 2], RollingNoise),
    pub lden: Lden,
    pub ihd: (String, NoiseRisk),
    pub annoyance: binding::RoadNoiseAnnoyance,
}

impl NoiseExposureDefaults {
    /// Reads them from urban-environment-health's pack and gameplay-defaults.toml, under `root`.
    pub fn load(root: &Path) -> Result<Self, String> {
        let (_, defaults) = traffic_design(root)?;
        let ueh = pack::load(&root.join("packs/urban-environment-health.json")).map_err(|e| e.to_string())?;
        Ok(NoiseExposureDefaults {
            rolling: binding::game_rolling_noise(&ueh)?,
            lden: binding::game_lden(&ueh, &defaults)?,
            ihd: binding::game_road_noise_ihd(&ueh, &defaults)?,
            annoyance: binding::game_road_noise_annoyance(&ueh, &defaults)?,
        })
    }
}

/// The design measures: how intersection density, the four-way share and block size are read
/// around a block, and what land-use-activity holds against the first two; against block size it
/// holds nothing. Nothing here adjusts a trip; see [`binding::game_design_measures`].
#[derive(Debug, Clone, PartialEq)]
pub struct DesignMeasureDefaults {
    /// The buffer intersections are counted within of a block's centre, m: Clifton's half mile,
    /// read around the pack.
    pub buffer: f64,
    /// The fewest legs a junction counts as an intersection with, the engine's; whether it
    /// matches what the studies counted the corpus holds open.
    pub legs: usize,
    /// The pack's effects of design on vehicle-miles traveled with a magnitude, Ewing and
    /// Cervero's −0.12 and Stevens's −0.14, the corpus's comparators, neither governing.
    pub vmt: Vec<binding::DesignEffect>,
    /// The pack's effect of design on walking, 0.39, likewise, on a pooled measure.
    pub walking: binding::DesignEffect,
    /// The corpus's elasticities of vehicle-miles traveled to the share of intersections that are
    /// four-way, −0.12 and −0.06, which the pack omits, read around it as gameplay defaults;
    /// comparators likewise.
    pub four_way_vmt: Vec<binding::UnexportedDesignEffect>,
    /// Its elasticity of walking to the four-way share, −0.06, likewise.
    pub four_way_walking: binding::UnexportedDesignEffect,
    /// Clifton's Model I standardized coefficient on intersection density, by its set: the one
    /// parameter of the model the pack exports, which the corpus says ranks the measures and
    /// adjusts nothing.
    pub clifton_beta_std: (String, f64),
}

impl DesignMeasureDefaults {
    /// Reads them from land-use-activity's pack and gameplay-defaults.toml, under `root`.
    pub fn load(root: &Path) -> Result<Self, String> {
        let (_, defaults) = traffic_design(root)?;
        let lua = pack::load(&root.join("packs/land-use-activity.json")).map_err(|e| e.to_string())?;
        let d = binding::game_design_measures(&lua, &defaults)?;
        Ok(DesignMeasureDefaults {
            buffer: d.buffer,
            legs: d.legs,
            vmt: d.vmt,
            walking: d.walking,
            four_way_vmt: d.four_way_vmt,
            four_way_walking: d.four_way_walking,
            clifton_beta_std: d.clifton_beta_std,
        })
    }

    /// `city`'s intersection density and four-way share over the city and around each block, by
    /// these.
    pub fn measure(&self, city: &StarterCity) -> DesignDensity {
        city.design_measures(self.buffer, self.legs)
    }
}

/// Which of a land's trip ends are heavy: the share of an industrial park's (land use 130),
/// land-use-activity's ITE truck share, and the heavy trip ends a dwelling makes a day, from its
/// QRFM truck rates.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HeavyEnds {
    pub share_130: f64,
    pub per_dwelling: f64,
}

/// The game's heavy vehicles: which trip ends they make, and how they drive, gameplay defaults
/// (`fleet-heavy-length`, `fleet-heavy-desired-speed-ratio`).
#[derive(Debug, Clone, Copy)]
pub struct FleetDefaults {
    pub ends: HeavyEnds,
    pub heavy: IdmParams,
}

impl FleetDefaults {
    /// Reads the game's heavy vehicles from land-use-activity's pack and gameplay-defaults.toml
    /// under `root`, the heavy driver from the micro set `micro` drives by.
    pub fn load(root: &Path, micro: &MicroDefaults) -> Result<Self, String> {
        let (_, defaults) = traffic_design(root)?;
        let lua = pack::load(&root.join("packs/land-use-activity.json")).map_err(|e| e.to_string())?;
        Ok(FleetDefaults {
            ends: HeavyEnds {
                share_130: binding::game_heavy_share_land_use_130(&lua)?.1,
                per_dwelling: binding::game_heavy_ends_a_dwelling(&lua)?.1,
            },
            heavy: binding::game_heavy_driver(micro.idm.1, &defaults)?,
        })
    }
}

/// The truck figures traffic-design holds and its pack leaves out, read around the pack as
/// comparators for [`FleetDefaults`]'s heavy driver (gameplay defaults `heavy-freeway-*`,
/// `heavy-time-headway-order`, `heavy-simulator-*`, `heavy-combination-saturation-headway`,
/// `heavy-car-saturation-headway` and `heavy-semitrailer-*`,
/// [`binding::HeavyDriverComparators`]). Read by nothing in play.
#[derive(Debug, Clone)]
pub struct HeavyComparatorDefaults {
    pub comparators: binding::HeavyDriverComparators,
}

impl HeavyComparatorDefaults {
    /// Reads them from gameplay-defaults.toml and traffic-design's pack under `root`.
    pub fn load(root: &Path) -> Result<Self, String> {
        let (td, defaults) = traffic_design(root)?;
        Ok(HeavyComparatorDefaults { comparators: binding::game_heavy_driver_comparators(&td, &defaults)? })
    }
}

/// The speed falls traffic-design's lane-narrowing mechanism holds for a narrowing a driver
/// feels, read around its pack as comparators (gameplay defaults `narrowing-*`,
/// [`binding::NarrowingComparators`]). Read by nothing in play.
#[derive(Debug, Clone)]
pub struct NarrowingComparatorDefaults {
    pub comparators: binding::NarrowingComparators,
}

impl NarrowingComparatorDefaults {
    /// Reads them from gameplay-defaults.toml and traffic-design's pack under `root`.
    pub fn load(root: &Path) -> Result<Self, String> {
        let (td, defaults) = traffic_design(root)?;
        Ok(NarrowingComparatorDefaults { comparators: binding::game_narrowing_comparators(&td, &defaults)? })
    }
}

/// How the game's streets are built and wear: the AASHTO 1993 design each street's pavement
/// takes for its own traffic, with the id of the set the equation came from, and the ESALs a car
/// and a heavy vehicle bring each time they drive a street's length, from civic-infrastructure's
/// design-ESAL model at the gameplay default `pavement-esal-heavy-factor`. The design's subgrade,
/// reliability, worn-out serviceability, period and growth are gameplay defaults (`pavement-*`).
/// Streets are improved by FHWA HERS's rule from the same pack, at the functional class and
/// period of the gameplay defaults `pavement-hers-functional-class` and
/// `pavement-improvement-period-years`, but for the busiest, which take the class of
/// `pavement-arterial-class` (see [`arterials`](Self::arterials)).
#[derive(Debug, Clone)]
pub struct PavementDefaults {
    pub design: (String, Design),
    pub esal_car: f64,
    pub esal_heavy: f64,
    /// The HERS set's id, the rule for streets not classed arterials, and the years between
    /// its checks.
    pub improvement: (String, Improvement, f64),
    /// The functional class of streets not classed arterials.
    pub class: String,
    /// The arterials' functional class, their rule, and the share of streets classed arterials.
    pub arterial: (String, Improvement, f64),
}

impl PavementDefaults {
    /// Reads the game's pavement design from gameplay-defaults.toml and its equation and truck factors
    /// from civic-infrastructure's pack, under `root`.
    pub fn load(root: &Path) -> Result<Self, String> {
        let (_, defaults) = traffic_design(root)?;
        let ci = pack::load(&root.join("packs/civic-infrastructure.json")).map_err(|e| e.to_string())?;
        let ((_, esal_car), (_, esal_heavy)) = binding::game_esals_per_vehicle(&ci, &defaults)?;
        Ok(PavementDefaults {
            design: binding::game_pavement(&ci, &defaults)?,
            esal_car,
            esal_heavy,
            improvement: binding::game_improvement(&ci, &defaults)?,
            class: defaults.get("pavement-hers-functional-class").and_then(|c| c.as_str()).unwrap_or_default().to_string(),
            arterial: binding::game_arterial_improvement(&ci, &defaults)?,
        })
    }

    /// Which streets are classed arterials, by link id, from each one's ESALs a day: the
    /// arterial share of them, rounded to a whole street, with the most ESALs, ties going to the
    /// lower id.
    pub fn arterials(&self, a_day: &[f64]) -> Vec<bool> {
        let n = (self.arterial.2 * a_day.len() as f64).round() as usize;
        let mut order: Vec<usize> = (0..a_day.len()).collect();
        order.sort_by(|&i, &j| a_day[j].total_cmp(&a_day[i]));
        let mut out = vec![false; a_day.len()];
        order.into_iter().take(n).for_each(|i| out[i] = true);
        out
    }

    /// The functional class and the improvement rule of an arterial street or another.
    pub fn rule(&self, arterial: bool) -> (&str, &Improvement) {
        if arterial {
            (&self.arterial.0, &self.arterial.1)
        } else {
            (&self.class, &self.improvement.1)
        }
    }

    /// The improvements a street carrying `a_day` ESALs a day gets over `years` on the pavement
    /// designed for `design` ESALs a day, each with the years from new at which it is done: its
    /// class's rule, an arterial's or another's, checked a period at a time, every day of the
    /// year carrying `a_day`.
    pub fn improvements(&self, design: f64, a_day: f64, arterial: bool, years: f64) -> Vec<(f64, Treatment)> {
        self.improvements_raising(design, a_day, arterial, years, 0.0)
    }

    /// [`improvements`](Self::improvements), with the structural number raised at each
    /// improvement to at least `sn_floor`, as HERS's Eq. 4.1 would raise it
    /// ([`sim_core::pavement::Improvement::over_raising`]). The game raises nothing; the street
    /// redesign probe reads what the rule the pack holds would do.
    pub fn improvements_raising(&self, design: f64, a_day: f64, arterial: bool, years: f64, sn_floor: f64) -> Vec<(f64, Treatment)> {
        let ((_, rule), period) = (self.rule(arterial), self.improvement.2);
        let periods = (years / period).ceil() as usize;
        let done = rule.over_raising(&self.design.1.pavement(design), a_day * 365.0 * period, periods, sn_floor);
        done.into_iter().map(|(n, t)| (n as f64 * period, t)).collect()
    }
}

/// HERS's thickening at an improvement, from civic-infrastructure's pack for the street redesign
/// probe and nothing in play: Eq. 4.1's coefficients and Table 4-9's thicknesses from the pack's
/// HERS set, the thicknesses gameplay defaults (`pavement-hers-thickness-*`) until the set
/// carried them from 6024615 ([`binding::HersThickness`]), with the set's id. The game's improvements leave the structural
/// number as it was ([`PavementDefaults::improvements`]); what the rule would do to the city's
/// streets is [`Game::improvements_raising`].
#[derive(Debug, Clone)]
pub struct ThicknessDefaults {
    pub set: String,
    pub rule: binding::HersThickness,
}

impl ThicknessDefaults {
    /// Reads the thicknesses from gameplay-defaults.toml and the coefficients from
    /// civic-infrastructure's pack, under `root`.
    pub fn load(root: &Path) -> Result<Self, String> {
        let (_, defaults) = traffic_design(root)?;
        let ci = pack::load(&root.join("packs/civic-infrastructure.json")).map_err(|e| e.to_string())?;
        let (set, rule) = binding::game_hers_thickness(&ci, &defaults)?;
        Ok(ThicknessDefaults { set, rule })
    }
}

/// What the game's street improvements cost: HERS-ST's national averages a lane-mile from
/// civic-infrastructure's pack, resurfacing and reconstruction for the cost class of each
/// street's functional class (see [`PavementDefaults::rule`]), at the urban area size of the
/// gameplay default `street-cost-urban-area-size`. In dollars of the price year, never another's.
#[derive(Debug, Clone)]
pub struct StreetCostDefaults {
    /// The urban area size the costs are read at.
    pub size: String,
    /// The costs' price year.
    pub year: u16,
    /// Resurfacing and reconstructing a lane-metre of a street not classed an arterial, each with
    /// its cost's node.
    pub collector: [binding::Picked; 2],
    /// The same for an arterial.
    pub arterial: [binding::Picked; 2],
}

impl StreetCostDefaults {
    /// Reads the game's street costs from gameplay-defaults.toml and civic-infrastructure's pack,
    /// under `root`, for the functional classes `p` gives its streets.
    pub fn load(root: &Path, p: &PavementDefaults) -> Result<Self, String> {
        let (_, defaults) = traffic_design(root)?;
        let ci = pack::load(&root.join("packs/civic-infrastructure.json")).map_err(|e| e.to_string())?;
        let (year, collector) = binding::game_street_costs(&ci, &defaults, &p.class)?;
        let (arterial_year, arterial) = binding::game_street_costs(&ci, &defaults, &p.arterial.0)?;
        if arterial_year != year {
            return Err(format!("the collectors' costs are in {year} dollars and the arterials' in {arterial_year}'s"));
        }
        let size = defaults.get("street-cost-urban-area-size").and_then(|c| c.as_str()).unwrap_or_default().to_string();
        Ok(StreetCostDefaults { size, year, collector, arterial })
    }

    /// What treatment `t` costs a lane-metre on an arterial or another street, in dollars of the
    /// price year.
    pub fn per_lane_metre(&self, arterial: bool, t: Treatment) -> f64 {
        let costs = if arterial { &self.arterial } else { &self.collector };
        costs[match t {
            Treatment::Resurface => 0,
            Treatment::Reconstruct => 1,
        }]
        .1
    }
}

/// How the game's water mains break as they age: Shamir and Howard's exponential model from
/// civic-infrastructure's pack, each main breaking `initial` times a kilometre a year when laid
/// (gameplay default `water-main-initial-break-rate`), its rate growing by its own coefficient
/// drawn uniformly over the pack's range for a (`water-main-break-coefficient-draw`), and
/// `age` years old when the city is founded (`water-main-age-at-founding`).
#[derive(Debug, Clone)]
pub struct WaterDefaults {
    /// The Shamir and Howard set's id.
    pub set: String,
    /// Breaks a kilometre a year when a main is laid.
    pub initial: f64,
    /// The range a main's a is drawn over, a year.
    pub a: (f64, f64),
    /// A main's age when the city is founded, years.
    pub age: f64,
}

impl WaterDefaults {
    /// Reads the game's water mains from gameplay-defaults.toml and the range for a from
    /// civic-infrastructure's pack, under `root`.
    pub fn load(root: &Path) -> Result<Self, String> {
        let (_, defaults) = traffic_design(root)?;
        let ci = pack::load(&root.join("packs/civic-infrastructure.json")).map_err(|e| e.to_string())?;
        let (set, initial, a, age) = binding::game_water_mains(&ci, &defaults)?;
        Ok(WaterDefaults { set, initial, a, age })
    }
}

/// The held fits of Shamir and Howard's model, read around civic-infrastructure's pack as
/// comparators for [`WaterDefaults`] (gameplay defaults `water-main-n0-cast-iron-1961-71`,
/// `water-main-a-cast-iron-1961-71`, `water-main-n0-ductile-iron-1972-77`,
/// `water-main-a-ductile-iron-1972-77` and `water-main-n0-at-age-zero`,
/// [`binding::MainBreakFits`]). Read by nothing in play.
#[derive(Debug, Clone)]
pub struct MainBreakFitDefaults {
    pub fits: binding::MainBreakFits,
}

impl MainBreakFitDefaults {
    /// Reads them from gameplay-defaults.toml and civic-infrastructure's pack under `root`.
    pub fn load(root: &Path) -> Result<Self, String> {
        let (_, defaults) = traffic_design(root)?;
        let ci = pack::load(&root.join("packs/civic-infrastructure.json")).map_err(|e| e.to_string())?;
        Ok(MainBreakFitDefaults { fits: binding::game_main_break_fits(&ci, &defaults)? })
    }
}

/// A water main under one block of street, both its links, one each way.
#[derive(Debug, Clone, PartialEq)]
pub struct Main {
    /// The block's links, the lower id first.
    pub links: [LinkId; 2],
    pub km: f64,
    pub rate: BreakRate,
    /// Its age when the city is founded, years.
    pub age: f64,
}

impl Main {
    /// Breaks expected in the main over the city's years `from` to `to`, counted from its
    /// founding.
    pub fn breaks(&self, from: f64, to: f64) -> f64 {
        self.km * self.rate.between(self.age + from, self.age + to)
    }

    /// Breaks a year the main is expected to have in the city's year `year`.
    pub fn rate_in(&self, year: f64) -> f64 {
        self.km * self.rate.at(self.age + year)
    }

    /// The city's years in `0..years` at which the main is replaced as `r` renews mains.
    pub fn replacements(&self, r: &MainRenewalDefaults, years: f64) -> Vec<f64> {
        self.rate.replacements(self.age, r.replace_at, years)
    }

    /// Breaks expected in the main over the city's years `from` to `to`, replaced as `r` renews
    /// mains.
    pub fn breaks_replaced(&self, r: &MainRenewalDefaults, from: f64, to: f64) -> f64 {
        self.km * self.rate.between_replaced(self.age, r.replace_at, from, to)
    }
}

/// How the game renews its water mains: each is replaced when its breaks a kilometre a year
/// reach the gameplay default `water-main-replacement-break-rate`, by a main that wears as it
/// did from new, at the cost a metre of civic-infrastructure's lifecycle cost
/// `water-main-replacement-cost` for the key `water-main-replacement-cost-key`. In dollars of
/// the price year, never another's.
#[derive(Debug, Clone)]
pub struct MainRenewalDefaults {
    /// Breaks a kilometre a year at which a main is replaced.
    pub replace_at: f64,
    /// The cost's price year.
    pub year: u16,
    /// The cost a metre of main, with its node.
    pub cost: binding::Picked,
    /// The key the cost is read at.
    pub key: String,
}

impl MainRenewalDefaults {
    /// Reads the game's renewal of mains laid at `w`'s rate from gameplay-defaults.toml and
    /// civic-infrastructure's pack, under `root`.
    pub fn load(root: &Path, w: &WaterDefaults) -> Result<Self, String> {
        let (_, defaults) = traffic_design(root)?;
        let ci = pack::load(&root.join("packs/civic-infrastructure.json")).map_err(|e| e.to_string())?;
        let (replace_at, year, cost) = binding::game_main_renewal(&ci, &defaults, w.initial)?;
        let key = defaults.get("water-main-replacement-cost-key").and_then(|c| c.as_str()).unwrap_or_default().to_string();
        Ok(MainRenewalDefaults { replace_at, year, cost, key })
    }
}

/// What the game's water utility bills: each dwelling has `accounts` accounts (gameplay default
/// `water-accounts-per-dwelling`), each on a meter of the size `water-meter-size` and using
/// `used` m³ a month (the volume rate's design point `billed_water_usage`), billed at civic-infrastructure's fixed charge
/// and volumetric blocks. In dollars of the rates' year, never another's: not the year of
/// [`MainRenewalDefaults`]'s cost.
#[derive(Debug, Clone)]
pub struct WaterChargeDefaults {
    /// The rates' year.
    pub year: u16,
    pub tariff: sim_core::tariff::Tariff,
    /// The fixed charge's node and the volumetric rate's.
    pub nodes: [String; 2],
    /// What an account uses a month, m³.
    pub used: f64,
    /// Accounts a dwelling.
    pub accounts: f64,
}

impl WaterChargeDefaults {
    /// Reads the game's water charge from gameplay-defaults.toml and civic-infrastructure's pack,
    /// under `root`.
    pub fn load(root: &Path) -> Result<Self, String> {
        let (_, defaults) = traffic_design(root)?;
        let ci = pack::load(&root.join("packs/civic-infrastructure.json")).map_err(|e| e.to_string())?;
        let (year, tariff, nodes, used, accounts) = binding::game_water_charge(&ci, &defaults)?;
        Ok(WaterChargeDefaults { year, tariff, nodes, used, accounts })
    }

    /// One account's bill a year, in dollars of [`year`](Self::year).
    pub fn account_year(&self) -> f64 {
        12.0 * self.tariff.monthly_bill(self.used)
    }

    /// One account's bill a year were it to use `used` m³ every month.
    pub fn account_year_at(&self, used: f64) -> f64 {
        12.0 * self.tariff.monthly_bill(used)
    }

    /// One account's bill a year over `months`, each month's use in m³: the sum of the months'
    /// bills, which is [`account_year_at`](Self::account_year_at) the mean only while every month
    /// lies in one block, the bill being linear within a block and convex across them.
    pub fn year_of(&self, months: &[f64; 12]) -> f64 {
        months.iter().map(|&u| self.tariff.monthly_bill(u)).sum()
    }

    /// The service charge's share of one account's bill a month at `used` m³.
    pub fn fixed_share_at(&self, used: f64) -> f64 {
        self.tariff.fixed / self.tariff.monthly_bill(used)
    }

    /// The bill a year of `dwellings` dwellings' use, `used` m³ a month each, pooled on one account
    /// whose service charge is `fixed` a month: the blocks run over the pooled use, as a
    /// master-metered building's would, and the one service charge is that of its meter.
    pub fn pooled_year(&self, dwellings: f64, used: f64, fixed: f64) -> f64 {
        12.0 * sim_core::tariff::Tariff { fixed, blocks: self.tariff.blocks.clone() }.monthly_bill(dwellings * used)
    }
}

/// What shapes a water bill beyond the one use the game bills, from civic-infrastructure's pack as
/// comparators for [`WaterChargeDefaults`] (the design points `billed_sewer_volume` and
/// `fixed_revenue_target`, [`binding::WaterUseShape`]). Read by nothing in play.
#[derive(Debug, Clone)]
pub struct WaterUseShapeDefaults {
    pub shape: binding::WaterUseShape,
}

impl WaterUseShapeDefaults {
    /// Reads them from gameplay-defaults.toml and civic-infrastructure's pack under `root`.
    pub fn load(root: &Path) -> Result<Self, String> {
        let (_, defaults) = traffic_design(root)?;
        let ci = pack::load(&root.join("packs/civic-infrastructure.json")).map_err(|e| e.to_string())?;
        Ok(WaterUseShapeDefaults { shape: binding::game_water_use_shape(&ci, &defaults)? })
    }
}

/// What the game's property tax levies: civic-infrastructure's ad-valorem rate on the value of
/// each dwelling, read from the line of urban-land-markets' pack that gameplay default
/// `property-tax-base` names, and on each square metre of floor for work, read from the lines
/// `office-floor-value` and `retail-floor-value` name. Each in dollars of its value's year, never
/// another's: not the rate's fiscal year, which has no price level, nor the year of the water
/// charge or of any cost.
#[derive(Debug, Clone)]
pub struct PropertyTaxDefaults {
    /// Tax a dollar of value.
    pub rate: f64,
    /// A dwelling's taxable value, in dollars of [`year`](Self::year).
    pub value: f64,
    /// The value's price year.
    pub year: u16,
    /// The rate's node and the value's.
    pub nodes: [String; 2],
    /// What floor for work is valued at.
    pub work: WorkFloorValues,
}

/// What floor for work is taxed on: the roll's appraised value a square metre of gross floor,
/// land and building together, for an office and for a shop, in dollars of one year. A land use
/// of the 700s, ITE's offices, is valued at the office line, one of the 800s, its retail, at the
/// retail line, and any other floor for work at nothing, as all of it was before the pack
/// carried a value.
#[derive(Debug, Clone)]
pub struct WorkFloorValues {
    /// An office's value a m² of floor, in dollars of [`year`](Self::year).
    pub office: f64,
    /// A shop's value a m² of floor, in dollars of [`year`](Self::year).
    pub retail: f64,
    /// The values' price year.
    pub year: u16,
    /// The office value's node and the retail value's.
    pub nodes: [String; 2],
}

impl WorkFloorValues {
    /// What a m² of floor in `land_use` is valued at, in dollars of [`year`](Self::year): the
    /// office line for a use of the 700s, the retail line for one of the 800s, nothing otherwise.
    pub fn a_square_metre(&self, land_use: &str) -> f64 {
        match land_use.as_bytes().first() {
            Some(b'7') => self.office,
            Some(b'8') => self.retail,
            _ => 0.0,
        }
    }
}

impl PropertyTaxDefaults {
    /// Reads the game's property tax from gameplay-defaults.toml and the civic-infrastructure and
    /// urban-land-markets packs, under `root`.
    pub fn load(root: &Path) -> Result<Self, String> {
        let (_, defaults) = traffic_design(root)?;
        let ci = pack::load(&root.join("packs/civic-infrastructure.json")).map_err(|e| e.to_string())?;
        let ulm = pack::load(&root.join("packs/urban-land-markets.json")).map_err(|e| e.to_string())?;
        let (rate, rate_node, value, year, value_node) = binding::game_property_tax(&ci, &ulm, &defaults)?;
        let (office, office_node, retail, retail_node, work_year) = binding::game_work_floor_values(&ulm, &defaults)?;
        let work = WorkFloorValues { office, retail, year: work_year, nodes: [office_node, retail_node] };
        Ok(PropertyTaxDefaults { rate, value, year, nodes: [rate_node, value_node], work })
    }

    /// One dwelling's tax a year, in dollars of [`year`](Self::year).
    pub fn dwelling_year(&self) -> f64 {
        self.rate * self.value
    }
}

/// What the game's development levy is charged on: what building a dwelling costs, read from
/// the cost line of urban-land-markets' pack that gameplay default `levy-dwelling-cost` names,
/// in dollars of its year. The levy is a share of it.
#[derive(Debug, Clone)]
pub struct LevyDefaults {
    /// What building a dwelling costs, in dollars of [`year`](Self::year).
    pub cost: f64,
    /// The cost's price year.
    pub year: u16,
    /// The cost's node.
    pub node: String,
}

impl LevyDefaults {
    /// Reads it from gameplay-defaults.toml and urban-land-markets' pack under `root`.
    pub fn load(root: &Path) -> Result<Self, String> {
        let (_, defaults) = traffic_design(root)?;
        let ulm = pack::load(&root.join("packs/urban-land-markets.json")).map_err(|e| e.to_string())?;
        let (cost, year, node) = binding::game_levy_cost(&ulm, &defaults)?;
        Ok(LevyDefaults { cost, year, node })
    }
}

/// What carries the city's dollars between price years: the price index series of
/// civic-infrastructure's pack that gameplay default `ledger-price-index` names, and the last
/// year it prints, into whose dollars every account is carried. A dollar of year `y` is carried
/// by the series' value in that year over its value in `y`. The series is the corpus's; the
/// carrying, and which series carries the ledger, are the game's.
#[derive(Debug, Clone)]
pub struct PriceCarry {
    pub series: pack::PriceIndex,
    /// The year carried to, the last the series prints.
    pub to: u16,
}

impl PriceCarry {
    /// Reads it from gameplay-defaults.toml and civic-infrastructure's pack under `root`.
    pub fn load(root: &Path) -> Result<Self, String> {
        let (_, defaults) = traffic_design(root)?;
        let ci = pack::load(&root.join("packs/civic-infrastructure.json")).map_err(|e| e.to_string())?;
        let series = binding::game_ledger_index(&ci, &defaults)?;
        let to = series
            .values
            .iter()
            .filter_map(|v| v.year.parse::<u16>().ok())
            .max()
            .ok_or_else(|| format!("{} prints no year", series.node))?;
        Ok(PriceCarry { series, to })
    }

    /// `amount` dollars of `year` in dollars of [`to`](Self::to), or `None` if the series
    /// prints no value for `year`; no year is filled in.
    pub fn carry(&self, amount: f64, year: u16) -> Option<f64> {
        let at = |y: u16| self.series.get(&y.to_string());
        Some(amount * at(self.to)? / at(year)?)
    }

    /// The series' note on the year carried to, if it has one.
    pub fn note(&self) -> Option<&str> {
        self.series.values.iter().find(|v| v.year == self.to.to_string()).and_then(|v| v.note.as_deref())
    }
}

/// What `lines` spend and take in a year, each carried by `c` into its year's dollars and summed,
/// or `None` if any line's price year is one the series does not print.
pub fn carried(lines: &[BudgetLine], c: &PriceCarry) -> Option<(f64, f64)> {
    let sum = |side| lines.iter().filter(|l| l.side == side).map(|l| c.carry(l.a_year, l.year)).sum::<Option<f64>>();
    Some((sum(Side::Spends)?, sum(Side::Takes)?))
}

/// How a year is read from a price index series that prints quarters, gameplay default
/// `quarterly-index-year`, from gameplay-defaults.toml under `root`.
pub fn index_year_rule(root: &Path) -> Result<binding::QuarterlyYear, String> {
    let (_, defaults) = traffic_design(root)?;
    binding::game_quarterly_index_year(&defaults)
}

/// A series' value for `year` in the game's reading, with how many printed values it rests on:
/// the one an annual-average or January series prints; for a quarterly series the quarters it
/// prints for the year, by `rule` their mean, fewer than four being a part of the year, which the
/// count says. The series is the corpus's, and holds no year's value for a quarterly one; reading
/// one from it is the game's step, read by nothing in play. A monthly series is not read. `None`
/// where the series prints nothing for the year; no year is filled in.
pub fn index_year(series: &pack::PriceIndex, year: u16, rule: binding::QuarterlyYear) -> Option<(f64, usize)> {
    match series.period {
        pack::IndexPeriod::AnnualAverage | pack::IndexPeriod::January => series.get(&year.to_string()).map(|v| (v, 1)),
        pack::IndexPeriod::Quarterly => {
            let binding::QuarterlyYear::Mean = rule;
            let prefix = format!("{year}-Q");
            let quarters: Vec<f64> = series.values.iter().filter(|v| v.year.starts_with(&prefix)).map(|v| v.value).collect();
            (!quarters.is_empty()).then(|| (quarters.iter().sum::<f64>() / quarters.len() as f64, quarters.len()))
        }
        pack::IndexPeriod::Monthly => None,
    }
}

/// `amount` dollars of `from` in dollars of `to` by `series`, each year read by [`index_year`],
/// with how many printed values the two years rest on, or `None` where the series prints nothing
/// for either.
pub fn carry_by(series: &pack::PriceIndex, rule: binding::QuarterlyYear, amount: f64, from: u16, to: u16) -> Option<(f64, usize, usize)> {
    let (a, of_from) = index_year(series, from, rule)?;
    let (b, of_to) = index_year(series, to, rule)?;
    Some((amount * b / a, of_from, of_to))
}

/// What building a street takes: the game days its works last before it opens (gameplay
/// default `street-construction-days`), here in seconds, what a lane-metre of through lane
/// costs, with its price year: the new construction a mile that `street-build-cost` names in
/// civic-infrastructure's pack, a cross-section of [`BUILT_STREET_LANES`] lanes, spread over
/// them; the least distance between the junctions a street built by points may make, m (gameplay
/// default `least-junction-spacing`); and the least angle at which it may meet another, degrees
/// (gameplay default `least-meeting-angle`).
#[derive(Debug, Clone, Copy)]
pub struct StreetBuildingDefaults {
    pub construction: f64,
    /// The cost's price year.
    pub year: u16,
    /// Dollars of the price year a lane-metre of through lane.
    pub per_lane_metre: f64,
    /// The least distance, m, between a junction a street built by points makes and the next
    /// along any street it meets.
    pub least_spacing: f64,
    /// The least angle, degrees, between a street built by points and any street it meets.
    pub least_angle: f64,
}

/// The lanes of the cross-section `street-build-cost` names, FDOT's two-lane undivided arterial,
/// over which its price a metre of street is spread.
pub const BUILT_STREET_LANES: f64 = 2.0;

impl StreetBuildingDefaults {
    /// Reads both from gameplay-defaults.toml and civic-infrastructure's pack, under `root`.
    pub fn load(root: &Path) -> Result<Self, String> {
        let (_, defaults) = traffic_design(root)?;
        let ci = pack::load(&root.join("packs/civic-infrastructure.json")).map_err(|e| e.to_string())?;
        let id = "street-construction-days";
        let days = defaults.get(id).and_then(|c| c.as_f64()).ok_or_else(|| format!("gameplay-defaults.toml has no {id}"))?;
        if !(days > 0.0 && days.is_finite()) {
            return Err(format!("{id} is {days}; it must be more than 0"));
        }
        let (year, (_, per_metre)) = binding::game_street_build_cost(&ci, &defaults)?;
        let id = "least-junction-spacing";
        let least_spacing = defaults.get(id).and_then(|c| c.as_f64()).ok_or_else(|| format!("gameplay-defaults.toml has no {id}"))?;
        if !(least_spacing >= 0.0 && least_spacing.is_finite()) {
            return Err(format!("{id} is {least_spacing}; it must be 0 or more"));
        }
        let id = "least-meeting-angle";
        let least_angle = defaults.get(id).and_then(|c| c.as_f64()).ok_or_else(|| format!("gameplay-defaults.toml has no {id}"))?;
        if !(0.0..=90.0).contains(&least_angle) {
            return Err(format!("{id} is {least_angle}°; it must be between 0 and 90"));
        }
        Ok(StreetBuildingDefaults {
            construction: days * 86400.0,
            year,
            per_lane_metre: per_metre / BUILT_STREET_LANES,
            least_spacing,
            least_angle,
        })
    }

    /// The limits a street built by points is held to: the least spacing and the least angle.
    pub fn limits(&self) -> StreetLimits {
        StreetLimits { least_spacing: self.least_spacing, least_angle: self.least_angle }
    }
}

/// What a cordon charge takes: the days a year it is levied (gameplay default
/// `cordon-charge-days-a-year`), each a day of the game's trips, and the price year of its
/// money, Model 26W's, read from the model's units.
#[derive(Debug, Clone)]
pub struct CordonDefaults {
    pub days: f64,
    pub year: u16,
}

impl CordonDefaults {
    /// Reads the days from gameplay-defaults.toml and the year from travel-demand's pack, under
    /// `root`.
    pub fn load(root: &Path) -> Result<Self, String> {
        let (_, defaults) = traffic_design(root)?;
        let td = pack::load(&root.join("packs/travel-demand.json")).map_err(|e| e.to_string())?;
        Ok(CordonDefaults { days: binding::game_cordon_days(&defaults)?, year: binding::work_mode_choice_price_year(&td, &defaults)? })
    }
}

/// Everything the game's budget reads: its streets' improvements and their costs, its mains and
/// their renewal, its water charge, its property tax and its cordon charge.
#[derive(Debug, Clone)]
pub struct BudgetDefaults {
    pub pavement: PavementDefaults,
    pub streets: StreetCostDefaults,
    pub water: WaterDefaults,
    pub renewal: MainRenewalDefaults,
    pub charges: WaterChargeDefaults,
    pub tax: PropertyTaxDefaults,
    pub cordon: CordonDefaults,
    /// What prices the dwellings the tax is levied on.
    pub development: DevelopmentDefaults,
}

impl BudgetDefaults {
    /// Reads each from gameplay-defaults.toml and the packs, under `root`.
    pub fn load(root: &Path) -> Result<Self, String> {
        let pavement = PavementDefaults::load(root)?;
        let streets = StreetCostDefaults::load(root, &pavement)?;
        let water = WaterDefaults::load(root)?;
        let renewal = MainRenewalDefaults::load(root, &water)?;
        let charges = WaterChargeDefaults::load(root)?;
        let tax = PropertyTaxDefaults::load(root)?;
        let cordon = CordonDefaults::load(root)?;
        let development = DevelopmentDefaults::load(root)?;
        Ok(BudgetDefaults { pavement, streets, water, renewal, charges, tax, cordon, development })
    }
}

/// Whether a line of the budget is money the city spends or takes in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
    Spends,
    Takes,
}

/// One line of the city's budget: what it spends or takes in a year, in dollars of the line's own
/// price year, with the nodes its prices come from.
#[derive(Debug, Clone, PartialEq)]
pub struct BudgetLine {
    pub label: &'static str,
    pub side: Side,
    /// The price year of its dollars.
    pub year: u16,
    /// Dollars a year.
    pub a_year: f64,
    pub nodes: Vec<String>,
}

/// The total surface of `surfaces`, each an area, m², with its albedo, and their albedo weighted
/// by area, or 0 over no surface.
pub fn mean_albedo(surfaces: &[(f64, f64)]) -> (f64, f64) {
    let area: f64 = surfaces.iter().map(|&(m2, _)| m2).sum();
    let reflected: f64 = surfaces.iter().map(|&(m2, albedo)| m2 * albedo).sum();
    (area, if area > 0.0 { reflected / area } else { 0.0 })
}

/// The budget's totals by price year, earliest first: what is spent and what is taken in a year,
/// each summed only over lines in that year's dollars. [`carried`] sums them across years.
pub fn by_price_year(lines: &[BudgetLine]) -> Vec<(u16, f64, f64)> {
    let mut years: Vec<u16> = lines.iter().map(|l| l.year).collect();
    years.sort_unstable();
    years.dedup();
    years
        .into_iter()
        .map(|y| {
            let sum = |side| lines.iter().filter(|l| l.year == y && l.side == side).map(|l| l.a_year).fold(0.0, |s, a| s + a);
            (y, sum(Side::Spends), sum(Side::Takes))
        })
        .collect()
}

/// How fast the city's ledger runs: the budget years a game day stands for (gameplay default
/// `ledger-years-per-game-day`).
#[derive(Debug, Clone, Copy)]
pub struct LedgerDefaults {
    pub years_per_day: f64,
}

impl LedgerDefaults {
    /// Reads it from gameplay-defaults.toml under `root`.
    pub fn load(root: &Path) -> Result<Self, String> {
        let (_, defaults) = traffic_design(root)?;
        let id = "ledger-years-per-game-day";
        let years = defaults.get(id).and_then(|c| c.as_f64()).ok_or_else(|| format!("gameplay-defaults.toml has no {id}"))?;
        if !(years > 0.0 && years.is_finite()) {
            return Err(format!("{id} is {years}; it must be more than 0"));
        }
        Ok(LedgerDefaults { years_per_day: years })
    }
}

/// How the city borrows: whenever the ledger's accounts carried by `carry` are below nothing
/// it owes the shortfall, in the carried year's dollars, and pays interest on it at `rate` a
/// budget year (gameplay default `ledger-borrowing-rate`), booked to that year's account; a
/// build is refused that would leave it owing more than `limit` budget years of its takings,
/// carried (`ledger-debt-limit-years`).
#[derive(Debug, Clone)]
pub struct BorrowingDefaults {
    pub carry: PriceCarry,
    pub rate: f64,
    pub limit: f64,
}

impl BorrowingDefaults {
    /// Reads it from gameplay-defaults.toml and civic-infrastructure's pack under `root`.
    pub fn load(root: &Path) -> Result<Self, String> {
        let (_, defaults) = traffic_design(root)?;
        let read = |id: &str| {
            let v = defaults.get(id).and_then(|c| c.as_f64()).ok_or_else(|| format!("gameplay-defaults.toml has no {id}"))?;
            if !(v >= 0.0 && v.is_finite()) {
                return Err(format!("{id} is {v}; it must be 0 or more"));
            }
            Ok(v)
        };
        Ok(BorrowingDefaults {
            carry: PriceCarry::load(root)?,
            rate: read("ledger-borrowing-rate")?,
            limit: read("ledger-debt-limit-years")?,
        })
    }
}

/// Fort Worth's property tax rate split and cap, from civic-infrastructure's pack as comparators
/// for what the city's ledger pays on its debt (the rate line's design points `general_operating`,
/// `debt_service` and `charter_cap`, [`binding::DebtServiceRates`]), with
/// the carrier its debt is reckoned in.
#[derive(Debug, Clone)]
pub struct DebtServiceDefaults {
    pub rates: binding::DebtServiceRates,
    pub carry: PriceCarry,
}

/// What the city's ledger paid on its debt over its latest closed budget year, in the carried
/// year's dollars, beside its levy: the interest booked, the principal paid down, what the
/// property tax lines ([`TAX_LABELS`]) take a year carried as the lines stand, and what every
/// line spends a year carried.
#[derive(Debug, Clone, PartialEq)]
pub struct DebtServiceYear {
    /// The budget year closed, counted from 1.
    pub year: usize,
    pub interest: f64,
    pub principal: f64,
    pub levy: f64,
    pub spends: f64,
}

impl DebtServiceYear {
    /// The debt service: interest and principal together.
    pub fn service(&self) -> f64 {
        self.interest + self.principal
    }

    /// The debt service as a share of the levy, or NaN over no levy.
    pub fn share_of_levy(&self) -> f64 {
        self.service() / self.levy
    }

    /// The debt service as a rate on the taxable base, given the levy's rate on it, in the same
    /// unit: the part of the rate that paid the debt, as Fort Worth's $0.1475 is of its $0.6725.
    pub fn as_rate(&self, levy_rate: f64) -> f64 {
        self.share_of_levy() * levy_rate
    }

    /// The rate on the taxable base that the lines' spending and the debt service together would
    /// take, given the levy's rate, in the same unit: what a cap on the whole rate is read against.
    pub fn covering_rate(&self, levy_rate: f64) -> f64 {
        (self.spends + self.service()) / self.levy * levy_rate
    }
}

impl DebtServiceDefaults {
    /// Reads them from gameplay-defaults.toml and civic-infrastructure's pack under `root`.
    pub fn load(root: &Path) -> Result<Self, String> {
        let (_, defaults) = traffic_design(root)?;
        let ci = pack::load(&root.join("packs/civic-infrastructure.json")).map_err(|e| e.to_string())?;
        Ok(DebtServiceDefaults { rates: binding::game_debt_service_rates(&ci, &defaults)?, carry: PriceCarry::load(root)? })
    }

    /// What `l` paid on its debt over its latest closed budget year, beside its levy and its
    /// spending as its lines stand, in the carried year's dollars; `None` before a budget year
    /// has closed, if `l` does not borrow or if a line's year is not carried.
    pub fn read(&self, l: &Ledger) -> Option<DebtServiceYear> {
        let (interest, principal) = l.debt_service()?;
        let levy = l
            .lines()
            .iter()
            .filter(|x| x.side == Side::Takes && TAX_LABELS.contains(&x.label))
            .map(|x| self.carry.carry(x.a_year, x.year))
            .sum::<Option<f64>>()?;
        let spends = carried(l.lines(), &self.carry)?.0;
        Some(DebtServiceYear { year: l.closes().len(), interest, principal, levy, spends })
    }
}

/// Fort Worth's PAYGo portion of its property tax rate and the most it could put on a lane-mile
/// of street a year, as comparators for what the city's budget spends on its streets: the rate
/// line's design point `paygo` from civic-infrastructure's pack and the gameplay default
/// `street-paygo-per-lane-mile` read around it ([`binding::StreetRevenueRates`]), with the carrier the budget is
/// reckoned in.
#[derive(Debug, Clone)]
pub struct StreetRevenueDefaults {
    pub rates: binding::StreetRevenueRates,
    pub carry: PriceCarry,
}

/// What the city's budget spends on its streets a year, in the carried year's dollars, beside its
/// levy: the [`STREET_LINE`]'s spending carried, what the property tax lines ([`TAX_LABELS`])
/// take a year carried as the lines stand, and the lane-metres of street the city has.
#[derive(Debug, Clone, PartialEq)]
pub struct StreetRevenue {
    pub streets: f64,
    pub levy: f64,
    pub lane_metres: f64,
}

impl StreetRevenue {
    /// The streets' spending as a share of the levy, or NaN over no levy.
    pub fn share_of_levy(&self) -> f64 {
        self.streets / self.levy
    }

    /// The streets' spending as a rate on the taxable base, given the levy's rate on it, in the
    /// same unit: the part of the rate that would pay for the streets, as Fort Worth's $0.0725 is
    /// of its $0.6725.
    pub fn as_rate(&self, levy_rate: f64) -> f64 {
        self.share_of_levy() * levy_rate
    }

    /// What a portion of the levy taking `share` of it would raise a year on the city's base.
    pub fn portion_raises(&self, share: f64) -> f64 {
        share * self.levy
    }

    /// The streets' spending a lane-metre a year, or NaN over no street.
    pub fn per_lane_metre(&self) -> f64 {
        self.streets / self.lane_metres
    }
}

impl StreetRevenueDefaults {
    /// Reads them from gameplay-defaults.toml and civic-infrastructure's pack under `root`.
    pub fn load(root: &Path) -> Result<Self, String> {
        let (_, defaults) = traffic_design(root)?;
        let ci = pack::load(&root.join("packs/civic-infrastructure.json")).map_err(|e| e.to_string())?;
        Ok(StreetRevenueDefaults { rates: binding::game_street_revenue(&ci, &defaults)?, carry: PriceCarry::load(root)? })
    }

    /// What `lines`, a budget's, spend on the streets a year beside the levy, in the carried
    /// year's dollars, over `lane_metres` of street ([`Game::lane_metres`] summed); `None` if the
    /// lines have no street line or a line's year is not carried.
    pub fn read(&self, lines: &[BudgetLine], lane_metres: f64) -> Option<StreetRevenue> {
        let carry = |side, label: &str| {
            lines.iter().filter(|x| x.side == side && x.label == label).map(|x| self.carry.carry(x.a_year, x.year)).sum::<Option<f64>>()
        };
        lines.iter().find(|x| x.label == STREET_LINE)?;
        let streets = carry(Side::Spends, STREET_LINE)?;
        let levy = TAX_LABELS.iter().map(|l| carry(Side::Takes, l)).sum::<Option<f64>>()?;
        Some(StreetRevenue { streets, levy, lane_metres })
    }
}

/// A one-off entry in the [`Ledger`]: what it was for, its price year, its dollars, positive
/// if taken and negative if spent, and the game time it was entered at, s.
#[derive(Debug, Clone, PartialEq)]
pub struct LedgerEntry {
    pub label: &'static str,
    pub year: u16,
    pub amount: f64,
    pub time: f64,
}

/// The city's running accounts, one for each price year, each opened at nothing. Each line of
/// the budget books its year's dollars to its price year's account over the game time a budget
/// year stands for, as the game's time passes, and building streets is charged to their costs'
/// price year as its works start. No account is summed with another, but
/// [`carried`](Ledger::carried) gives them carried into one year's dollars by a price index.
/// Demolishing a street, or stopping its works, gives nothing back. Once it
/// [borrows](Ledger::borrow), it pays interest on what its carried accounts fall short of
/// nothing and refuses a build past its limit.
#[derive(Debug, Clone)]
pub struct Ledger {
    lines: Vec<BudgetLine>,
    /// The price year of building streets and the dollars a lane-metre of through lane costs in
    /// it.
    building: (u16, f64),
    /// Budget years a second of game time.
    rate: f64,
    accounts: Vec<(u16, f64)>,
    entries: Vec<LedgerEntry>,
    /// The game time booked, s.
    run: f64,
    /// How it borrows, if it does, and the interest it has paid, in the carried year's dollars.
    borrowing: Option<(BorrowingDefaults, f64)>,
    /// The principal it has paid down, in the carried year's dollars: what it owed fell by over
    /// each booking, counting a rise as nothing.
    principal: f64,
    /// Each price year's balance as each whole budget year booked closed.
    closes: Vec<Vec<(u16, f64)>>,
    /// The interest paid and the principal paid down by each close, in the carried year's
    /// dollars.
    paid: Vec<(f64, f64)>,
}

impl Ledger {
    /// A ledger opened on the budget's `lines`, building streets at `b`'s price a lane-metre,
    /// and running at `d`'s rate.
    pub fn new(lines: Vec<BudgetLine>, b: &StreetBuildingDefaults, d: &LedgerDefaults) -> Self {
        let mut ledger = Ledger {
            lines: Vec::new(),
            building: (b.year, b.per_lane_metre),
            rate: d.years_per_day / 86400.0,
            accounts: Vec::new(),
            entries: Vec::new(),
            run: 0.0,
            borrowing: None,
            principal: 0.0,
            closes: Vec::new(),
            paid: Vec::new(),
        };
        ledger.account(b.year);
        ledger.set_lines(lines);
        ledger
    }

    /// The account for price year `year`, opened at nothing if there is none yet.
    fn account(&mut self, year: u16) -> &mut f64 {
        let i = match self.accounts.binary_search_by_key(&year, |a| a.0) {
            Ok(i) => i,
            Err(i) => {
                self.accounts.insert(i, (year, 0.0));
                i
            }
        };
        &mut self.accounts[i].1
    }

    /// Books the budget's `lines` from now on in place of those before.
    pub fn set_lines(&mut self, lines: Vec<BudgetLine>) {
        for l in &lines {
            self.account(l.year);
        }
        self.lines = lines;
    }

    /// Books `seconds` of game time of every line, and, if it borrows, the interest on what it
    /// owes; what it owed falls by the lines' net takings less the interest, and that fall, if
    /// there is one, is principal paid down.
    pub fn accrue(&mut self, seconds: f64) {
        let years = seconds * self.rate;
        let owed_before = self.owed();
        for i in 0..self.lines.len() {
            let (year, a_year, side) = (self.lines[i].year, self.lines[i].a_year, self.lines[i].side);
            let sign = if side == Side::Takes { 1.0 } else { -1.0 };
            *self.account(year) += sign * a_year * years;
        }
        if let Some(owed) = self.owed() {
            let (b, paid) = self.borrowing.as_ref().expect("owes only if it borrows");
            let (to, interest) = (b.carry.to, sim_core::debt::interest(owed, b.rate, years));
            self.borrowing.as_mut().expect("checked above").1 = paid + interest;
            *self.account(to) -= interest;
        }
        if let (Some(before), Some(after)) = (owed_before, self.owed()) {
            self.principal += (before - after).max(0.0);
        }
        self.run += seconds;
        // A frame's booking is not split at a year's end, so a close holds the balances as the
        // booking that reached it left them.
        while (self.closes.len() as f64) < (self.years() + 1e-9).floor() {
            self.closes.push(self.accounts.clone());
            self.paid.push((self.interest_paid(), self.principal));
        }
    }

    /// Each price year's balance as each whole budget year booked closed, earliest first; the
    /// balances are those the booking that reached the year's end left.
    pub fn closes(&self) -> &[Vec<(u16, f64)>] {
        &self.closes
    }

    /// Has it borrow by `b` from now on.
    pub fn borrow(&mut self, b: BorrowingDefaults) {
        self.account(b.carry.to);
        self.borrowing = Some((b, 0.0));
    }

    /// How it borrows, if it does.
    pub fn borrowing(&self) -> Option<&BorrowingDefaults> {
        self.borrowing.as_ref().map(|(b, _)| b)
    }

    /// What it owes, in the carried year's dollars: what its carried accounts fall short of
    /// nothing, or 0; `None` if it does not borrow or an account's year is not carried.
    pub fn owed(&self) -> Option<f64> {
        let (b, _) = self.borrowing.as_ref()?;
        // Of two zeros `max` may give either, by the platform; adding zero makes a negative one positive.
        Some((-self.carried(&b.carry)?).max(0.0) + 0.0)
    }

    /// The interest it has paid since it began to borrow, in the carried year's dollars.
    pub fn interest_paid(&self) -> f64 {
        self.borrowing.as_ref().map_or(0.0, |(_, paid)| *paid)
    }

    /// The principal it has paid down since it began to borrow, in the carried year's dollars:
    /// the lines' net takings beyond the interest, over the bookings that lowered what it owed.
    pub fn principal_paid(&self) -> f64 {
        self.principal
    }

    /// Its debt service over the latest whole budget year closed, in the carried year's
    /// dollars: the interest booked and the principal paid down; `None` if it does not borrow
    /// or no budget year has closed.
    pub fn debt_service(&self) -> Option<(f64, f64)> {
        self.borrowing.as_ref()?;
        let (interest, principal) = *self.paid.last()?;
        let (i0, p0) = self.paid.len().checked_sub(2).map_or((0.0, 0.0), |i| self.paid[i]);
        Some((interest - i0, principal - p0))
    }

    /// The most it may owe after a build, in the carried year's dollars: the limit's budget
    /// years of its lines' takings, carried; `None` if it does not borrow or a line is not
    /// carried.
    pub fn debt_limit(&self) -> Option<f64> {
        let (b, _) = self.borrowing.as_ref()?;
        Some(b.limit * carried(&self.lines, &b.carry)?.1)
    }

    /// Why building `lane_metres` of through lane now is refused, if it is: it would leave the
    /// city owing more than its [limit](Self::debt_limit).
    pub fn build_refusal(&self, lane_metres: f64) -> Option<String> {
        let (b, _) = self.borrowing.as_ref()?;
        let (year, per) = self.building;
        let (balance, cost, limit) = (self.carried(&b.carry)?, b.carry.carry(lane_metres * per, year)?, self.debt_limit()?);
        let owing = (cost - balance).max(0.0);
        (owing > limit).then(|| {
            format!(
                "building would leave the city owing {:.1} thousand {} dollars, past its limit of {:.1} thousand, {} budget years of its takings",
                owing / 1e3,
                b.carry.to,
                limit / 1e3,
                b.limit
            )
        })
    }

    /// Charges building `lane_metres` of through lane at game time `time`.
    pub fn charge_building(&mut self, lane_metres: f64, time: f64) {
        let (year, per) = self.building;
        self.enter(LedgerEntry { label: ENTRY_LABELS[0], year, amount: -lane_metres * per, time });
    }

    /// Enters a one-off `entry` in its price year's account.
    pub fn enter(&mut self, entry: LedgerEntry) {
        *self.account(entry.year) += entry.amount;
        self.entries.push(entry);
    }

    /// Each price year's balance, earliest first.
    pub fn accounts(&self) -> &[(u16, f64)] {
        &self.accounts
    }

    /// Every account carried by `c` into its year's dollars and summed, or `None` if an
    /// account's price year is one the series does not print.
    pub fn carried(&self, c: &PriceCarry) -> Option<f64> {
        self.accounts.iter().map(|&(y, balance)| c.carry(balance, y)).sum()
    }

    /// The one-off entries, in the order they were made.
    pub fn entries(&self) -> &[LedgerEntry] {
        &self.entries
    }

    /// The lines it books.
    pub fn lines(&self) -> &[BudgetLine] {
        &self.lines
    }

    /// The budget years booked.
    pub fn years(&self) -> f64 {
        self.run * self.rate
    }

    /// What it has booked, as a saved map holds it.
    fn booked(&self) -> Booked {
        Booked {
            run: self.run,
            interest: self.interest_paid(),
            principal: self.principal,
            accounts: self.accounts.iter().map(|&(year, balance)| Balance { year, balance }).collect(),
            entries: self
                .entries
                .iter()
                .map(|e| Entered { label: e.label.to_string(), year: e.year, amount: e.amount, time: e.time })
                .collect(),
            closes: self
                .closes
                .iter()
                .zip(self.paid.iter())
                .map(|(c, &(interest, principal))| Closed {
                    interest,
                    principal,
                    accounts: c.iter().map(|&(year, balance)| Balance { year, balance }).collect(),
                })
                .collect(),
        }
    }

    /// Carries on from `b`, a ledger [`checked`](Booked::checked) as a map is read: its balances
    /// and entries in place of these, its game time booked, its closes with what was paid by
    /// each, and the interest it paid and principal it paid down if this one borrows; a map saved
    /// before the ledger counted principal carries none.
    fn carry_on(&mut self, b: &Booked) {
        for a in &b.accounts {
            *self.account(a.year) = a.balance;
        }
        self.entries = b
            .entries
            .iter()
            .map(|e| LedgerEntry {
                label: ENTRY_LABELS.into_iter().find(|&l| l == e.label).expect("checked as the map was read"),
                year: e.year,
                amount: e.amount,
                time: e.time,
            })
            .collect();
        self.run = b.run;
        self.closes = b.closes.iter().map(|c| c.accounts.iter().map(|a| (a.year, a.balance)).collect()).collect();
        self.paid = b.closes.iter().map(|c| (c.interest, c.principal)).collect();
        if let Some((_, paid)) = &mut self.borrowing {
            *paid = b.interest;
            self.principal = b.principal;
        }
    }
}

impl Booked {
    /// Why it cannot be carried on from, if it cannot: a time, balance or amount not finite, a
    /// time or interest below nothing, a price year given twice, or an entry under a label the
    /// game does not enter.
    fn checked(&self) -> Result<(), String> {
        let finite = |v: f64, what: &str| if v.is_finite() { Ok(()) } else { Err(format!("ledger: {what} {v} is not finite")) };
        for (v, what) in [(self.run, "run"), (self.interest, "interest"), (self.principal, "principal")] {
            finite(v, what)?;
            if v < 0.0 {
                return Err(format!("ledger: {what} {v} is below nothing"));
            }
        }
        for (i, a) in self.accounts.iter().enumerate() {
            finite(a.balance, "balance")?;
            if self.accounts[..i].iter().any(|b| b.year == a.year) {
                return Err(format!("ledger: the account for {} is given twice", a.year));
            }
        }
        for c in &self.closes {
            for (v, what) in [(c.interest, "interest by a close"), (c.principal, "principal by a close")] {
                finite(v, what)?;
                if v < 0.0 {
                    return Err(format!("ledger: {what} {v} is below nothing"));
                }
            }
            for a in &c.accounts {
                finite(a.balance, "closing balance")?;
            }
        }
        for e in &self.entries {
            finite(e.amount, "amount")?;
            finite(e.time, "time")?;
            if !ENTRY_LABELS.contains(&e.label.as_str()) {
                return Err(format!("ledger: the game enters nothing as {:?}", e.label));
            }
        }
        Ok(())
    }
}

/// How the game's distribution transformers age: IEEE C57.91 from civic-infrastructure's pack,
/// each transformer at the pack's reference ambient, rated for `load` (or its own draw from
/// DOE's triangle under `peak_draw`) at the trip ends it served as the city was founded and
/// loaded by those it serves now (gameplay defaults `transformer-load-per-unit`,
/// `transformer-peak-load-draw` and `transformer-load-share`), its day steady at that load or
/// shaped by its block's trip ends hour by hour (`transformer-load-cycle`), and with its own
/// loss ratio and oil time constant drawn uniformly over the pack's ranges
/// (`transformer-loss-ratio-draw`, `transformer-oil-time-constant-draw`). The six figures
/// read around the pack from civic-infrastructure's peak-load node ride along for the probes.
#[derive(Debug, Clone, PartialEq)]
pub struct PowerDefaults {
    /// The aging set's id and the rated set's.
    pub sets: [String; 2],
    pub thermal: Thermal,
    pub aging: Aging,
    /// The range a transformer's loss ratio is drawn over.
    pub r: (f64, f64),
    /// The range a transformer's rated top-oil time constant is drawn over, s.
    pub tau_oil: (f64, f64),
    /// The winding time constant, s.
    pub tau_winding: f64,
    /// The peak load, per unit of rating, that a transformer serving any trip ends carries as
    /// the city was founded under [`PeakDraw::Median`]: all day under [`LoadCycle::Steady`],
    /// in its block's busiest founding hour under [`LoadCycle::TripEndsByHour`].
    pub load: f64,
    pub cycle: LoadCycle,
    pub peak_draw: PeakDraw,
    /// DOE's first-year peak loading as a triangle's minimum, apex and maximum, per unit of
    /// rating.
    pub triangle: [f64; 3],
    /// DOE's annual per-unit loads' range, per unit of rating: a comparator, read by nothing in
    /// play.
    pub per_unit_load: (f64, f64),
    /// Dominion's measured mode of peak load per unit of nameplate: a comparator.
    pub measured_peak_mode: f64,
    /// Dominion's modes by bank type, residential, mixed use and commercial: comparators.
    pub mode_by_bank: BankModes,
    /// The homes KUA's design standard puts on one 25 kVA unit, its fewest and most: a
    /// comparator.
    pub homes_per_unit: (f64, f64),
    /// The load per unit of nameplate Central Hudson sizes a new unit for: a comparator.
    pub new_unit_sizing: f64,
    /// The node the six figures are read from, and the weakest tier among them.
    pub node: String,
    pub tier: pack::Tier,
}

impl PowerDefaults {
    /// Reads the game's transformers from gameplay-defaults.toml and their C57.91 values from
    /// civic-infrastructure's pack, under `root`.
    pub fn load(root: &Path) -> Result<Self, String> {
        let (_, defaults) = traffic_design(root)?;
        let ci = pack::load(&root.join("packs/civic-infrastructure.json")).map_err(|e| e.to_string())?;
        let t = binding::game_transformers(&ci, &defaults)?;
        Ok(PowerDefaults {
            sets: t.sets,
            thermal: t.thermal,
            aging: t.aging,
            r: t.r,
            tau_oil: t.tau_oil,
            tau_winding: t.tau_winding,
            load: t.load,
            cycle: t.cycle,
            peak_draw: t.peak_draw,
            triangle: t.triangle,
            per_unit_load: t.per_unit_load,
            measured_peak_mode: t.measured_peak_mode,
            mode_by_bank: t.mode_by_bank,
            homes_per_unit: t.homes_per_unit,
            new_unit_sizing: t.new_unit_sizing,
            node: t.node,
            tier: t.tier,
        })
    }
}

/// A distribution transformer serving one block of street, both its links, one each way.
#[derive(Debug, Clone, PartialEq)]
pub struct Transformer {
    /// The block's links, the lower id first.
    pub links: [LinkId; 2],
    /// Its load in its busiest hour, per unit of rating: its steady load when `shape` is none.
    pub load: f64,
    /// Its load loss over its no-load loss.
    pub r: f64,
    /// Its rated top-oil time constant, s.
    pub tau_oil: f64,
    /// Its winding time constant, s.
    pub tau_winding: f64,
    /// Each hour's load as a share of its busiest hour's, when its day is shaped by its block's
    /// trip ends; none when it runs steady at `load` all day.
    pub shape: Option<[f64; 24]>,
    pub thermal: Thermal,
    pub aging: Aging,
}

impl Transformer {
    /// Its load in each hour of the day, per unit of rating.
    pub fn hours(&self) -> [f64; 24] {
        match &self.shape {
            Some(shape) => shape.map(|h| h * self.load),
            None => [self.load; 24],
        }
    }

    /// Its winding hottest-spot temperature, °C, a minute at a time through its periodic day;
    /// none when it runs steady, its rises sitting at their ultimate values.
    pub fn day(&self) -> Option<Vec<f64>> {
        let hours = self.hours();
        self.shape.map(|_| self.thermal.day(&hours, self.r, self.tau_oil, self.tau_winding, TRANSFORMER_STEP))
    }

    /// Its winding hottest-spot temperature, °C: steady, or the hottest minute of its day.
    pub fn hot_spot(&self) -> f64 {
        match self.day() {
            Some(day) => day.into_iter().fold(f64::NEG_INFINITY, f64::max),
            None => self.thermal.hot_spot(self.load, self.r),
        }
    }

    /// Normal lives its insulation consumes per normal life's time: F_AA at its steady hottest
    /// spot, or F_EQA over its day.
    pub fn aging_factor(&self) -> f64 {
        match self.day() {
            Some(day) => self.aging.equivalent(&day),
            None => self.aging.factor(self.hot_spot()),
        }
    }

    /// Years its insulation takes to consume one normal life.
    pub fn life_years(&self) -> f64 {
        self.aging.life / self.aging_factor() / YEAR
    }

    /// The share of one normal life its insulation has consumed by the city's year `year`.
    pub fn life_used(&self, year: f64) -> f64 {
        year / self.life_years()
    }
}

/// How the game's workers would choose a mode for the trip to work, with the id of the set the
/// coefficients came from. Nothing in the loop runs it: the game's trips are ITE vehicle trips,
/// which count vehicles rather than people (gameplay default `macro-work-mode-choice`).
#[derive(Debug, Clone)]
pub struct ModeChoiceDefaults {
    pub work: (String, WorkModeChoice),
}

impl ModeChoiceDefaults {
    /// Reads the game's mode-choice pick from gameplay-defaults.toml and its coefficients from
    /// travel-demand's pack, under `root`.
    pub fn load(root: &Path) -> Result<Self, String> {
        let (_, defaults) = traffic_design(root)?;
        let td = pack::load(&root.join("packs/travel-demand.json")).map_err(|e| e.to_string())?;
        Ok(ModeChoiceDefaults { work: binding::game_work_mode_choice(&td, &defaults)? })
    }
}

/// How the game's ITE vehicle trips would become person trips and those become vehicles
/// again: NCHRP 758's baseline (gameplay default `macro-person-trip-baseline-occupancy`), and
/// how many ride in a shared ride of three or more (`macro-shared-ride-3plus-occupancy`).
/// Nothing in the loop runs them.
#[derive(Debug, Clone, Copy)]
pub struct PersonTripDefaults {
    pub baseline: ModeShares,
    pub occupancy_3plus: f64,
}

impl PersonTripDefaults {
    /// Reads the game's picks from gameplay-defaults.toml and the baseline's range and shares
    /// from land-use-activity's pack, under `root`.
    pub fn load(root: &Path) -> Result<Self, String> {
        let (_, defaults) = traffic_design(root)?;
        let lua = pack::load(&root.join("packs/land-use-activity.json")).map_err(|e| e.to_string())?;
        let td = pack::load(&root.join("packs/travel-demand.json")).map_err(|e| e.to_string())?;
        Ok(PersonTripDefaults {
            baseline: binding::game_person_trip_baseline(&lua, &defaults)?,
            occupancy_3plus: binding::game_shared_ride_3plus_occupancy(&td, &defaults)?,
        })
    }
}

/// How the game splits its trips by mode: its work mode choice, NCHRP 758's baseline at which
/// a trip's ITE vehicles become person trips, and who makes the trips, by gameplay defaults
/// (see [`binding::game_traveller`]), walking at the mean of the desired speeds the game's
/// walkers draw. Each trip's car time is on empty streets (`macro-mode-split-car-time`). A trip
/// ending on a block hands the model that block's own employment density ([`work_densities`]),
/// by how its floor for work counts its workers (see [`binding::game_work_floor`]).
#[derive(Debug, Clone)]
pub struct ModeSplitDefaults {
    pub work: (String, WorkModeChoice),
    pub baseline: ModeShares,
    pub traveller: Traveller,
    pub work_floor: binding::WorkFloor,
}

impl ModeSplitDefaults {
    /// Reads the game's picks from gameplay-defaults.toml and the model and baseline from the
    /// packs, under `root`.
    pub fn load(root: &Path) -> Result<Self, String> {
        let (_, defaults) = traffic_design(root)?;
        binding::game_mode_split_car_time(&defaults)?;
        let persons = PersonTripDefaults::load(root)?;
        let walk = PedestrianDefaults::load(root)?.desired_speed.mean;
        let td = pack::load(&root.join("packs/travel-demand.json")).map_err(|e| e.to_string())?;
        Ok(ModeSplitDefaults {
            work: ModeChoiceDefaults::load(root)?.work,
            baseline: persons.baseline,
            traveller: binding::game_traveller(&td, &defaults, persons.occupancy_3plus, walk)?,
            work_floor: binding::game_work_floor(&defaults)?,
        })
    }
}

/// The employment density each of `ends`, `city`'s ends in the order of [`StarterCity::ends`],
/// hands Model 26W as a trip's work zone, employees per m² of land. A gate's is `beyond`, the
/// game's density for a work zone beyond its blocks, since a site holds no land. A block's is its
/// own: the workers its uses' floor holds, gross floor area and gross leasable area each at
/// `floor`'s count, over its land, every block's the same, the grid's block between street
/// centrelines squared, as [`block_values`] has it; every part of a block takes the whole
/// block's. A block with no floor for work has none, and none is above `floor.most`. That a
/// block's land is all commercial and industrial, net, when it holds homes too, is the engine's
/// reading, and gives such a block a lower density than its commercial land alone would.
pub fn work_densities(city: &StarterCity, ends: &[End], floor: &binding::WorkFloor, beyond: f64) -> Vec<f64> {
    let land = city.grid.block * city.grid.block;
    ends.iter()
        .map(|e| match e.place {
            Place::Gate(_) => beyond,
            Place::Block(column, row, _) => {
                let workers: f64 = city
                    .demand
                    .blocks
                    .iter()
                    .filter(|b| (b.column, b.row) == (column, row))
                    .map(|b| b.floor_area.unwrap_or(0.0) * floor.per_floor_area + b.leasable_area.unwrap_or(0.0) * floor.per_leasable_area)
                    .sum();
                (workers / land).min(floor.most)
            }
        })
        .collect()
}

/// Whether a crossing beside `phase`'s traffic shows WALK at `t`, s on the lens's clock: for
/// `walk` s from the start of its phase's green.
fn shows_walk(signals: &city::Signals, phase: city::Phase, walk: f64, t: f64) -> bool {
    let at = t.rem_euclid(signals.cycle);
    let (start, _) = signals.green(phase);
    at >= start && at < start + walk
}

/// A switch on how the lens's vehicles drive: a trial, off unless set, or a gameplay default
/// that may be switched off for one. See [`Game::set_trial`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Trial {
    WalkerHoldsReckoned,
    YieldOnAmber,
    YieldOnAmberStoppable,
    YieldOnAmberReach,
    WaitForCourse,
    LetIn,
    FallIn,
    GiveWayAtBSafe,
    KeepClear,
    KeepClearRest,
}

impl Trial {
    pub const ALL: [Trial; 10] = [
        Trial::WalkerHoldsReckoned,
        Trial::YieldOnAmber,
        Trial::YieldOnAmberStoppable,
        Trial::YieldOnAmberReach,
        Trial::WaitForCourse,
        Trial::LetIn,
        Trial::FallIn,
        Trial::GiveWayAtBSafe,
        Trial::KeepClear,
        Trial::KeepClearRest,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Trial::WalkerHoldsReckoned => "walker holds reckoned",
            Trial::YieldOnAmber => "yield on amber",
            Trial::YieldOnAmberStoppable => "yield on amber while stoppable",
            Trial::YieldOnAmberReach => "yield on amber within reach",
            Trial::WaitForCourse => "wait for course",
            Trial::LetIn => "let in",
            Trial::FallIn => "fall in",
            Trial::GiveWayAtBSafe => "give way at b_safe",
            Trial::KeepClear => "keep clear",
            Trial::KeepClearRest => "keep clear by rest",
        }
    }

    /// Whether the game has it on as loaded, by `defaults`.
    pub fn default_on(self, defaults: &MicroDefaults) -> bool {
        match self {
            Trial::LetIn => defaults.let_in,
            Trial::FallIn => defaults.fall_in,
            Trial::GiveWayAtBSafe => defaults.give_way_at_b_safe,
            _ => false,
        }
    }

    fn apply(self, lens: &mut Lens, on: bool) {
        match self {
            Trial::WalkerHoldsReckoned => lens.set_walker_holds_reckoned(on),
            Trial::YieldOnAmber => lens.set_yield_on_amber(on),
            Trial::YieldOnAmberStoppable => lens.set_yield_on_amber_stoppable(on),
            Trial::YieldOnAmberReach => lens.set_yield_on_amber_reach(on),
            Trial::WaitForCourse => lens.set_wait_for_course(on),
            Trial::LetIn => lens.set_let_in(on),
            Trial::FallIn => lens.set_fall_in(on),
            Trial::GiveWayAtBSafe => lens.set_give_way_at_b_safe(on),
            Trial::KeepClear => lens.set_keep_clear(on),
            Trial::KeepClearRest => lens.set_keep_clear_rest(on),
        }
    }
}

/// A charge on every vehicle that drives into some of the city's blocks from outside them, in
/// 1990 dollars, the money of the game's work mode choice.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Cordon {
    /// The blocks inside, by column and row, from 1.
    pub blocks: Vec<(usize, usize)>,
    pub charge: f64,
}

impl Cordon {
    /// Whether `end` is one of the blocks inside.
    fn holds(&self, end: &End) -> bool {
        matches!(end.place, Place::Block(c, r, _) if self.blocks.contains(&(c, r)))
    }
}

/// How the game splits its trips by mode, and what each end lies beyond its link: a gate's
/// sites' mean distance, weighted by what each sends in a day, and a block's nothing.
#[derive(Debug, Clone)]
struct Split {
    defaults: ModeSplitDefaults,
    cordon: Cordon,
    beyond: Vec<f64>,
}

/// How a walker would cross where no signal stops traffic: the HCM critical gap, with the id of
/// the set its start-up time came from, walked at `speed`, that set's walking speed. Nothing in
/// the loop runs it: walkers cross only at the junctions, and [`midblock_waits`] reckons what
/// crossing between them would cost.
#[derive(Debug, Clone)]
pub struct PedestrianGapDefaults {
    pub set: String,
    pub gap: PedestrianGap,
    pub speed: f64,
}

impl PedestrianGapDefaults {
    /// Reads the start-up time and walking speed from traffic-design's pack, and which set and
    /// how a walker waits from gameplay-defaults.toml, under `root`.
    pub fn load(root: &Path) -> Result<Self, String> {
        let (td, defaults) = traffic_design(root)?;
        let (set, gap, speed) = binding::game_pedestrian_gap(&td, &defaults)?;
        Ok(PedestrianGapDefaults { set, gap, speed })
    }
}

/// Walkers under the time-to-collision power law, with the ids of its set and of the social
/// force set that drives them. Nothing in the loop walks so: the game's walkers keep the social
/// force model, and the TTC encounter probe sets the two side by side.
#[derive(Debug, Clone)]
pub struct TtcDefaults {
    pub sets: [String; 2],
    pub ttc: Ttc,
    pub speed: DesiredSpeed,
}

impl TtcDefaults {
    /// Reads the law's values from traffic-design's pack, and k, the driving force and the cap
    /// from gameplay-defaults.toml, under `root`.
    pub fn load(root: &Path) -> Result<Self, String> {
        let (td, defaults) = traffic_design(root)?;
        let (sets, ttc, speed) = binding::game_ttc(&td, &defaults)?;
        Ok(TtcDefaults { sets, ttc, speed })
    }
}

/// NCHRP 684's internal capture estimator, with the PM peak rates of the uses the game picks.
/// Nothing in the loop captures trips: the starter city's sites are single uses, and the
/// internal capture probe sets the estimator on a hypothetical development.
#[derive(Debug, Clone)]
pub struct CaptureDefaults(pub binding::InternalCapture);

impl CaptureDefaults {
    /// Reads the estimator and the PM rates from land-use-activity's pack, and the picks, the
    /// entering shares and the readings from gameplay-defaults.toml, under `root`.
    pub fn load(root: &Path) -> Result<Self, String> {
        let (_, defaults) = traffic_design(root)?;
        let lua = pack::load(&root.join("packs/land-use-activity.json")).map_err(|e| e.to_string())?;
        binding::game_internal_capture(&lua, &defaults).map(CaptureDefaults)
    }

    /// A development's PM peak-hour vehicle trips, entering and exiting, by use, from each use's
    /// size in its rate's intensity. A use with no picked rate is refused.
    pub fn pm_trips(&self, sizes: &[(Use, f64)]) -> Result<UseTrips, String> {
        let mut t = UseTrips::default();
        for &(u, size) in sizes {
            let r =
                self.0.pm_rates.iter().find(|r| r.land_use == u).ok_or_else(|| format!("no PM peak rate is picked for {}", u.name()))?;
            let ends = r.hourly * size;
            t.enter[u as usize] += ends * r.entering;
            t.exit[u as usize] += ends * (1.0 - r.entering);
        }
        Ok(t)
    }
}

/// Ciccone and Hall's density production function. Nothing in the loop has employment to sum it
/// over: the starter city's offices have floor space and no count of workers, and the density
/// probe sets the relation on hypothetical zones.
#[derive(Debug, Clone)]
pub struct DensityDefaults(pub binding::Agglomeration);

impl DensityDefaults {
    /// Reads the relation, and the elasticity the game sums it by, from urban-land-markets' pack
    /// under `root`.
    pub fn load(root: &Path) -> Result<Self, String> {
        let ulm = pack::load(&root.join("packs/urban-land-markets.json")).map_err(|e| e.to_string())?;
        binding::game_density_production(&ulm).map(DensityDefaults)
    }
}

/// Ahlfeldt, Redding, Sturm and Wolf's quantitative city, read from urban-land-markets' pack.
/// [`block_values`] sets it on the starter city's blocks, for the viewer to show and a round of
/// development to price, and the arsw probe on hypothetical ones too.
#[derive(Debug, Clone, Copy)]
pub struct ArswDefaults(pub sim_core::arsw::Arsw);

impl ArswDefaults {
    /// Reads the parameter set the authors use, its six Berlin estimates and three shares, from
    /// urban-land-markets' pack under `root`.
    pub fn load(root: &Path) -> Result<Self, String> {
        let (_, defaults) = traffic_design(root)?;
        let ulm = pack::load(&root.join("packs/urban-land-markets.json")).map_err(|e| e.to_string())?;
        binding::game_quantitative_city(&ulm, &defaults).map(|(_, m)| ArswDefaults(m))
    }
}

/// The residual land value pro forma, read around urban-land-markets' pack.
/// [`BlockValue::residuals`] says what new floor would leave for a block's land, and a round of
/// development ([`DevelopmentDefaults::develop`]) builds where it leaves something.
#[derive(Debug, Clone, Copy)]
pub struct ProFormaDefaults(pub sim_core::proforma::ProForma);

impl ProFormaDefaults {
    /// Reads the developer's profit and the professional fees, the mean floor's value over cost,
    /// and the finance rate, the build period and the cost timing picked within the pack's bands,
    /// from urban-land-markets' pack and gameplay-defaults.toml under `root`.
    pub fn load(root: &Path) -> Result<Self, String> {
        let (_, defaults) = traffic_design(root)?;
        let ulm = pack::load(&root.join("packs/urban-land-markets.json")).map_err(|e| e.to_string())?;
        binding::game_pro_forma(&ulm, &defaults).map(ProFormaDefaults)
    }
}

/// How far apart the quantitative city takes the city's blocks to be: the walk and the drive
/// between two blocks weighted by NCHRP 758's baseline mode shares (gameplay default
/// `arsw-travel-time`, `mode-share`), or the walk alone (`walking`), and a block from itself
/// the median time urban-land-markets' pack gives Berlin's blocks; that time is the commute
/// within a block, and discounts its own density only if `arsw-own-block-spillover` counts it.
#[derive(Debug, Clone)]
pub struct BlockTimes {
    /// The mean of the walkers' desired speeds, m/s.
    pub walk: f64,
    /// The share of person trips that drive, if the times are weighted by mode share.
    pub driving: Option<f64>,
    /// The time a block is from itself, s.
    pub own: f64,
    /// What the drive is routed by.
    pub meso: MesoDefaults,
    pub macro_: MacroDefaults,
}

impl BlockTimes {
    /// Reads the gameplay defaults, the walkers' speeds, the time a block is from itself and, for
    /// mode shares, the person trip baseline under `root`; refuses a baseline that gives transit
    /// a share, as the city has none.
    pub fn load(root: &Path) -> Result<Self, String> {
        let (_, defaults) = traffic_design(root)?;
        let ulm = pack::load(&root.join("packs/urban-land-markets.json")).map_err(|e| e.to_string())?;
        let driving = match binding::game_block_by_mode_share(&defaults)? {
            true => {
                let b = PersonTripDefaults::load(root)?.baseline;
                if b.transit > 0.0 {
                    return Err(format!("the person trip baseline gives transit a share of {}, and the city has no transit", b.transit));
                }
                Some(1.0 - b.walk_bike)
            }
            false => None,
        };
        Ok(BlockTimes {
            walk: PedestrianDefaults::load(root)?.desired_speed.mean,
            driving,
            own: binding::game_own_block_time(&ulm)?,
            meso: MesoDefaults::load(root)?,
            macro_: MacroDefaults::load(root)?,
        })
    }

    /// The time from each of `city`'s blocks to each, s, in the order of [`block_values`]. The
    /// walk runs along the streets from block centre to block centre, a junction's spacing a
    /// block; the drive is the cheapest route by car from any of a block's kerbs to any of the
    /// other's, at the arc costs of the busiest hour's user equilibrium for the city as it
    /// stands, routed when any trips drive.
    pub fn times(&self, city: &StarterCity) -> Result<Vec<Vec<f64>>, String> {
        let cells = city.cells();
        let walk = |a: (usize, usize), b: (usize, usize)| city.block_distance(a, b) / self.walk;
        let drive = match self.driving {
            Some(share) if share > 0.0 => Some((share, driving_times(city, &cells, &self.meso, &self.macro_))),
            _ => None,
        };
        Ok(cells
            .iter()
            .enumerate()
            .map(|(i, &a)| {
                cells
                    .iter()
                    .enumerate()
                    .map(|(j, &b)| match (i == j, &drive) {
                        (true, _) => self.own,
                        (false, Some((share, d))) => share * d[i][j] + (1.0 - share) * walk(a, b),
                        (false, None) => walk(a, b),
                    })
                    .collect()
            })
            .collect())
    }
}

/// What makes the city's trips near ([`Game::set_near`]): ARSW's semi-elasticity of commuting
/// in travel time, read from urban-land-markets' pack, and the times between the blocks as the
/// quantitative city takes them.
#[derive(Debug, Clone)]
pub struct NearDefaults {
    /// Per second.
    pub nu: f64,
    pub times: BlockTimes,
}

impl NearDefaults {
    /// Reads ARSW's parameters and the block times' defaults under `root`.
    pub fn load(root: &Path) -> Result<Self, String> {
        Ok(NearDefaults { nu: ArswDefaults::load(root)?.0.nu, times: BlockTimes::load(root)? })
    }
}

/// The city's blocks by column and row, from the south-west, a row at a time.
fn block_cells(city: &StarterCity) -> Vec<(usize, usize)> {
    city.cells()
}

/// The cheapest drive from each of `cells` to each other, s, from any of its kerbs to any of the
/// other's, at the arc costs of `city`'s busiest hour routed to user equilibrium, its trips
/// spread by the game's gravity model ([`settled`]) if it carries no deterrence.
fn driving_times(city: &StarterCity, cells: &[(usize, usize)], meso_: &MesoDefaults, macro_: &MacroDefaults) -> Vec<Vec<f64>> {
    let city = &*spread(city, meso_, macro_);
    let hour = busiest_hour(city, macro_);
    let meso = meso_city(city, meso_, macro_, hour);
    let bpr = macro_.bpr.1;
    let (a, _) = route(&meso, &city_trips(city, macro_, hour), bpr);
    let arcs = assign::arcs_at(&meso, &a.flows);
    let cost: Vec<f64> = arcs.iter().zip(&a.flows).map(|(arc, &v)| arc.time(bpr, v)).collect();
    cheapest_drives(city, cells, &meso, &arcs, &cost)
}

/// The cheapest drive from each of `cells` to each other on `meso`, s, from any of its kerbs to
/// any of the other's, at `cost` on `arcs`, and from each to itself from any of its kerbs to
/// any other of them, as between the parts of a split block; infinite where none reaches.
fn cheapest_drives(city: &StarterCity, cells: &[(usize, usize)], meso: &MesoSim, arcs: &[assign::Arc], cost: &[f64]) -> Vec<Vec<f64>> {
    let kerbs: Vec<Vec<LinkId>> = cells.iter().map(|&(c, r)| city.kerbs(c, r)).collect();
    let kerbs = &kerbs;
    let pairs: Vec<(usize, usize, LinkId, LinkId)> = (0..cells.len())
        .flat_map(|i| (0..cells.len()).map(move |j| (i, j)))
        .flat_map(|(i, j)| kerbs[i].iter().flat_map(move |&o| kerbs[j].iter().filter(move |&&d| d != o).map(move |&d| (i, j, o, d))))
        .collect();
    let trips: Vec<Trips> = pairs.iter().map(|&(_, _, origin, destination)| Trips { origin, destination, rate: 1.0 }).collect();
    let routes = assign::cheapest_routes(meso.graph().link_count(), arcs, &trips, cost);
    let mut times = vec![vec![f64::INFINITY; cells.len()]; cells.len()];
    for (&(i, j, _, _), r) in pairs.iter().zip(&routes) {
        times[i][j] = times[i][j].min(r.iter().map(|&k| cost[k]).sum());
    }
    times
}

/// The blocks `city`'s ends stand on, each by its column and row, row by row: those the gravity
/// model settles the drive between ([`settled`]).
fn settled_cells(city: &StarterCity) -> Vec<(usize, usize)> {
    let mut cells: Vec<(usize, usize)> = city
        .ends()
        .iter()
        .filter_map(|e| match e.place {
            Place::Block(c, r, _) => Some((c, r)),
            Place::Gate(_) => None,
        })
        .collect();
    cells.sort_unstable_by_key(|&(c, r)| (r, c));
    cells.dedup();
    cells
}

/// The most passes [`settled`] makes of the feedback between its trips and their times.
pub const SETTLING_PASSES: usize = 50;

/// `city` with its trips spread by the gravity model `macro_` gives
/// ([`binding::game_trip_distribution`]), its friction factor read on the drive between its
/// blocks fed back from assignment: the busiest hour's trips are spread on the drive the city
/// was last settled on, or on empty streets on `meso_` between blocks it was not, assigned to
/// user equilibrium, and spread again on the times averaged over the passes so far, the method
/// of successive averages, until a pass would move less than `trip-distribution-feedback`'s
/// share of the hour's trips between the blocks, the times it would move them from kept, or for
/// [`SETTLING_PASSES`]. A city settled again with nothing changed so keeps its times. The times
/// then spread every hour's trips ([`city_trips`]). The drive is read on the city's streets as
/// built and open, at the city's limit, so closing a street does not move it. Returns the city
/// and the passes made. Any deterrence `city` carries is replaced, one on another friction
/// factor read as no settling. The trips are not split by mode here; the game splits them
/// inside the feedback ([`Game::set_mode_split`]).
pub fn settled_in(city: &StarterCity, meso_: &MesoDefaults, macro_: &MacroDefaults) -> (StarterCity, usize) {
    settled_with(city, meso_, macro_, None).expect("unsplit trips settle without fail")
}

/// As [`settled_in`], with the busiest hour's trips split by mode by `split`, if given, inside
/// the feedback, its heavy trips by `heavy` if given left unsplit: each pass splits the hour's
/// trips at the car times of the flows averaged over the passes so far, the method of successive
/// averages, those the city was last settled on to start with or none, and assigns the split
/// trips; it is settled when a pass would also move less than the feedback's share of all the
/// hour's split trips. The flows kept are the city's deterrence's, at which every hour's trips
/// are then split ([`split_trips`]).
fn settled_with(
    city: &StarterCity,
    meso_: &MesoDefaults,
    macro_: &MacroDefaults,
    split: Option<(&Split, Option<HeavyEnds>)>,
) -> Result<(StarterCity, usize), String> {
    let d = &macro_.distribution;
    let closed = city.closed.clone();
    let mut open = city.clone();
    open.closed.clear();
    let cells = settled_cells(&open);
    let hour = busiest_hour(&open, macro_);
    let meso = meso_unrouted(&open, meso_, macro_, hour);
    let bpr = macro_.bpr.1;
    let arcs = assign::arcs(&meso);
    let keys: Vec<(LinkId, Option<LinkId>)> = arcs.iter().map(|a| (a.link, a.to)).collect();
    let free: Vec<f64> = arcs.iter().map(|arc| arc.time(bpr, 0.0)).collect();
    let falloff = Falloff::Gamma { b: d.b, c: d.c };
    let mut times = cheapest_drives(&open, &cells, &meso, &arcs, &free);
    let mut flows: Vec<f64> = Vec::new();
    if let Some(was) = city.deterrence.as_ref().filter(|w| w.falloff == falloff) {
        for (i, &a) in cells.iter().enumerate() {
            for (j, &b) in cells.iter().enumerate() {
                if let Some(t) = was.time(a, b).filter(|t| t.is_finite()) {
                    times[i][j] = t;
                }
            }
        }
        if split.is_some() {
            flows = flows_on(&keys, &was.flows);
        }
    }
    let mut city = open;
    let kept = |flows: &[f64]| -> Vec<(LinkId, Option<LinkId>, f64)> {
        if split.is_none() {
            return Vec::new();
        }
        keys.iter().zip(flows).map(|(&(l, to), &f)| (l, to, f)).collect()
    };
    city.deterrence = Some(Deterrence { falloff, cells: cells.clone(), times: times.clone(), flows: kept(&flows) });
    let between = |trips: &[Trips], city: &StarterCity| -> Vec<f64> {
        let blocks: Vec<bool> = city.ends().iter().map(|e| matches!(e.place, Place::Block(..))).collect();
        let ends = city.ends();
        let on_block =
            |l: LinkId, on: bool| ends.iter().zip(&blocks).any(|(e, &b)| b && if on { e.on.contains(&l) } else { e.off.contains(&l) });
        trips.iter().map(|t| if on_block(t.origin, true) && on_block(t.destination, false) { t.rate } else { 0.0 }).collect()
    };
    // The hour's trips as spread on `city`'s times, and as split at `flows` if the game splits them.
    let hour_trips = |city: &StarterCity, flows: &[f64]| -> Result<(Vec<Trips>, Vec<Trips>), String> {
        let trips = city_trips(city, macro_, hour);
        let Some((s, heavy)) = split else { return Ok((trips.clone(), trips)) };
        let heavy = heavy.map(|e| heavy_trips(city, macro_, e, hour, &trips));
        let s = Split { beyond: beyond(city, macro_), ..s.clone() };
        let (_, split, _) = split_trips(city, &meso, bpr, &s, (&trips, heavy.as_deref()), flows)?;
        Ok((trips, split))
    };
    let moved = |was: &[f64], now: &[f64]| -> (f64, f64) { (was.iter().zip(now).map(|(w, n)| (w - n).abs()).sum(), was.iter().sum()) };
    let (mut trips, mut routed) = hour_trips(&city, &flows)?;
    for pass in 1..=SETTLING_PASSES {
        let (a, _) = route(&meso, &routed, bpr);
        let arcs = assign::arcs_at(&meso, &a.flows);
        let cost: Vec<f64> = arcs.iter().zip(&a.flows).map(|(arc, &v)| arc.time(bpr, v)).collect();
        let congested = cheapest_drives(&city, &cells, &meso, &arcs, &cost);
        let step = 1.0 / (pass + 1) as f64;
        let mut next = times.clone();
        for (row, new) in next.iter_mut().zip(&congested) {
            for (t, &n) in row.iter_mut().zip(new) {
                if t.is_finite() && n.is_finite() {
                    *t += step * (n - *t);
                }
            }
        }
        // With no flows to start from, the first pass's are taken whole.
        let next_flows: Vec<f64> = if flows.len() == a.flows.len() {
            flows.iter().zip(&a.flows).map(|(&f, &n)| f + step * (n - f)).collect()
        } else {
            a.flows.clone()
        };
        let mut stepped = city.clone();
        let deterrence = stepped.deterrence.as_mut().expect("set above");
        deterrence.times = next.clone();
        deterrence.flows = kept(&next_flows);
        let (after, after_routed) = hour_trips(&stepped, &next_flows)?;
        let (blocks, block_total) = moved(&between(&trips, &city), &between(&after, &city));
        let (all, all_total) =
            moved(&routed.iter().map(|t| t.rate).collect::<Vec<_>>(), &after_routed.iter().map(|t| t.rate).collect::<Vec<_>>());
        let still = |m: f64, total: f64| total > 0.0 && m >= d.settled * total;
        // A split settle has flows to keep only from its first pass on, if it started with none.
        let unsplit = split.is_some() && flows.len() != keys.len();
        if !(still(blocks, block_total) || unsplit || (split.is_some() && still(all, all_total))) {
            return Ok((StarterCity { closed, ..city }, pass));
        }
        (city, times, flows, trips, routed) = (stepped, next, next_flows, after, after_routed);
    }
    Ok((StarterCity { closed, ..city }, SETTLING_PASSES))
}

/// `flows`, kept by the link each movement is from and the one it turns into, on the movements
/// `keys` names, in their order; none on a movement they do not hold, and none at all if they
/// hold none.
fn flows_on(keys: &[(LinkId, Option<LinkId>)], flows: &[(LinkId, Option<LinkId>, f64)]) -> Vec<f64> {
    if flows.is_empty() {
        return Vec::new();
    }
    let by: std::collections::HashMap<(LinkId, Option<LinkId>), f64> = flows.iter().map(|&(l, to, f)| ((l, to), f)).collect();
    keys.iter().map(|k| by.get(k).copied().unwrap_or(0.0)).collect()
}

/// `city` with its trips spread by the game's gravity model, as [`settled_in`] gives it.
pub fn settled(city: &StarterCity, meso_: &MesoDefaults, macro_: &MacroDefaults) -> StarterCity {
    settled_in(city, meso_, macro_).0
}

/// What a round of development reads: the quantitative city that prices the blocks, how far
/// apart it takes them, the pro forma that says where new floor pays, how long a round is, the
/// elasticity by which a block's floor answers its price in one and the share a round adds to
/// the city's workers, the city as founded, whose mean prices the pro
/// forma's value over cost is read at, whether the city is open, its workers moving freely
/// to and from the wider economy at the founded city's expected utility, and the levy the city
/// charges on building homes.
#[derive(Debug, Clone)]
pub struct DevelopmentDefaults {
    pub arsw: sim_core::arsw::Arsw,
    pub times: BlockTimes,
    pub pro_forma: sim_core::proforma::ProForma,
    /// How long a round is, s.
    pub round: f64,
    /// The elasticity by which a block's floor of a kind answers its price over break-even in a
    /// round ([`sim_core::proforma::ProForma::growth`]).
    pub elasticity: f64,
    /// The share a round adds to the city's workers against those it held before, where the city
    /// is not open.
    pub growth: f64,
    /// The city as founded, the starter city unless [`Self::founded_on`] or [`Self::open`]
    /// founds it on another.
    pub founded: Founding,
    /// Whether workers move freely to and from the wider economy, as they do not unless
    /// [`Self::open`] opens the city.
    pub open: bool,
    /// The levy on building floor for living, a share of its construction cost, none as the
    /// game loads. Floor for work is not levied, as no bound pack gives its value.
    pub levy: f64,
    /// The stages priced around the build period, none as the game loads: approval for floor of
    /// both kinds, and lease-up for floor for living only, as the lease-up urban-land-markets'
    /// pack exports is apartments' ([`binding::game_pro_forma_stages`]).
    pub stages: sim_core::proforma::Stages,
}

/// A block a round of development grew, and which of its floor.
#[derive(Debug, Clone, PartialEq)]
pub struct Growth {
    pub column: usize,
    pub row: usize,
    pub living: bool,
    pub work: bool,
}

impl DevelopmentDefaults {
    /// Reads the quantitative city, how far apart its blocks are, the pro forma, the pace and the
    /// regional growth under `root`, and founds the city on the starter city there as the game
    /// loads it ([`Game::load`]), its trips settled as the game splits them, not open.
    pub fn load(root: &Path) -> Result<Self, String> {
        let (_, defaults) = traffic_design(root)?;
        let ulm = pack::load(&root.join("packs/urban-land-markets.json")).map_err(|e| e.to_string())?;
        let (arsw, times) = (ArswDefaults::load(root)?.0, BlockTimes::load(root)?);
        let (round, elasticity, _) = binding::game_development_pace(&ulm, &defaults)?;
        let city = Game::load(root)?.city().clone();
        let founded = founding(&city, &arsw, &times.times(&city)?)?;
        Ok(DevelopmentDefaults {
            arsw,
            times,
            pro_forma: ProFormaDefaults::load(root)?.0,
            round,
            elasticity,
            growth: binding::game_regional_growth(&ulm, &defaults)?,
            founded,
            open: false,
            levy: 0.0,
            stages: sim_core::proforma::Stages::default(),
        })
    }

    /// The pro forma the floor for living is built under, paying the levy as it pays the fees.
    fn levied(&self) -> sim_core::proforma::ProForma {
        sim_core::proforma::ProForma { levy: self.levy, ..self.pro_forma }
    }

    /// The stages floor for work is priced with: approval, and no lease-up.
    fn work_stages(&self) -> sim_core::proforma::Stages {
        sim_core::proforma::Stages { lease_up: 0.0, ..self.stages }
    }

    /// What a unit of new floor for living and for work would leave for `b`'s land, as
    /// [`BlockValue::residuals`] gives it under the pro forma, the floor for living paying the
    /// levy as it pays the fees, each priced with its [`Self::stages`].
    pub fn residuals(&self, b: &BlockValue) -> (Option<f64>, Option<f64>) {
        (
            b.floor_price.map(|x| self.levied().residual_staged(x, self.stages)),
            b.commercial_price.map(|x| self.pro_forma.residual_staged(x, self.work_stages())),
        )
    }

    /// The shares a round grows `b`'s floor for living and for work by at its prices, none where
    /// new floor of the kind does not pay, the floor for living paying the levy, each priced
    /// with its [`Self::stages`].
    pub fn growths(&self, b: &BlockValue) -> (f64, f64) {
        let grows = |p: &sim_core::proforma::ProForma, price: Option<f64>, s| price.map_or(0.0, |x| p.growth_staged(x, self.elasticity, s));
        (grows(&self.levied(), b.floor_price, self.stages), grows(&self.pro_forma, b.commercial_price, self.work_stages()))
    }

    /// What the levy takes on building a dwelling, in dollars of `l`'s year.
    pub fn levy_a_dwelling(&self, l: &LevyDefaults) -> f64 {
        self.levy * l.cost
    }

    /// These defaults founded as `city`, not the starter city, open as they were: prices are read
    /// against its means and, where the city is not open, its workers are those the regional
    /// growth grows from.
    pub fn founded_on(self, city: &StarterCity) -> Result<Self, String> {
        let founded = founding(city, &self.arsw, &self.times.times(city)?)?;
        Ok(DevelopmentDefaults { founded, ..self })
    }

    /// These defaults founded as `game`'s city was: as the game holds it ([`Game::founding`]),
    /// or as its city stands if it holds none, open as they were.
    pub fn founded_for(self, game: &Game) -> Result<Self, String> {
        match game.founding() {
            Some(founded) => Ok(DevelopmentDefaults { founded, ..self }),
            None => self.founded_on(game.city()),
        }
    }

    /// These defaults with the city open, founded as `city`: workers move freely to and from the
    /// wider economy at the expected utility `city` has, and prices are read against its means.
    pub fn open(self, city: &StarterCity) -> Result<Self, String> {
        let founded = founding(city, &self.arsw, &self.times.times(city)?)?;
        Ok(DevelopmentDefaults { founded, open: true, ..self })
    }

    /// `city`'s blocks under the quantitative city at the times between them
    /// [`BlockTimes::times`] gives: as [`held_block_values`] gives them where the city is not
    /// open, and as [`open_block_values`] does where it is.
    pub fn values(&self, city: &StarterCity) -> Result<Vec<BlockValue>, String> {
        Ok(self.priced(city)?.0)
    }

    /// `city`'s blocks as [`Self::values`] gives them, and the workers it holds against those the
    /// city as founded held: those its demand gives where the city is not open.
    pub fn priced(&self, city: &StarterCity) -> Result<(Vec<BlockValue>, f64), String> {
        let times = self.times.times(city)?;
        match self.open {
            true => open_block_values(city, &self.arsw, &times, &self.founded),
            false => Ok((held_block_values(city, &self.arsw, &times, &self.founded)?, city.demand.workers)),
        }
    }

    /// One round of development: where the city is not open, its workers first grow by the
    /// regional growth; then on each block where new floor for living leaves something for its
    /// land, levied, at the prices `city` has with them, each use with dwellings grows by the
    /// share [`Self::growths`] gives at the block's floor price, rounded up to whole dwellings,
    /// and where new floor for work does, each use with floor or leasable area grows by the share
    /// at its commercial price, rounded up to whole square metres. Where the level sets a
    /// [`Permit`], a block's floor of each kind grows only as far as the permit lets it, by a
    /// smaller share rounded down where its share would take it past. Returns the
    /// city's grown demand, its workers among it, and the blocks that grew, none in a round where
    /// new floor pays nowhere though the workers grew; the prices are those before the round's
    /// new floor, and the next round solves them again.
    pub fn develop(&self, city: &StarterCity) -> Result<(Demand, Vec<Growth>), String> {
        let mut demand = city.demand.clone();
        if !self.open {
            demand.workers *= 1.0 + self.growth;
        }
        let city = &StarterCity { demand: demand.clone(), ..city.clone() };
        let mut grown = Vec::new();
        let permit = city.demand.permit;
        // The share a block's floor of one kind grows by, and whether that is short of the step,
        // from what the block holds and what the permit lets it hold.
        let share = |held: f64, most: Option<f64>, step: f64| match most {
            Some(most) if held * (1.0 + step) > most => ((most / held - 1.0).max(0.0), true),
            _ => (step, false),
        };
        let grow = |x: &mut Option<f64>, (s, short): (f64, bool)| {
            if let Some(x) = x {
                let to = *x * (1.0 + s);
                *x = if short { to.floor() } else { to.ceil() };
            }
        };
        for b in self.values(city)? {
            let (homes, offices) = self.growths(&b);
            let (mut living, mut work) = (homes > 0.0, offices > 0.0);
            if !(living || work) {
                continue;
            }
            let on_block = |u: &city::Block| (u.column, u.row) == (b.column, b.row);
            let held = |blocks: &[city::Block]| {
                let on: Vec<&city::Block> = blocks.iter().filter(|u| on_block(u)).collect();
                let dwellings: f64 = on.iter().map(|u| u.dwellings.unwrap_or(0.0)).sum();
                let floor: f64 = on.iter().map(|u| u.floor_area.unwrap_or(0.0) + u.leasable_area.unwrap_or(0.0)).sum();
                (dwellings, floor)
            };
            let (dwellings, floor) = held(&demand.blocks);
            let homes = share(dwellings, permit.and_then(|p| p.dwellings), homes);
            let offices = share(floor, permit.and_then(|p| p.floor_area), offices);
            for u in demand.blocks.iter_mut().filter(|u| on_block(u)) {
                if living {
                    grow(&mut u.dwellings, homes);
                }
                if work {
                    grow(&mut u.floor_area, offices);
                    grow(&mut u.leasable_area, offices);
                }
            }
            let (grown_dwellings, grown_floor) = held(&demand.blocks);
            living &= grown_dwellings > dwellings;
            work &= grown_floor > floor;
            if living || work {
                grown.push(Growth { column: b.column, row: b.row, living, work });
            }
        }
        Ok((demand, grown))
    }
}

/// Webster's rule for a signal's cycle, with the id of the set its coefficients came from.
/// Nothing in the loop runs it: the city's signals keep the level's plan, and
/// [`webster_plan`] times one for comparison.
#[derive(Debug, Clone)]
pub struct SignalDefaults {
    pub set: String,
    pub webster: Webster,
}

impl SignalDefaults {
    /// Reads Webster's coefficients from traffic-design's pack, and checks the gameplay defaults
    /// for how a plan is timed by them, under `root`.
    pub fn load(root: &Path) -> Result<Self, String> {
        let (td, defaults) = traffic_design(root)?;
        let (set, webster) = binding::game_webster(&td, &defaults)?;
        Ok(SignalDefaults { set, webster })
    }
}
/// `defaults` with an entry named `id` standing again, as a default would beside the figure the
/// pack has come to carry.
#[cfg(test)]
fn standing(defaults: &ChoicesFile, id: &str) -> ChoicesFile {
    let mut d = defaults.clone();
    let mut c = d.entries[0].clone();
    c.id = id.to_owned();
    d.entries.push(c);
    d
}

/// traffic-design's pack and the gameplay defaults, under `root`.
fn traffic_design(root: &Path) -> Result<(Pack, ChoicesFile), String> {
    let corpora = corpora_names(&root.join("corpora.toml"))?;
    let known: Vec<&str> = corpora.iter().map(String::as_str).collect();
    let defaults = load_choices(&root.join("gameplay-defaults.toml"), &known)?;
    let td = pack::load(&root.join("packs/traffic-design.json")).map_err(|e| e.to_string())?;
    Ok((td, defaults))
}

/// One of the city's blocks under the quantitative city: the shares of the city's workers who
/// live and work on it, and its prices, each against a mean over the blocks that have one, the
/// city's own or, in the open city, the founded city's.
#[derive(Debug, Clone, PartialEq)]
pub struct BlockValue {
    pub column: usize,
    pub row: usize,
    pub residents: f64,
    pub workers: f64,
    /// The price of a dwelling's floor, if the block has dwellings.
    pub floor_price: Option<f64>,
    /// The price of a m² of commercial floor, if the block has any.
    pub commercial_price: Option<f64>,
    /// What its land earns, every block's land the same.
    pub land_rent: f64,
}

impl BlockValue {
    /// What a unit of new floor for living and for work would leave for the block's land under
    /// the pro forma `p`, at the block's prices, as a share of what building it costs; none where
    /// the block has no such floor to price it by.
    pub fn residuals(&self, p: &sim_core::proforma::ProForma) -> (Option<f64>, Option<f64>) {
        (self.floor_price.map(|x| p.residual(x)), self.commercial_price.map(|x| p.residual(x)))
    }
}

/// Each of the city's blocks under the quantitative city `m`, from the south-west, a row at a
/// time. A block's floor for living is its dwellings and its floor for work its uses' floor
/// area and leasable area; its land is that of every block and its fundamentals one. `times[i][j]`
/// is the time from the i-th block to the j-th, s, as [`BlockTimes::times`] gives it. Nothing
/// acts on the values; they are the model's answer for the city as it stands, its prices against
/// its own means, as a city holding its workers would give them.
pub fn block_values(city: &StarterCity, m: &sim_core::arsw::Arsw, times: &[Vec<f64>]) -> Result<Vec<BlockValue>, String> {
    let (cells, blocks, e) = block_equilibrium(city, m, times)?;
    let rent = e.land_rent(m, &blocks);
    let means = [mean_price(&e.floor_price), mean_price(&e.commercial_price), mean_price(&rent)];
    Ok(valued(&cells, &e, &rent, means.map(|x| 1.0 / x)))
}

/// `city`'s blocks as [`block_values`] gives them, but priced against the city `founded`'s means
/// rather than its own, and with the city holding the workers its demand gives against those
/// `founded` held: on the same floor every share stays and every price rises as the workers to
/// [`sim_core::arsw::Arsw::price_in_workers`].
pub fn held_block_values(
    city: &StarterCity,
    m: &sim_core::arsw::Arsw,
    times: &[Vec<f64>],
    founded: &Founding,
) -> Result<Vec<BlockValue>, String> {
    let (cells, blocks, e) = block_equilibrium(city, m, times)?;
    let rent = e.land_rent(m, &blocks);
    let level = city.demand.workers.powf(m.price_in_workers());
    Ok(valued(&cells, &e, &rent, founded.means.map(|x| level / x)))
}

/// What the city as founded sets for the cities development makes of it: its expected utility,
/// which workers in the wider economy can have, and the mean prices new floor is priced against.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Founding {
    /// The city's expected utility on the solver's one worker, as [`sim_core::arsw::Equilibrium`]
    /// gives it.
    pub utility: f64,
    /// Its mean price of floor for living and for work, and of its land's rent, on one worker,
    /// each over the blocks that have one.
    pub means: [f64; 3],
    /// Its price of a dwelling's floor averaged over its dwellings rather than its blocks,
    /// against the mean over its blocks: what its average dwelling is priced at.
    pub dwelling_price: f64,
    /// Its price of a m² of floor for work averaged over that floor rather than its blocks,
    /// against the mean over its blocks: what its average m² of floor for work is priced at.
    pub work_price: f64,
}

/// `city` as founded under `m` at `times`, as [`block_values`] takes them.
pub fn founding(city: &StarterCity, m: &sim_core::arsw::Arsw, times: &[Vec<f64>]) -> Result<Founding, String> {
    let (_, blocks, e) = block_equilibrium(city, m, times)?;
    let rent = e.land_rent(m, &blocks);
    let means = [mean_price(&e.floor_price), mean_price(&e.commercial_price), mean_price(&rent)];
    let floor: f64 = blocks.iter().map(|b| b.residential_floor).sum();
    let priced: f64 = blocks.iter().zip(&e.floor_price).map(|(b, p)| b.residential_floor * p).sum();
    let work: f64 = blocks.iter().map(|b| b.commercial_floor).sum();
    let work_priced: f64 = blocks.iter().zip(&e.commercial_price).map(|(b, p)| b.commercial_floor * p).sum();
    Ok(Founding { utility: e.utility, means, dwelling_price: priced / floor / means[0], work_price: work_priced / work / means[1] })
}

/// `city`'s blocks as [`block_values`] gives them, but in the open city: workers move freely
/// between the city and the wider economy at the expected utility the city `founded` had, so the
/// city draws as many as hold it there ([`sim_core::arsw::Arsw::open`]), and its prices rise or
/// fall with them, each against the founded city's mean. Returns the values and the workers
/// against those the founded city held.
pub fn open_block_values(
    city: &StarterCity,
    m: &sim_core::arsw::Arsw,
    times: &[Vec<f64>],
    founded: &Founding,
) -> Result<(Vec<BlockValue>, f64), String> {
    let (cells, blocks, e) = block_equilibrium(city, m, times)?;
    let rent = e.land_rent(m, &blocks);
    let workers = m.open(&e, founded.utility)?;
    let level = workers.powf(m.price_in_workers());
    Ok((valued(&cells, &e, &rent, founded.means.map(|x| level / x)), workers))
}

/// The mean of the prices a city's blocks have, over those that have one.
fn mean_price(x: &[f64]) -> f64 {
    let had: Vec<f64> = x.iter().copied().filter(|&v| v > 0.0).collect();
    had.iter().sum::<f64>() / had.len() as f64
}

/// The blocks at `cells` under `e`, each price and `rent` times its entry in `scale`, floor for
/// living, for work and land.
fn valued(cells: &[(usize, usize)], e: &sim_core::arsw::Equilibrium, rent: &[f64], scale: [f64; 3]) -> Vec<BlockValue> {
    let priced = |v: f64, k: usize| (v > 0.0).then(|| v * scale[k]);
    cells
        .iter()
        .enumerate()
        .map(|(i, &(column, row))| BlockValue {
            column,
            row,
            residents: e.residents[i],
            workers: e.workers[i],
            floor_price: priced(e.floor_price[i], 0),
            commercial_price: priced(e.commercial_price[i], 1),
            land_rent: priced(rent[i], 2).unwrap_or(0.0),
        })
        .collect()
}

/// `commutes[i][j]`, the share of the city's workers living on the i-th of its blocks and
/// working on the j-th under the quantitative city `m`, the blocks in the order of
/// [`block_values`] and `times` as it takes them.
pub fn block_commutes(city: &StarterCity, m: &sim_core::arsw::Arsw, times: &[Vec<f64>]) -> Result<Vec<Vec<f64>>, String> {
    Ok(block_equilibrium(city, m, times)?.2.commutes)
}

/// The city's blocks, their floor as the quantitative city takes it, and its equilibrium on them.
#[allow(clippy::type_complexity)]
fn block_equilibrium(
    city: &StarterCity,
    m: &sim_core::arsw::Arsw,
    times: &[Vec<f64>],
) -> Result<(Vec<(usize, usize)>, Vec<sim_core::arsw::Block>, sim_core::arsw::Equilibrium), String> {
    use sim_core::arsw::{equilibrium, Block};
    let cells = block_cells(city);
    let blocks: Vec<Block> = cells
        .iter()
        .map(|&cell| {
            let (mut residential_floor, mut commercial_floor) = (0.0, 0.0);
            for b in city.demand.blocks.iter().filter(|b| (b.column, b.row) == cell) {
                residential_floor += b.dwellings.unwrap_or(0.0);
                commercial_floor += b.floor_area.unwrap_or(0.0) + b.leasable_area.unwrap_or(0.0);
            }
            Block { residential_floor, commercial_floor, land: 1.0, productivity: 1.0, amenity: 1.0 }
        })
        .collect();
    let e = equilibrium(m, &blocks, times)?;
    Ok((cells, blocks, e))
}

/// The rolling noise beside a block, by [`Game::block_noise`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BlockNoise {
    pub column: usize,
    pub row: usize,
    /// The A-weighted rolling sound power of its kerbs' traffic, dB re 10⁻¹² W, or `None` if
    /// nothing has driven them.
    pub db: Option<f64>,
}

/// The road noise at a block's façades, by [`Game::block_lden`].
#[derive(Debug, Clone, PartialEq)]
pub struct BlockLden {
    pub column: usize,
    pub row: usize,
    /// The day–evening–night level at the façade beside each kerb, dB, in the order of
    /// [`StarterCity::kerbs`], or `None` where nothing passes it in a day.
    pub sides: Vec<Option<f64>>,
    /// The level at its most exposed façade, the loudest side's.
    pub db: Option<f64>,
}

/// What road noise does to the city's dwellings, by [`Game::noise_health`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct NoiseHealth {
    pub dwellings: f64,
    /// The day–evening–night level the average dwelling hears at its most exposed façade, dB,
    /// over the dwellings on blocks something passes.
    pub average: f64,
    /// The level at the loudest block with dwellings, and at the loudest block, dB.
    pub loudest_home: f64,
    pub loudest_block: f64,
    /// The dwellings whose level is above the effect's threshold.
    pub above: f64,
    /// The relative risk of ischaemic heart disease over the dwellings, against none above the
    /// threshold.
    pub relative_risk: f64,
}

/// How the road noise annoys the residents of the city's dwellings, by [`Game::noise_annoyance`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct NoiseAnnoyance {
    pub dwellings: f64,
    /// The dwellings whose residents are highly annoyed, each block's at the curve's share for
    /// its level, and that as a share of all the dwellings, %.
    pub highly_annoyed: f64,
    pub share: f64,
    /// The curve's share at the quietest and at the loudest block with dwellings that something
    /// passes, %.
    pub quietest_home: f64,
    pub loudest_home: f64,
}

/// What the walking and cycling the city's trips make is worth to health by WHO HEAT, by
/// [`Game::active_health`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ActiveHealth {
    /// Person trips a day, and those walked.
    pub persons: f64,
    pub walked: f64,
    /// The share of the week a worker walks, and cycles, who makes the commutes a week of the
    /// gameplay default `heat-commutes-a-week`, each walking and cycling the day's mean per
    /// person trip.
    pub walking: f64,
    pub cycling: f64,
    /// HEAT's reduction in all-cause mortality risk at those shares, walking's and cycling's.
    pub walking_off: f64,
    pub cycling_off: f64,
}

/// Non-exhaust PM2.5 emitted beside a block, by [`Game::block_pm25`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BlockPm25 {
    pub column: usize,
    pub row: usize,
    /// kg so far.
    pub kg: f64,
}

/// WHO HEAT's all-cause mortality benefit of walking, from urban-environment-health's pack, with
/// the id of its set, and how many one-way commutes a worker makes a week.
#[derive(Debug, Clone)]
pub struct HeatDefaults {
    pub set: String,
    pub walking: sim_core::health::ActiveTravelBenefit,
    pub cycling: sim_core::health::ActiveTravelBenefit,
    /// One-way commutes a worker makes a week, from the gameplay default `heat-commutes-a-week`.
    pub commutes: f64,
}

impl HeatDefaults {
    /// Reads HEAT's walking and cycling benefits and the commutes a week under `root`.
    pub fn load(root: &Path) -> Result<Self, String> {
        let (_, defaults) = traffic_design(root)?;
        let ueh = pack::load(&root.join("packs/urban-environment-health.json")).map_err(|e| e.to_string())?;
        let (set, [walking, cycling]) = binding::game_heat(&ueh)?;
        Ok(HeatDefaults { set, walking, cycling, commutes: binding::game_heat_commutes(&defaults)? })
    }

    /// The share of the week a worker living on each block spends walking or cycling to and from
    /// work, the mean over where its workers work: `commutes[i][j]` the share living on the i-th
    /// block and working on the j-th, `share[i][j]` the share of those commutes made by the mode
    /// and `time[i][j]` the trip by it, s. A block nobody lives on goes none. Only commutes
    /// count, not any other walking or cycling.
    pub fn commute_activity(&self, commutes: &[Vec<f64>], share: &[Vec<f64>], time: &[Vec<f64>]) -> Vec<f64> {
        const WEEK: f64 = 7.0 * 86_400.0;
        commutes
            .iter()
            .enumerate()
            .map(|(i, row)| {
                let living: f64 = row.iter().sum();
                if living <= 0.0 {
                    return 0.0;
                }
                let spent: f64 = row.iter().enumerate().map(|(j, &c)| c * share[i][j] * time[i][j]).sum();
                spent / living * self.commutes / WEEK
            })
            .collect()
    }
}

/// What each of the city's ends sends in in `hour` of a weekday, vehicles a second, in the
/// order of [`StarterCity::ends`]: the trips leaving the land at it in that hour, each use at
/// its own land use's share. Land is checked when the game loads.
pub fn end_rates(city: &StarterCity, macro_: &MacroDefaults, hour: usize) -> Vec<f64> {
    let sent = |end| city.land_at(end).iter().map(|&l| macro_.departures_in(l, hour).expect("land is checked on load")).sum::<f64>();
    city.ends().iter().map(|e| sent(e) / 3600.0).collect()
}

/// What each of the city's gates sends in in `hour` of a weekday, vehicles a second, in the
/// order of [`StarterCity::gates`]: the first of [`end_rates`].
pub fn gate_rates(city: &StarterCity, macro_: &MacroDefaults, hour: usize) -> Vec<f64> {
    let mut rates = end_rates(city, macro_, hour);
    rates.truncate(city.gates().len());
    rates
}

/// The hour of the day in which the city's ends together send in the most; the earliest, if
/// two tie.
pub fn busiest_hour(city: &StarterCity, macro_: &MacroDefaults) -> usize {
    let sent = |h| end_rates(city, macro_, h).iter().sum::<f64>();
    (0..24).fold(0, |best, h| if sent(h) > sent(best) { h } else { best })
}

/// The city's trips in `hour`: each end's vehicles spread over the other ends, each drawing by
/// what it sends, and each end's trips starting and ending on its links by their shares
/// ([`End::share`]). No trip ends where it started. If the city carries a deterrence, NCHRP 365's gamma friction
/// factor as [`settled`] sets it or ARSW's commuting decay as [`Game::set_near`] does, what an
/// end sends to the blocks keeps its share of the whole but spreads over them by it, so a near
/// block draws more than a far one ([`distribute_near`](sim_core::trips::distribute_near)); what
/// it sends to the gates does not change, as a gate stands for many sites beyond it. A city that
/// carries none, as one is parsed, spreads its trips by what each end sends alone. If the
/// gravity model's form is doubly constrained ([`binding::TripDistribution::doubly`]) and the
/// city's deterrence is its friction factor, the table is then balanced so each end's links
/// draw what they send as well ([`sim_core::trips::balance`]), the gates' trips with the rest;
/// play's form is singly constrained.
pub fn city_trips(city: &StarterCity, macro_: &MacroDefaults, hour: usize) -> Vec<Trips> {
    let ends = city.ends();
    let rates = end_rates(city, macro_, hour);
    let spread = |links: fn(&End) -> &Vec<LinkId>| -> Vec<(LinkId, f64)> {
        ends.iter().zip(&rates).flat_map(|(e, &r)| links(e).iter().zip(&e.share).map(move |(&l, &s)| (l, r * s))).collect()
    };
    let (origins, destinations) = (spread(|e| &e.on), spread(|e| &e.off));
    let allowed = |o, d| !ends.iter().any(|e: &End| e.on.contains(&o) && e.off.contains(&d));
    let Some(near) = &city.deterrence else { return distribute(&origins, &destinations, allowed) };
    let block = |link: LinkId, on: bool| {
        ends.iter().find(|e| if on { e.on.contains(&link) } else { e.off.contains(&link) }).and_then(|e| match e.place {
            Place::Block(c, r, _) => Some((c, r)),
            Place::Gate(_) => None,
        })
    };
    let apart = |o, d| near.time(block(o, true)?, block(d, false)?);
    let trips = sim_core::trips::distribute_near(&origins, &destinations, allowed, apart, |t| near.falloff.weight(t));
    let gravity = Falloff::Gamma { b: macro_.distribution.b, c: macro_.distribution.c };
    if !(macro_.distribution.doubly && near.falloff == gravity) {
        return trips;
    }
    sim_core::trips::balance(&trips, &destinations, macro_.distribution.settled, BALANCING_PASSES).0
}

/// The most passes [`city_trips`] makes balancing the gravity model's table to what each end
/// draws, when its form is doubly constrained ([`binding::TripDistribution::doubly`]); it stops
/// sooner once no end's links miss what they draw by more than `trip-distribution-feedback`'s
/// share.
pub const BALANCING_PASSES: usize = 100;

/// `trips`, between the links of the ends `from`, spread again over the links of `to`, the same
/// ends in the same order, which send `sent`: what passed between two ends passes between them
/// still, between each link one starts trips on and each the other ends them on by the links'
/// shares ([`End::share`]), from every end to every other that sends anything, in the order
/// [`city_trips`] gives. As the
/// city's trips are spread by each end's rate alone, they are the trips `city_trips` gives on
/// `to`'s links, and the heavy trips among them keep step with them.
fn respread(from: &[End], to: &[End], sent: &[f64], trips: &[Trips]) -> Vec<Trips> {
    let end = |link: LinkId, on: bool| {
        from.iter().position(|e| if on { e.on.contains(&link) } else { e.off.contains(&link) }).expect("every trip runs between ends")
    };
    let mut between = vec![vec![0.0; to.len()]; to.len()];
    for t in trips {
        between[end(t.origin, true)][end(t.destination, false)] += t.rate;
    }
    let mut out = Vec::new();
    for (i, (a, row)) in to.iter().zip(&between).enumerate() {
        for (&origin, &from) in a.on.iter().zip(&a.share) {
            for (j, (b, &rate)) in to.iter().zip(row).enumerate() {
                if i != j && sent[j] > 0.0 {
                    out.extend(b.off.iter().zip(&b.share).map(|(&destination, &to)| Trips { origin, destination, rate: rate * from * to }));
                }
            }
        }
    }
    out
}

/// The heavy vehicles among `trips`, the city's in `hour`, each trip's rate scaled by its heavy
/// share: the larger of the shares of its ends' trips that are heavy. An end's heavy departures
/// are `ends.share_130` of those from industrial parks (land use 130), and, from a land counted
/// in dwellings, `ends.per_dwelling` over its rate's trip ends a dwelling; a daily share is
/// taken to hold in each hour.
pub fn heavy_trips(city: &StarterCity, macro_: &MacroDefaults, ends: HeavyEnds, hour: usize, trips: &[Trips]) -> Vec<Trips> {
    let city_ends = city.ends();
    let shares: Vec<f64> = city_ends
        .iter()
        .map(|e| {
            let (mut heavy, mut all) = (0.0, 0.0);
            for land in city.land_at(e) {
                let n = macro_.departures_in(land, hour).expect("land is checked on load");
                all += n;
                if land.land_use() == "130" {
                    heavy += ends.share_130 * n;
                }
                let rate = macro_.rate(land.land_use()).expect("land is checked on load");
                if rate.intensity == Intensity::Dwellings {
                    heavy += (ends.per_dwelling / rate.daily).min(1.0) * n;
                }
            }
            if all > 0.0 {
                heavy / all
            } else {
                0.0
            }
        })
        .collect();
    let at = |f: &dyn Fn(&End) -> bool| city_ends.iter().position(f).map_or(0.0, |i| shares[i]);
    trips
        .iter()
        .map(|t| {
            let share = at(&|e| e.on.contains(&t.origin)).max(at(&|e| e.off.contains(&t.destination)));
            Trips { rate: t.rate * share, ..*t }
        })
        .collect()
}

/// The share of the flow through each link that is heavy, by link id: the flow of `a`'s marked
/// trips, the heavy trips as [`route_with`] follows them on the routes it finds, over all of its
/// flow through the link, and no more than all of it; all 0 if `a` marked none. The heavy trips
/// share the routes of the trips between the same ends in the proportions Frank–Wolfe's own
/// steps put them on, which equilibrium leaves open, so a link's share is one of many the same
/// flows allow.
pub fn heavy_shares(meso: &MesoSim, a: &Assignment) -> Vec<f64> {
    let links = meso.graph().link_count();
    let (mut all, mut through) = (vec![0.0; links], vec![0.0; links]);
    if a.marked.len() != a.flows.len() {
        return all;
    }
    for ((arc, &f), &m) in assign::arcs_at(meso, &a.flows).iter().zip(&a.flows).zip(&a.marked) {
        all[arc.link.0] += f;
        through[arc.link.0] += m;
    }
    through.iter().zip(&all).map(|(&h, &f)| if f > 0.0 { (h / f).min(1.0) } else { 0.0 }).collect()
}

/// The people an hour's trips carry, the time they spend walking and cycling, and the distance
/// its vehicles drive, as the split by mode gives them, each a second of the hour: only the
/// light vehicles' person trips are split, and every trip driven or cycled takes its whole
/// length, its cheapest route on the city's streets and its ends' distances beyond the gates, at
/// the traveller's cycling speed if cycled, and every trip walked its walk at the walking speed.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Travel {
    /// Person trips a second.
    pub persons: f64,
    /// Person trips walked a second.
    pub walked: f64,
    /// Person-seconds walked a second.
    pub walking: f64,
    /// Person-seconds cycled a second.
    pub cycling: f64,
    /// Vehicle-metres driven a second, heavy vehicles' among them.
    pub driving: f64,
    /// Those of the vehicle-metres driven by trips with an end on a block.
    pub block_driving: f64,
}

/// `trips`, the city's in some hour, split by mode as `split` has it, with what each end then
/// sends in, vehicles a second, in the order of [`StarterCity::ends`], and what the trips carry,
/// walk, cycle and drive. Each trip's light vehicles, its rate less its rate in `heavy` if given,
/// become person trips at NCHRP 758's baseline, divide among the modes by the work mode choice, and drive the vehicles those
/// trips would ([`vehicles_per_ite_vehicle`]); its heavy vehicles are not split. A trip's car
/// time and length are its cheapest route's on `network` at `flows` on its arcs, as an
/// assignment gives them, or with no flow on it if there are none, and beyond the ends it runs
/// to and from the distance `split` gives each, at meso's free speed. Its walk is the shortest
/// way on foot between its links ([`LaneGraph::on_foot`](sim_core::network::LaneGraph::on_foot)),
/// along any street either way and those closed to vehicles too, and the same distances beyond
/// the ends. A trip from outside the cordon's blocks to one inside them pays its charge on each
/// vehicle.
fn split_trips(
    city: &StarterCity,
    network: &MesoSim,
    bpr: Bpr,
    split: &Split,
    (trips, heavy): (&[Trips], Option<&[Trips]>),
    flows: &[f64],
) -> Result<(Vec<f64>, Vec<Trips>, Travel), String> {
    let ends = city.ends();
    let end = |on: bool, link: LinkId| {
        ends.iter().position(|e| if on { e.on.contains(&link) } else { e.off.contains(&link) }).expect("every trip runs between ends")
    };
    let inside = |i: usize| split.cordon.holds(&ends[i]);
    let arcs = assign::arcs_at(network, flows);
    let cost: Vec<f64> = arcs.iter().enumerate().map(|(i, a)| a.time(bpr, flows.get(i).copied().unwrap_or(0.0))).collect();
    let routes = assign::cheapest_routes(network.graph().link_count(), &arcs, trips, &cost);
    let free_speed = network.flow_density().free_speed();
    let (model, s) = (&split.defaults.work.1, &split.defaults);
    let density = work_densities(city, &ends, &s.work_floor, s.traveller.employment_density);
    let mut rates = vec![0.0; ends.len()];
    let mut out = Vec::with_capacity(trips.len());
    let mut active = Travel::default();
    let mut on_foot: Vec<Option<sim_core::network::OnFoot>> = vec![None; network.graph().link_count()];
    for (k, (t, route)) in trips.iter().zip(&routes).enumerate() {
        let (o, d) = (end(true, t.origin), end(false, t.destination));
        let off_map = split.beyond[o] + split.beyond[d];
        let car_time = route.iter().map(|&i| cost[i]).sum::<f64>() + off_map / free_speed;
        let metres = route.iter().map(|&i| network.graph().link(arcs[i].link).length).sum::<f64>() + off_map;
        let walk =
            on_foot[t.origin.0].get_or_insert_with(|| network.graph().on_foot(t.origin)).to(network.graph(), t.destination) + off_map;
        debug_assert!(walk <= metres + 1e-6, "a walk of {walk} m is longer than the drive of {metres} m");
        let charge = if !inside(o) && inside(d) { split.cordon.charge } else { 0.0 };
        let commute = Commute { employment_density: density[d], ..s.traveller.commute(car_time, metres, walk, charge) };
        let shares = model.shares(&commute)?;
        let heavy = heavy.map_or(0.0, |h| h[k].rate);
        let rate = heavy + (t.rate - heavy) * vehicles_per_ite_vehicle(s.baseline, &shares, s.traveller.occupancy_3plus);
        rates[o] += rate;
        out.push(Trips { rate, ..*t });
        let persons = sim_core::trips::person_trips(t.rate - heavy, s.baseline);
        active.persons += persons;
        active.walked += persons * shares[5];
        active.walking += persons * shares[5] * walk / s.traveller.walk_speed;
        active.cycling += persons * shares[4] * metres / s.traveller.bike_speed;
        active.driving += rate * metres;
        if [o, d].iter().any(|&i| matches!(ends[i].place, Place::Block(..))) {
            active.block_driving += rate * metres;
        }
    }
    Ok((rates, out, active))
}

/// What each of the city's ends lies beyond its link, m, in the order of
/// [`StarterCity::ends`]: a gate's sites' mean distance, each weighted by what it sends in a
/// day, and a block's nothing.
fn beyond(city: &StarterCity, macro_: &MacroDefaults) -> Vec<f64> {
    city.ends()
        .iter()
        .map(|e| match e.place {
            Place::Gate(gate) => {
                let (mut sent, mut metres) = (0.0, 0.0);
                for site in city.sites_at(&gate) {
                    let n = macro_.departures(site).expect("land is checked on load");
                    sent += n;
                    metres += n * site.distance;
                }
                if sent > 0.0 {
                    metres / sent
                } else {
                    0.0
                }
            }
            Place::Block(..) => 0.0,
        })
        .collect()
}

/// Each link's turning shares, `(movement's link, share)`, and each sink's share leaving there,
/// as an assignment gives them.
#[derive(Debug, Clone, Default)]
pub struct Turns {
    pub turns: Vec<(LinkId, Vec<(LinkId, f64)>)>,
    pub sinks: Vec<(LinkId, f64)>,
}

impl Turns {
    /// Sets the shares on `meso`.
    pub fn set_on(&self, meso: &mut MesoSim) {
        for (link, shares) in &self.turns {
            meso.set_turns(*link, shares);
        }
        for &(link, share) in &self.sinks {
            meso.set_sink(link, share);
        }
    }

    /// Sets the shares on `lens`'s meso, which it draws its routes from.
    pub fn set_on_lens(&self, lens: &mut Lens) {
        for (link, shares) in &self.turns {
            lens.set_turns(*link, shares);
        }
        for &(link, share) in &self.sinks {
            lens.set_sink(link, share);
        }
    }
}

/// Routes `trips` on `meso`'s movements to user equilibrium under `bpr`, with the turning
/// shares out of each link it gives and each sink's share. A link no trip passes through has
/// no turning shares, and a sink none pass through a share of 0. A movement that
/// gives way is priced at the flow it gives way to, again until its capacity settles.
pub fn route(meso: &MesoSim, trips: &[Trips], bpr: Bpr) -> (Assignment, Turns) {
    route_from(meso, trips, bpr, None)
}

/// As [`route`], starting from `flows` on meso's arcs if there are any: an assignment of the
/// same trips on the same network, as a warm start.
pub fn route_from(meso: &MesoSim, trips: &[Trips], bpr: Bpr, flows: Option<&[f64]>) -> (Assignment, Turns) {
    route_with(meso, trips, &[], bpr, flows.map(|f| (f, &[][..])))
}

/// As [`route_from`], following `heavy`, the heavy trips among `trips`, on the routes found as
/// the assignment's marked trips (see [`assign::assign_meso_marked`]), from `from`'s flows and
/// marked flows if given.
pub fn route_with(meso: &MesoSim, trips: &[Trips], heavy: &[Trips], bpr: Bpr, from: Option<(&[f64], &[f64])>) -> (Assignment, Turns) {
    let (arcs, a) = assign::assign_meso_marked(meso, trips, heavy, bpr, ASSIGNMENT_CONVERGENCE, ASSIGNMENT_ROUNDS, from);
    let links = meso.graph().link_count();
    let turns = Turns { turns: a.all_turns(&arcs, links), sinks: a.sinks(&arcs, links) };
    (a, turns)
}

/// The city on the meso tier, at [`MESO_STEP`], using the amber as micro's vehicles do and
/// charging each start the time micro's IDM set loses reaching speed, each queue at a red line
/// what its slower head costs and each vehicle giving way the wait for its gap, if the defaults
/// say so, its ends sending and
/// its trips routed as in `hour`, spread by the game's gravity model ([`settled`]) if `city`
/// carries no deterrence.
pub fn meso_city(city: &StarterCity, meso: &MesoDefaults, macro_: &MacroDefaults, hour: usize) -> MesoSim {
    let city = &*spread(city, meso, macro_);
    let mut sim = meso_unrouted(city, meso, macro_, hour);
    let (_, turns) = route(&sim, &city_trips(city, macro_, hour), macro_.bpr.1);
    turns.set_on(&mut sim);
    sim
}

/// `city` as [`settled`] spreads its trips if it carries no deterrence, or as it is.
fn spread<'a>(city: &'a StarterCity, meso: &MesoDefaults, macro_: &MacroDefaults) -> std::borrow::Cow<'a, StarterCity> {
    match city.deterrence {
        Some(_) => std::borrow::Cow::Borrowed(city),
        None => std::borrow::Cow::Owned(settled(city, meso, macro_)),
    }
}

/// [`meso_city`] with its turns not yet routed.
fn meso_unrouted(city: &StarterCity, meso: &MesoDefaults, macro_: &MacroDefaults, hour: usize) -> MesoSim {
    let rates = end_rates(city, macro_, hour);
    let mut sim = city.build_meso(
        |g| {
            let mut sim = MesoSim::new(g, meso.flow_density.1.clone(), MESO_STEP);
            sim.set_stop_decision(meso.amber.1);
            sim.set_start_up(meso.start_up.1.clone());
            if let Some((_, lag)) = &meso.head_lag {
                sim.set_head_lag(lag.clone());
            }
            if let Some((_, slowing)) = meso.stood_slowing {
                sim.set_stood_slowing(slowing);
            }
            sim.set_approach_slowing(meso.approach_slowing.as_ref().map(|a| &a.1));
            sim.set_giving_way_delay(meso.giving_way_delay);
            sim.set_control_delay(macro_.control_delay.as_ref().map(|c| c.1));
            sim.set_pedestrian_turns(macro_.pedestrian_turns.as_ref().map(|p| p.1));
            sim
        },
        &rates,
        meso.left_turn.1,
    );
    if macro_.pedestrian_turns.is_some() {
        for (link, crosswalk) in crosswalks(city, &macro_.walkers) {
            sim.set_crosswalk(link, Some(crosswalk));
        }
    }
    sim
}

/// The crosswalk over the start of each link out of a junction of `city` with a crossing over
/// it: the walkers' expected flow over it, by `w`'s arrivals (see
/// [`Walkway::crossing_flows`](sim_core::walkway::Walkway::crossing_flows)), and its WALK and the
/// time to cross it at the clearance speed from the start of the green it runs beside.
pub fn crosswalks(city: &StarterCity, w: &CrossingWalkers) -> Vec<(LinkId, Crosswalk)> {
    let (way, crossings) = city.walkway();
    let flows = way.crossing_flows(w.arrivals, crossings.len());
    crossings
        .iter()
        .zip(flows)
        .map(|(c, pedestrians)| {
            let (start, _) = city.signals.green(c.phase);
            (c.out, Crosswalk { pedestrians, start, walked: w.walk + c.length / w.clearance_speed })
        })
        .collect()
}

/// A signal plan for the city timed by Webster's rule from the flows of one hour.
#[derive(Debug, Clone)]
pub struct WebsterPlan {
    pub hour: usize,
    /// The critical flow ratio of each phase, in the order the phases run: the flow on the lanes
    /// of the busiest approach in the phase at any junction, over those lanes' capacity on the
    /// meso curve, as every junction runs the one plan. The two left arrows each take the larger
    /// of theirs, as the plan gives both one length.
    pub flow_ratios: [f64; 4],
    /// The junction of each phase's busiest approach.
    pub junctions: [JunctionId; 4],
    /// Seconds each phase loses, as the level's plan has it: its green, amber and all-red less
    /// the share of the cycle a through movement in it passes flow, as macro reckons capacity.
    pub lost: f64,
    /// The plan: Webster's cycle for four phases' lost time and the ratios' sum, shared by
    /// [`webster::split`], each phase's green its share and its lost time less the level's amber
    /// and all-red, which follow it.
    pub signals: city::Signals,
}

/// The phases of [`city::Phase`], in the order they run.
const PHASES: [city::Phase; 4] = [city::Phase::EastWestLeft, city::Phase::EastWest, city::Phase::NorthSouthLeft, city::Phase::NorthSouth];

/// Times the city's plan by Webster's rule, `w`, from the flows routed in `hour` under the
/// level's plan, each phase's ratio its busiest approach's at any junction, its phases sharing
/// the cycle as `webster-green-split` has it. Refused if the junction is saturated, its ratios
/// summing to 1 or more, or if a phase's share leaves it no green.
pub fn webster_plan(
    city: &StarterCity,
    meso: &MesoDefaults,
    macro_: &MacroDefaults,
    w: &Webster,
    hour: usize,
) -> Result<WebsterPlan, String> {
    let (junctions, flow_ratios, lost) = critical_approaches(city, meso, macro_, hour)?;
    let y: f64 = flow_ratios.iter().sum();
    let s = &city.signals;
    let cycle = w.cycle(4.0 * lost, y).ok_or_else(|| format!("the plan is saturated in hour {hour}: Y = {y:.3}"))?;
    let green: Vec<f64> = webster::split(cycle, 4.0 * lost, &flow_ratios).iter().map(|e| e + lost - s.amber - s.all_red).collect();
    if green.iter().any(|&g| g <= 0.0) {
        return Err(format!("a Webster split of {cycle:.1} s leaves a phase no green: {green:?}"));
    }
    let signals = city::Signals { cycle, left_arrow: green[0], east_west_green: green[1], ..s.clone() };
    Ok(WebsterPlan { hour, flow_ratios, junctions, lost, signals })
}

/// The junction of each phase's busiest approach in `hour` under the level's plan, the
/// phases' ratios as [`WebsterPlan::flow_ratios`] gives them, and each phase's lost time.
fn critical_approaches(
    city: &StarterCity,
    meso: &MesoDefaults,
    macro_: &MacroDefaults,
    hour: usize,
) -> Result<([JunctionId; 4], [f64; 4], f64), String> {
    let city = &*spread(city, meso, macro_);
    let sim = meso_city(city, meso, macro_, hour);
    let (a, _) = route(&sim, &city_trips(city, macro_, hour), macro_.bpr.1);
    let (g, fd) = (sim.graph(), sim.flow_density());
    let phase = |lane| PHASES.iter().position(|&p| p == city.phase_of(g, lane)).unwrap();
    // The flow on each approach in each phase, by the phase of the lane its line is on.
    let mut flow = std::collections::HashMap::new();
    for (arc, &f) in assign::arcs(&sim).iter().zip(&a.flows) {
        let Some(to) = arc.to else {
            continue;
        };
        let m = sim.movements(arc.link).iter().find(|m| m.to == to).unwrap();
        if let Some(line) = m.signal {
            *flow.entry((arc.link, phase(line.lane))).or_insert(0.0) += f;
        }
    }
    let (mut ratios, mut at) = ([0.0_f64; 4], [JunctionId(0); 4]);
    let mut flow: Vec<_> = flow.into_iter().collect();
    flow.sort_by_key(|&((link, p), _)| (link.0, p));
    for ((link, p), f) in flow {
        let lanes = g.link(link).lanes.iter().filter(|&&l| phase(l) == p).count();
        let r = f / (lanes as f64 * fd.capacity());
        if r > ratios[p] {
            (ratios[p], at[p]) = (r, g.link(link).to);
        }
    }
    let (left, arrow) = if ratios[0] >= ratios[2] { (ratios[0], at[0]) } else { (ratios[2], at[2]) };
    Ok(([arrow, at[1], arrow, at[3]], [left, ratios[1], left, ratios[3]], lost_per_phase(city, &sim)?))
}

/// The plan [`webster_plan`] times from the hour of the day whose critical flow ratios sum
/// highest, as the gameplay default `webster-design-flows` has it: the hour a plan
/// too short would saturate first. Refused as [`webster_plan`] is for that hour.
pub fn webster_design_plan(city: &StarterCity, meso: &MesoDefaults, macro_: &MacroDefaults, w: &Webster) -> Result<WebsterPlan, String> {
    let city = &*spread(city, meso, macro_);
    let mut ys = Vec::new();
    for h in 0..24 {
        ys.push(critical_approaches(city, meso, macro_, h)?.1.iter().sum::<f64>());
    }
    let hour = (0..24).fold(0, |best, h| if ys[h] > ys[best] { h } else { best });
    webster_plan(city, meso, macro_, w, hour)
}

/// Seconds an east–west through movement of `sim`, the city on the meso tier, loses of its
/// phase: its green, amber and all-red less the share of the cycle it passes flow.
pub fn lost_per_phase(city: &StarterCity, sim: &MesoSim) -> Result<f64, String> {
    let g = sim.graph();
    let s = &city.signals;
    let m = (0..g.link_count())
        .flat_map(|l| sim.movements(LinkId(l)))
        .find(|m| m.signal.is_some_and(|line| city.phase_of(g, line.lane) == city::Phase::EastWest))
        .ok_or("the city has no east–west through movement")?;
    Ok(s.east_west_green + s.amber + s.all_red - sim.open_share(m) * s.cycle)
}

/// Each block of street in `g`: a link and the one back along it, the lower id first.
fn blocks(g: &LaneGraph) -> Vec<[LinkId; 2]> {
    (0..g.link_count())
        .filter_map(|l| {
            let link = g.link(LinkId(l));
            let back = (l + 1..g.link_count()).find(|&m| g.link(LinkId(m)).from == link.to && g.link(LinkId(m)).to == link.from)?;
            Some([LinkId(l), LinkId(back)])
        })
        .collect()
}

/// What a walker would wait to cross one block of street between its junctions, where no signal
/// stops traffic.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MidblockWait {
    /// The block's links, the lower id first.
    pub links: [LinkId; 2],
    /// The crossing's length, the street's width from kerb to kerb, m.
    pub length: f64,
    /// Vehicles a second the assignment routes along the block, both ways together.
    pub flow: f64,
    /// The gap the walker needs, s.
    pub critical_gap: f64,
    /// The mean wait of a walker arriving at random, s.
    pub wait: f64,
}

/// The wait to cross each block of `city` in `hour`, as the gameplay defaults
/// `midblock-crossing-wait` and `midblock-crossing-gap-set` have it: a crossing across the whole
/// street, in the two-way flow the assignment routes along the block under the level's plan.
pub fn midblock_waits(
    city: &StarterCity,
    meso: &MesoDefaults,
    macro_: &MacroDefaults,
    p: &PedestrianGapDefaults,
    hour: usize,
) -> Vec<MidblockWait> {
    let city = &*spread(city, meso, macro_);
    let sim = meso_city(city, meso, macro_, hour);
    let (a, _) = route(&sim, &city_trips(city, macro_, hour), macro_.bpr.1);
    let mut on = vec![0.0; sim.graph().link_count()];
    for (arc, &f) in assign::arcs(&sim).iter().zip(&a.flows) {
        on[arc.link.0] += f;
    }
    let length = city.grid.street_width();
    let critical_gap = p.gap.critical_gap(length, p.speed);
    blocks(sim.graph())
        .into_iter()
        .map(|links| {
            let flow = on[links[0].0] + on[links[1].0];
            MidblockWait { links, length, flow, critical_gap, wait: p.gap.wait(length, p.speed, flow) }
        })
        .collect()
}

/// What one frame did.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Frame {
    pub tick: Tick,
    /// Game time after the frame, s.
    pub time: f64,
}

/// What the camera sees, in the plan's metres: a box from `min` to `max`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct View {
    pub min: [f64; 2],
    pub max: [f64; 2],
}

impl View {
    /// The smallest view that takes in all of `graph`.
    pub fn all(graph: &LaneGraph) -> Self {
        let mut v = View { min: [f64::INFINITY; 2], max: [f64::NEG_INFINITY; 2] };
        for j in 0..graph.junction_count() {
            let p = graph.junction(JunctionId(j)).position;
            for (a, x) in p.into_iter().enumerate() {
                v.min[a] = v.min[a].min(x);
                v.max[a] = v.max[a].max(x);
            }
        }
        v
    }

    fn holds(&self, p: [f64; 2]) -> bool {
        (0..2).all(|a| self.min[a] <= p[a] && p[a] <= self.max[a])
    }

    /// For each link of `graph`, whether both its ends are in view: the links inside the lens.
    pub fn links(&self, graph: &LaneGraph) -> Vec<bool> {
        (0..graph.link_count())
            .map(|l| {
                let link = graph.link(LinkId(l));
                self.holds(graph.junction(link.from).position) && self.holds(graph.junction(link.to).position)
            })
            .collect()
    }
}

/// An assignment running off the frame: the hour whose trips it routes, the game time its
/// routes take effect, and its thread.
struct Pending {
    hour: usize,
    due: f64,
    job: JoinHandle<(Assignment, Turns)>,
}

/// What laying a city again reads of the game it carries on; see [`Game::laid`].
struct Basis {
    city: StarterCity,
    hour: usize,
    defaults: MicroDefaults,
    meso_defaults: MesoDefaults,
    macro_: MacroDefaults,
    seed: u64,
    network: Arc<MesoSim>,
    hours: Vec<(Vec<f64>, Arc<[Trips]>)>,
    ite: Vec<(Vec<f64>, Arc<[Trips]>)>,
    split: Option<Split>,
    fleet: Option<(IdmParams, Vec<Vec<Trips>>)>,
    bpr: Bpr,
    limit: Option<SpeedLimit>,
    free_car: IdmParams,
    streets: Vec<Option<SpeedLimit>>,
    pedestrians: Option<PedestrianDefaults>,
    founding_ends: Vec<[f64; 24]>,
    founding_vehicles: Option<Vec<(f64, f64)>>,
    heavy_ends: HeavyEnds,
    /// Whether the city's ends differ from the game's, so its trips are worked out again.
    recount: bool,
}

/// A city laid again, its lens not yet started; see [`Game::adopt`].
struct Laid {
    game: Game,
}

/// Streets whose works are done being laid open, off the frame: the game time they open at,
/// the segments, the city with them open, and the game's edits when the laying started.
struct Opening {
    due: f64,
    done: Vec<Segment>,
    done_streets: Vec<Street>,
    city: StarterCity,
    edits: u64,
    job: JoinHandle<Result<Laid, String>>,
}

/// A player's change to the streets: segments built, their works lasting so many game seconds,
/// or demolished, or a lattice point's junction controlled.
enum Change {
    Build(Vec<Segment>, f64),
    Demolish(Vec<Segment>),
    Control([usize; 2], Control),
    /// A street built by points, its works lasting so many game seconds, held to the limits on
    /// the junctions it makes.
    BuildStreet(Street, f64, StreetLimits),
    DemolishStreet(Street),
    ControlAt([f64; 2], Control),
}

/// A change being laid off the frame, with the game's edits when the laying started.
struct Later {
    change: Change,
    edits: u64,
    job: JoinHandle<Result<Laid, String>>,
}

/// A city being laid on a thread of its own; see [`Game::laying`].
pub struct Laying(JoinHandle<Result<Game, String>>);

impl Laying {
    /// Whether the laying is done, so that [`join`](Self::join) does not wait.
    pub fn is_finished(&self) -> bool {
        self.0.is_finished()
    }

    /// The game laid, waiting for it if need be; refused if a trip could no longer reach its end.
    pub fn join(self) -> Result<Game, String> {
        self.0.join().expect("a laying's thread panicked")
    }
}

/// The cars and heavy vehicles crossing each link a second in each hour of a weekday on
/// `network`, as [`Game::vehicles_by_hour`] routes them: `hours`' trips, and `heavy`'s, if any.
fn by_hour_on(network: &MesoSim, hours: &[(Vec<f64>, Arc<[Trips]>)], heavy: Option<&[Vec<Trips>]>, bpr: Bpr) -> Vec<Vec<(f64, f64)>> {
    let links = network.graph().link_count();
    hours
        .iter()
        .enumerate()
        .map(|(h, (_, trips))| {
            let mut hour = vec![(0.0, 0.0); links];
            let (a, _) = route_with(network, trips, heavy.map_or(&[], |hours| &hours[h][..]), bpr, None);
            let shares = heavy_shares(network, &a);
            for (arc, &f) in assign::arcs_at(network, &a.flows).iter().zip(&a.flows) {
                let (share, link) = (shares[arc.link.0], &mut hour[arc.link.0]);
                link.0 += f * (1.0 - share);
                link.1 += f * share;
            }
            hour
        })
        .collect()
}

/// The cars and heavy vehicles crossing each link in a weekday on `network`, as
/// [`Game::vehicles_a_day`] routes them.
fn day_on(network: &MesoSim, hours: &[(Vec<f64>, Arc<[Trips]>)], heavy: Option<&[Vec<Trips>]>, bpr: Bpr) -> Vec<(f64, f64)> {
    let mut day = vec![(0.0, 0.0); network.graph().link_count()];
    for hour in by_hour_on(network, hours, heavy, bpr) {
        for (link, (cars, heavy)) in day.iter_mut().zip(hour) {
            link.0 += 3600.0 * cars;
            link.1 += 3600.0 * heavy;
        }
    }
    day
}

/// A draw from the triangular distribution with minimum, apex and maximum `[a, c, b]` at the
/// uniform variate `u` on [0, 1), by its inverse distribution function.
fn triangle(u: f64, [a, c, b]: [f64; 3]) -> f64 {
    if u * (b - a) < c - a {
        a + (u * (b - a) * (c - a)).sqrt()
    } else {
        b - ((1.0 - u) * (b - a) * (b - c)).sqrt()
    }
}

/// `v`, by link id, carried on to a city laid again with `n` links: a link of the city before
/// keeps its own, and a new one starts from none.
fn carry<T: Copy + Default>(v: &[T], n: usize) -> Vec<T> {
    (0..n).map(|l| v.get(l).copied().unwrap_or_default()).collect()
}

/// What a map holds of a game beyond its city, under `[game]`: the links closed, by id, the
/// limit the city's streets are signed with, km/h, each limit streets are signed with in its
/// place, the cordon charged, if any, the city's ledger, if one is open, the streets being
/// built, the trials switched away from the defaults, the city's founding, if the game holds
/// one, and the levy on building homes, if one is set.
#[derive(Debug, Default, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Saved {
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    closed: Vec<usize>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    km_h: Option<f64>,
    #[serde(default, rename = "street", skip_serializing_if = "Vec::is_empty")]
    streets: Vec<Signed>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    cordon: Option<Charged>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    ledger: Option<Booked>,
    #[serde(default, rename = "work", skip_serializing_if = "Vec::is_empty")]
    works: Vec<Work>,
    #[serde(default, skip_serializing_if = "Switched::is_empty")]
    trials: Switched,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    founding: Option<Founding>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    levy: Option<f64>,
    /// The permit a player chose, when it is not the map's own; one with neither floor set
    /// stands for none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    permit: Option<Permit>,
    /// The drive between the blocks the gravity model was last settled on ([`settled`]).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    settled: Option<Settled>,
}

/// The drive the gravity model was settled on: its friction factor's `b` and `c`, per second,
/// and `times[i][j]` from the i-th of `blocks` to the j-th, s, each block by its column and row.
#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Settled {
    b: f64,
    c: f64,
    blocks: Vec<[usize; 2]>,
    times: Vec<Vec<f64>>,
    /// The vehicles a second on each movement the trips were split at, if the game split them.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    flows: Vec<SettledFlow>,
}

/// A movement's vehicles a second in [`Settled`]: from link `link`, into link `to` if it turns.
#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct SettledFlow {
    link: usize,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    to: Option<usize>,
    flow: f64,
}

impl Settled {
    /// The drive as `city`'s deterrence, unless the gravity model's friction factor `macro_`
    /// gives or the city's blocks are not those it was settled on.
    fn deterrence(&self, city: &StarterCity, macro_: &MacroDefaults) -> Option<Deterrence> {
        let falloff = Falloff::Gamma { b: self.b, c: self.c };
        let cells: Vec<(usize, usize)> = self.blocks.iter().map(|b| (b[0], b[1])).collect();
        let mut open = city.clone();
        open.closed.clear();
        let n = cells.len();
        if falloff != (Falloff::Gamma { b: macro_.distribution.b, c: macro_.distribution.c })
            || cells != settled_cells(&open)
            || self.times.len() != n
            || self.times.iter().any(|row| row.len() != n)
        {
            return None;
        }
        let flows = self.flows.iter().map(|f| (LinkId(f.link), f.to.map(LinkId), f.flow)).collect();
        Some(Deterrence { falloff, cells, times: self.times.clone(), flows })
    }
}

/// The trials switched on and off away from how the game loads them, by name.
#[derive(Debug, Default, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Switched {
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    on: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    off: Vec<String>,
}

impl Switched {
    fn is_empty(&self) -> bool {
        self.on.is_empty() && self.off.is_empty()
    }
}

/// A street being built, a segment of the lattice from `a` to `b` or one by `points` on the
/// plan, and the game seconds until it opens.
#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Work {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    a: Option<[usize; 2]>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    b: Option<[usize; 2]>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    points: Vec<[f64; 2]>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    bends: Vec<f64>,
    opens_in: f64,
}

/// What a ledger has booked: the game time, s, the interest it has paid, in the carried year's
/// dollars, each price year's balance and its one-off entries.
#[derive(Debug, Clone, Default, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Booked {
    run: f64,
    #[serde(default)]
    interest: f64,
    #[serde(default)]
    principal: f64,
    #[serde(default, rename = "account", skip_serializing_if = "Vec::is_empty")]
    accounts: Vec<Balance>,
    #[serde(default, rename = "entry", skip_serializing_if = "Vec::is_empty")]
    entries: Vec<Entered>,
    #[serde(default, rename = "close", skip_serializing_if = "Vec::is_empty")]
    closes: Vec<Closed>,
}

/// Each price year's balance as a budget year closed, with the interest paid and the principal
/// paid down by then.
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Closed {
    #[serde(default)]
    interest: f64,
    #[serde(default)]
    principal: f64,
    #[serde(default, rename = "account")]
    accounts: Vec<Balance>,
}

/// A price year's balance, dollars.
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Balance {
    year: u16,
    balance: f64,
}

/// A one-off entry as [`LedgerEntry`] holds it, its label written out.
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Entered {
    label: String,
    year: u16,
    amount: f64,
    time: f64,
}

/// The labels the game enters one-off entries under.
const ENTRY_LABELS: [&str; 2] = ["building streets", "development levy"];

/// The labels of the budget lines that are the property tax levy: on dwellings and on floor for
/// work.
pub const TAX_LABELS: [&str; 2] = ["property tax", "tax on floor for work"];
/// The budget line that spends on the streets' resurfacing and reconstruction, [`Game::budget`]'s.
pub const STREET_LINE: &str = "street improvements";

/// A cordon charge, 1990 dollars a vehicle, and the blocks inside, by column and row.
#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Charged {
    charge: f64,
    blocks: Vec<[usize; 2]>,
}

/// A limit, km/h, and the links signed with it in place of the city's.
#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Signed {
    km_h: f64,
    links: Vec<usize>,
}

pub struct Game {
    lens: Lens,
    clock: Clock,
    /// What each gate sends in, vehicles a second, and the city's trips, in each hour of the
    /// day.
    hours: Vec<(Vec<f64>, Arc<[Trips]>)>,
    /// The same as ITE's rates give them, before any split by mode.
    ite: Vec<(Vec<f64>, Arc<[Trips]>)>,
    /// What each hour's trips carry, walk, cycle and drive, as split by mode; empty if they are not.
    active: Vec<Travel>,
    /// How the trips are split by mode, if they are; see [`set_mode_split`](Self::set_mode_split).
    split: Option<Split>,
    /// Meso as an assignment reads it, its network, signals and stop decision, which nothing in
    /// the game changes once it is built: taken then and shared by every assignment's thread,
    /// so that starting one does not copy meso on the frame.
    network: Arc<MesoSim>,
    /// The hour of the day demand was last set for.
    hour: usize,
    bpr: Bpr,
    assignment: Assignment,
    /// Game time the routes in effect took effect at, s.
    assigned_at: f64,
    /// Game time the five-minute clock last started an assignment, or the hour turned, s.
    started_at: f64,
    /// Game time the hour turns next, s; within a step, since the turn is found step by step.
    next_turn: f64,
    /// Assignments started and not yet in effect.
    pending: Vec<Pending>,
    view: View,
    defaults: MicroDefaults,
    city: StarterCity,
    /// The city's walkers, on its sidewalks and crossings, with each crossing and how long it
    /// shows WALK, s, and whether a vehicle gives way to a walker heading for its half; none
    /// until [`set_walkers`](Self::set_walkers).
    walkers: Option<(Walkers, Vec<Crossing>, f64, bool)>,
    /// The city's heavy vehicles, if it has any: how they drive with no limit, and its heavy
    /// trips in each hour of the day; none until [`set_fleet`](Self::set_fleet).
    fleet: Option<(IdmParams, Vec<Vec<Trips>>)>,
    /// Which trip ends are heavy, which the heavy trips were worked out by; none until
    /// [`set_fleet`](Self::set_fleet).
    heavy_ends: HeavyEnds,
    /// The limit the city's streets are signed with, if any; the limit each link is signed with
    /// in its place, by link id; and the cars' set with no limit.
    limit: Option<SpeedLimit>,
    streets: Vec<Option<SpeedLimit>>,
    free_car: IdmParams,
    /// The share of the flow through each link that is heavy, as the routes in effect have it.
    heavy_shares: Vec<f64>,
    /// Metres meso's heavy vehicles drove on each link, at the shares then in effect, to when
    /// the shares last changed; and meso's metres on each link at that time.
    meso_heavy: (Vec<f64>, Vec<f64>),
    /// The weekday trip ends in each hour on each link as the city was founded, by link id, which
    /// each transformer is rated for ([`transformers`](Self::transformers)).
    founding_ends: Vec<[f64; 24]>,
    /// The cars and heavy vehicles crossing each link in a weekday as the city was founded, by
    /// link id, which each pavement is designed for ([`design_esals`](Self::design_esals)): kept
    /// when the demand is first set, none till then.
    founding_vehicles: Option<Vec<(f64, f64)>>,
    /// What the city is laid again with when a street is built: meso's defaults, the macro
    /// defaults, the seed the lens draws routes by, and the walkers' defaults, if it has any.
    meso_defaults: MesoDefaults,
    macro_: MacroDefaults,
    seed: u64,
    pedestrians: Option<PedestrianDefaults>,
    /// Metres driven on each link, and heavy vehicles' metres, by link id, before the city was
    /// last laid again, which the lens laid since has not counted.
    carried: (Vec<f64>, Vec<f64>),
    /// The streets being built, each segment with the game time it opens at, s.
    works: Vec<(Segment, f64)>,
    /// The streets being built by points, each with the game time it opens at, s.
    street_works: Vec<(Street, f64)>,
    /// The streets whose works are done being laid open, if any.
    opening: Option<Opening>,
    /// Whether a player's changes are laid off the frame, the change being laid if one is, and
    /// why the last was refused once laid, if it was; see
    /// [`set_laying_off_frame`](Self::set_laying_off_frame).
    off_frame: bool,
    later: Option<Later>,
    refusal: Option<String>,
    /// How many times what laying the city reads has changed, as it runs: an opening laid
    /// before the last change is laid again.
    edits: u64,
    /// The city's ledger, if one is open; see [`open_ledger`](Self::open_ledger).
    ledger: Option<Ledger>,
    /// What the ledger a map was saved with had booked, carried on from when one opens.
    booked: Option<Booked>,
    /// The city as founded, which development prices against; see
    /// [`set_founding`](Self::set_founding).
    founding: Option<Founding>,
    /// The levy on building homes a player has set; see [`set_levy`](Self::set_levy).
    levy: f64,
    /// The permit a player has chosen, the map's own until one is; see
    /// [`set_permit`](Self::set_permit).
    permit: Option<Permit>,
    /// The trials set, each with whether it is on, kept when the city is laid again.
    trials: Vec<(Trial, bool)>,
    /// The gravity model's settled times, kept while ARSW's near trips spread the city's; see
    /// [`set_near`](Self::set_near).
    gravity: Option<Deterrence>,
}

impl Game {
    /// The starter city under `root`, on the game's micro and meso defaults.
    pub fn load(root: &Path) -> Result<Self, String> {
        Game::load_under(root, None)
    }

    /// As [`load`](Self::load), its streets signed with a limit of `km_h` if one is given, so
    /// cars and heavy vehicles each drive at the speed their drivers choose under it
    /// ([`binding::game_speed_limit`]), and every meso curve and charge follows the cars'.
    pub fn load_under(root: &Path, km_h: Option<f64>) -> Result<Self, String> {
        Game::load_map(root, "starter-city.toml", km_h)
    }

    /// As [`load_under`](Self::load_under), on the map in `file` under `root` rather than the
    /// starter city.
    pub fn load_map(root: &Path, file: &str, km_h: Option<f64>) -> Result<Self, String> {
        let text = std::fs::read_to_string(root.join(file)).map_err(|e| format!("{file}: {e}"))?;
        Game::load_text(root, &text, km_h).map_err(|e| format!("{file}: {e}"))
    }

    /// As [`load_map`](Self::load_map), the map read from `text` rather than a file under `root`:
    /// one [`Game::map`] wrote, say. What its `[game]` table holds is made once the city is
    /// laid: the links closed, the city signed with its limit unless `km_h` gives one, the
    /// streets signed with theirs, each limit's share as `root`'s defaults give it, and the
    /// cordon charged, the trials switched, the founding, levy and permit held, the works started again, each to open when it would
    /// have, before the rest;
    /// the ledger it was saved with is carried on from by the first ledger
    /// [opened](Self::open_ledger).
    pub fn load_text(root: &Path, text: &str, km_h: Option<f64>) -> Result<Self, String> {
        let mut table: toml::Table = text.parse().map_err(|e: toml::de::Error| e.to_string())?;
        let (city, saved) = match table.remove("game") {
            Some(game) => {
                let saved: Saved = game.try_into().map_err(|e: toml::de::Error| format!("game: {e}"))?;
                (StarterCity::parse(&toml::to_string(&table).map_err(|e| e.to_string())?)?, saved)
            }
            None => (StarterCity::parse(text)?, Saved::default()),
        };
        let km_h = km_h.or(saved.km_h);
        let macro_ = MacroDefaults::load(root)?;
        macro_.check(&city)?;
        let signed = SpeedLimitDefaults::load(root, km_h)?;
        // The city is laid on the drive it was saved with, if it still fits, so its settles start there.
        let mut city = city;
        city.kerb_split = macro_.kerb_split;
        city.deterrence = saved.settled.as_ref().and_then(|s| s.deterrence(&city, &macro_));
        let mut game = Game::new(&city, signed.micro, &signed.meso, &macro_);
        let free = MicroDefaults::load(root)?;
        (game.limit, game.free_car) = (signed.limit, free.idm.1);
        // A heavy vehicle's speed is a share of the car's it would choose with no limit, and
        // the limit then takes its own share of the heavy speed's excess over it.
        game.set_fleet(&FleetDefaults::load(root, &free)?, &macro_);
        game.sign_streets()?;
        game.set_mode_split(ModeSplitDefaults::load(root)?, &macro_)?;
        // The city is founded on its trips as the game splits them, settled again split.
        game.founding_ends = game.trip_ends_by_hour();
        game.set_walkers(&PedestrianDefaults::load(root)?)?;
        // The works start again as they were, each group opening when it did; no ledger is open
        // yet, so nothing is charged for them twice.
        let mut works: Vec<(f64, Vec<Segment>)> = Vec::new();
        let mut street_works: Vec<(f64, Street)> = Vec::new();
        for w in &saved.works {
            if !(w.opens_in >= 0.0 && w.opens_in.is_finite()) {
                return Err(format!("game: works open in {} s, not a time from now", w.opens_in));
            }
            match (w.a, w.b, w.points.is_empty()) {
                (Some(a), Some(b), true) => {
                    let s = Segment::new(a, b).ok_or(format!("game: works from {a:?} to {b:?} are no segment of the lattice"))?;
                    match works.iter_mut().find(|g| g.0 == w.opens_in) {
                        Some(g) => g.1.push(s),
                        None => works.push((w.opens_in, vec![s])),
                    }
                }
                (None, None, false) => street_works.push((w.opens_in, Street { points: w.points.clone(), bends: w.bends.clone() })),
                _ => return Err("game: works run either from `a` to `b` on the lattice or along `points`".into()),
            }
        }
        for (opens_in, segments) in works {
            game.change(Change::Build(segments, opens_in)).map_err(|e| format!("game: works: {e}"))?;
        }
        // A map's works by points are held to no least spacing, as its streets are.
        for (opens_in, street) in street_works {
            game.change(Change::BuildStreet(street, opens_in, StreetLimits::NONE)).map_err(|e| format!("game: works: {e}"))?;
        }
        let n = game.lens.meso().graph().link_count();
        let links = |ids: &[usize]| match ids.iter().find(|&&l| l >= n) {
            Some(l) => Err(format!("game: the city has no link {l}")),
            None => Ok(ids.iter().map(|&l| LinkId(l)).collect::<Vec<_>>()),
        };
        if !saved.closed.is_empty() {
            game.set_closed(&links(&saved.closed)?, true)?;
        }
        for street in &saved.streets {
            game.set_street_limit(&links(&street.links)?, SpeedLimitDefaults::load(root, Some(street.km_h))?.limit)?;
        }
        if let Some(c) = saved.cordon {
            game.set_cordon(Cordon { blocks: c.blocks.iter().map(|b| (b[0], b[1])).collect(), charge: c.charge })
                .map_err(|e| format!("game: {e}"))?;
        }
        if let Some(b) = saved.ledger {
            b.checked().map_err(|e| format!("game: {e}"))?;
            game.booked = Some(b);
        }
        if let Some(f) = saved.founding {
            let all = [f.utility, f.dwelling_price, f.means[0], f.means[1], f.means[2]];
            if !(all.iter().all(|v| v.is_finite()) && f.dwelling_price > 0.0 && f.means.iter().all(|&m| m > 0.0)) {
                return Err(format!("game: a founding of {all:?} is not one a city has"));
            }
            game.founding = Some(f);
        }
        if let Some(levy) = saved.levy {
            game.set_levy(levy).map_err(|e| format!("game: {e}"))?;
        }
        if let Some(p) = saved.permit {
            game.set_permit((p.dwellings.is_some() || p.floor_area.is_some()).then_some(p)).map_err(|e| format!("game: {e}"))?;
        }
        for (names, on) in [(&saved.trials.on, true), (&saved.trials.off, false)] {
            for name in names {
                let t = Trial::ALL.into_iter().find(|t| t.name() == name).ok_or(format!("game: the game has no trial {name:?}"))?;
                game.set_trial(t, on);
            }
        }
        if let Some(s) = saved.settled {
            game.resettle(s, &macro_).map_err(|e| format!("game: {e}"))?;
        }
        Ok(game)
    }

    /// Spreads the city's trips on the drive `s` it was saved with, as the game saved had them,
    /// unless the gravity model's friction factor or the city's blocks are not those it was
    /// settled on, its trips then as settled afresh, or the city is already spread on it. Its
    /// trips are worked out as [`Self::set_demand`] does, or as on its streets open and spread
    /// over its closures if any are closed.
    fn resettle(&mut self, s: Settled, macro_: &MacroDefaults) -> Result<(), String> {
        if !matches!(self.city.deterrence, Some(Deterrence { falloff: Falloff::Gamma { .. }, .. })) {
            return Ok(());
        }
        let Some(d) = s.deterrence(&self.city, macro_) else { return Ok(()) };
        if self.city.deterrence.as_ref() == Some(&d) {
            return Ok(());
        }
        let unsplit = d.flows.is_empty() && self.split.is_some();
        self.city.deterrence = Some(d);
        // A map saved before the split was settled with the trips settles again from its times.
        if unsplit {
            self.resettle_split()?;
            return self.resplit(false);
        }
        if !self.city.closed.is_empty() {
            self.retrip_open(macro_);
            return self.resplit(false);
        }
        self.ite = (0..24).map(|h| (end_rates(&self.city, macro_, h), city_trips(&self.city, macro_, h).into())).collect();
        self.hours = self.ite.clone();
        if let Some(split) = &mut self.split {
            split.beyond = beyond(&self.city, macro_);
        }
        if let Some((_, trips)) = &mut self.fleet {
            *trips = (0..24).map(|h| heavy_trips(&self.city, macro_, self.heavy_ends, h, &self.ite[h].1)).collect();
        }
        self.resplit(false)
    }

    /// The map of the game as it stands, as [`load_text`](Self::load_text) reads it: its city's
    /// ([`StarterCity::map`]), starting at the time of day it has reached, and in a `[game]`
    /// table the links closed, the city's limit and the limits streets are signed with in its
    /// place, by km/h to a millionth, their shares left to the defaults the map is loaded under,
    /// the cordon charged, if any, and what the city's ledger, if one is open, has booked: its
    /// game time, its balances, its entries, the interest it has paid and the balances each
    /// budget year closed with, though not its lines
    /// or how it borrows, which the game opening a ledger on the map gives again, and the streets
    /// being built, each with the game time until it opens, and the trials switched away from
    /// the game's defaults, by name, and the city's founding, if it holds one, so that the city
    /// grown since is not taken for one founded so, the levy set, if any, and the permit chosen,
    /// if it is not the map's own, and the drive between the blocks the gravity model was last
    /// settled on, so the city loaded spreads its trips as this one does. The traffic on the
    /// streets is not saved: the city loaded
    /// sends its trips afresh from the hour it reached, its streets empty. Refused while a
    /// change is laid off
    /// the frame, the city not yet as it will stand.
    pub fn map(&self) -> Result<String, String> {
        if self.later.is_some() {
            return Err("the city is still being laid, so it is not saved until it is".into());
        }
        let mut city = self.city.clone();
        city.works.clear();
        city.street_works.clear();
        city.demand.starts_at = self.time_of_day().rem_euclid(86_400.0) / 3600.0;
        let closed = std::mem::take(&mut city.closed);
        let mut text = city.map()?;
        let km_h = |l: &SpeedLimit| (l.limit * 3.6 * 1e6).round() / 1e6;
        let mut streets: Vec<Signed> = Vec::new();
        for (l, limit) in self.streets.iter().enumerate() {
            let Some(k) = limit.as_ref().map(km_h) else { continue };
            match streets.iter_mut().find(|s| s.km_h == k) {
                Some(s) => s.links.push(l),
                None => streets.push(Signed { km_h: k, links: vec![l] }),
            }
        }
        let cordon = self
            .cordon()
            .filter(|c| c.charge > 0.0 || !c.blocks.is_empty())
            .map(|c| Charged { charge: c.charge, blocks: c.blocks.iter().map(|&(c, r)| [c, r]).collect() });
        let game = Saved {
            closed: closed.iter().map(|l| l.0).collect(),
            km_h: self.limit.as_ref().map(km_h),
            streets,
            cordon,
            ledger: self.ledger.as_ref().map(Ledger::booked),
            works: self
                .works
                .iter()
                .map(|(s, opens)| Work {
                    a: Some(s.a),
                    b: Some(s.b),
                    points: Vec::new(),
                    bends: Vec::new(),
                    opens_in: (opens - self.lens.time()).max(0.0),
                })
                .chain(self.street_works.iter().map(|(s, opens)| Work {
                    a: None,
                    b: None,
                    points: s.points.clone(),
                    bends: s.bends.clone(),
                    opens_in: (opens - self.lens.time()).max(0.0),
                }))
                .collect(),
            trials: Switched {
                on: Trial::ALL.into_iter().filter(|&t| self.trial(t) && !t.default_on(&self.defaults)).map(|t| t.name().into()).collect(),
                off: Trial::ALL.into_iter().filter(|&t| !self.trial(t) && t.default_on(&self.defaults)).map(|t| t.name().into()).collect(),
            },
            founding: self.founding,
            levy: (self.levy > 0.0).then_some(self.levy),
            permit: (self.permit != self.city.demand.permit).then(|| self.permit.unwrap_or(Permit { dwellings: None, floor_area: None })),
            settled: match (&self.city.deterrence, &self.gravity) {
                (Some(d @ Deterrence { falloff: Falloff::Gamma { b, c }, .. }), _)
                | (_, Some(d @ Deterrence { falloff: Falloff::Gamma { b, c }, .. })) => Some(Settled {
                    b: *b,
                    c: *c,
                    blocks: d.cells.iter().map(|&(c, r)| [c, r]).collect(),
                    times: d.times.clone(),
                    flows: d.flows.iter().map(|&(l, to, flow)| SettledFlow { link: l.0, to: to.map(|t| t.0), flow }).collect(),
                }),
                _ => None,
            },
        };
        if !game.closed.is_empty()
            || game.km_h.is_some()
            || !game.streets.is_empty()
            || game.cordon.is_some()
            || game.ledger.is_some()
            || !game.works.is_empty()
            || !game.trials.is_empty()
            || game.founding.is_some()
            || game.levy.is_some()
            || game.permit.is_some()
            || game.settled.is_some()
        {
            #[derive(Serialize)]
            struct Table<'a> {
                game: &'a Saved,
            }
            text.push('\n');
            text.push_str(&toml::to_string(&Table { game: &game }).map_err(|e| e.to_string())?);
        }
        Ok(text)
    }

    /// `city` on the lens, with the whole city in view, at speed 1, its trips assigned.
    pub fn new(city: &StarterCity, defaults: MicroDefaults, meso: &MesoDefaults, macro_: &MacroDefaults) -> Self {
        Game::with_seed(city, defaults, meso, macro_, LENS_SEED)
    }

    /// As [`new`](Self::new), with `seed` drawing the routes of vehicles entering the lens.
    pub fn with_seed(city: &StarterCity, defaults: MicroDefaults, meso: &MesoDefaults, macro_: &MacroDefaults, seed: u64) -> Self {
        let city = &*spread(city, meso, macro_);
        let free_car = defaults.idm.1;
        let mut micro = city.build_streets(
            |g| {
                let mut sim = MicroSim::new(g, defaults.idm.1, MICRO_STEP, defaults.stop.1);
                if let Some((a, clear)) = defaults.free_start {
                    sim.set_free_start(a, clear);
                }
                sim
            },
            defaults.left_turn.1,
        );
        micro.set_lane_changes(defaults.mobil.1);
        micro.set_route_lane_changes();
        micro.set_let_in(defaults.let_in);
        micro.set_fall_in(defaults.fall_in);
        micro.set_give_way_at_b_safe(defaults.give_way_at_b_safe);
        let view = View::all(micro.graph());
        let hour = hour_of_day(city.demand.starts_at * 3600.0);
        let lens = Lens::new(micro, meso_city(city, meso, macro_, hour), seed);
        let network = Arc::new(lens.meso().clone());
        let links = network.graph().link_count();
        let empty = Assignment { flows: Vec::new(), marked: Vec::new(), relative_gap: f64::INFINITY, iterations: 0 };
        let hours: Vec<_> = (0..24).map(|h| (end_rates(city, macro_, h), city_trips(city, macro_, h).into())).collect();
        let mut game = Game {
            lens,
            clock: Clock::new(MICRO_STEP, MAX_STEPS_PER_FRAME),
            ite: hours.clone(),
            hours,
            active: Vec::new(),
            split: None,
            network,
            hour,
            bpr: macro_.bpr.1,
            assignment: empty,
            assigned_at: 0.0,
            started_at: 0.0,
            next_turn: 0.0,
            pending: Vec::new(),
            view,
            defaults,
            city: city.clone(),
            walkers: None,
            fleet: None,
            heavy_ends: HeavyEnds { share_130: 0.0, per_dwelling: 0.0 },
            limit: None,
            streets: vec![None; links],
            free_car,
            heavy_shares: vec![0.0; links],
            meso_heavy: (vec![0.0; links], vec![0.0; links]),
            founding_ends: Vec::new(),
            founding_vehicles: None,
            meso_defaults: meso.clone(),
            macro_: macro_.clone(),
            seed,
            pedestrians: None,
            carried: (vec![0.0; links], vec![0.0; links]),
            works: Vec::new(),
            street_works: Vec::new(),
            opening: None,
            off_frame: false,
            later: None,
            refusal: None,
            edits: 0,
            ledger: None,
            booked: None,
            founding: None,
            levy: 0.0,
            permit: city.demand.permit,
            trials: Vec::new(),
            gravity: None,
        };
        game.founding_ends = game.trip_ends_by_hour();
        game.set_sources();
        let routes = route(game.lens.meso(), &game.hours[hour].1, game.bpr);
        game.apply(routes);
        game.turned();
        game.schedule();
        game.place_lens();
        game
    }

    /// Sets the city's demand to `demand`, on the same streets, as a round of development leaves
    /// it: each hour's rates and trips, and the heavy trips if `fleet` is given, are worked out
    /// again, spread by the game's gravity model settled again ([`settled`]) unless they are
    /// near, the ends send at the new rates at once, and assignments of the old trips are dropped
    /// for one of the new at once, split by mode if the city's trips are. Refused if a site or
    /// block has no rated land use.
    pub fn set_demand(&mut self, demand: Demand, macro_: &MacroDefaults, fleet: Option<&FleetDefaults>) -> Result<(), String> {
        if self.founding_vehicles.is_none() {
            self.founding_vehicles = Some(self.vehicles_a_day());
        }
        let mut city = self.city.clone();
        city.demand = demand;
        macro_.check(&city)?;
        if !matches!(city.deterrence, Some(Deterrence { falloff: Falloff::Exponential { .. }, .. })) {
            city = self.settle(&city, macro_, fleet.map(|f| f.ends))?;
        }
        self.ite = (0..24).map(|h| (end_rates(&city, macro_, h), city_trips(&city, macro_, h).into())).collect();
        self.hours = self.ite.clone();
        if let Some(split) = &mut self.split {
            split.beyond = beyond(&city, macro_);
        }
        self.city = city;
        if let Some(f) = fleet {
            self.heavy_ends = f.ends;
            self.fleet = Some((f.heavy, (0..24).map(|h| heavy_trips(&self.city, macro_, f.ends, h, &self.ite[h].1)).collect()));
        }
        self.resplit(false)
    }

    /// Works out each hour's rates and trips, and the heavy trips among them if any are kept, for
    /// the city with its streets open, and spreads them over the kerbs its closures leave open
    /// ([`Self::set_closed`]), as a game loaded with the closures has them.
    fn retrip_open(&mut self, macro_: &MacroDefaults) {
        let mut open = self.city.clone();
        open.closed.clear();
        let (was, ends) = (open.ends(), self.city.ends());
        // With nothing closed the trips stand as given, not summed and shared out again to the
        // last bit, so they are those [`Self::set_demand`] works out on the same drive.
        let spread = |r: &[f64], t: Vec<Trips>| if self.city.closed.is_empty() { t } else { respread(&was, &ends, r, &t) };
        let ite: Vec<(Vec<f64>, Vec<Trips>)> = (0..24).map(|h| (end_rates(&open, macro_, h), city_trips(&open, macro_, h))).collect();
        let heavy = self
            .fleet
            .as_ref()
            .map(|_| (0..24).map(|h| spread(&ite[h].0, heavy_trips(&open, macro_, self.heavy_ends, h, &ite[h].1))).collect::<Vec<_>>());
        self.ite = ite
            .into_iter()
            .map(|(r, t)| {
                let t = spread(&r, t);
                (r, t.into())
            })
            .collect();
        if let (Some((_, trips)), Some(heavy)) = (&mut self.fleet, heavy) {
            *trips = heavy;
        }
        self.hours = self.ite.clone();
        if let Some(split) = &mut self.split {
            split.beyond = beyond(&self.city, macro_);
        }
    }

    /// Spreads the city's trips by ARSW's commuting decay `near`, or with none by the game's
    /// gravity model again ([`settled`]): the times between its blocks are worked out once, as
    /// [`BlockTimes::times`] gives them for the city with its trips spread by the gravity model,
    /// kept with ARSW's ν on the city, and its trips worked out again as [`Self::set_demand`]
    /// does on the same demand. Near times stay as worked out here when the streets or demand
    /// change after, until this is called again. The gravity model's settled times are kept
    /// aside meanwhile, and settled again from when near trips are dropped.
    pub fn set_near(&mut self, near: Option<&NearDefaults>, macro_: &MacroDefaults, fleet: Option<&FleetDefaults>) -> Result<(), String> {
        self.city = match near {
            Some(n) => {
                let mut city = self.city.clone();
                if !matches!(city.deterrence, Some(Deterrence { falloff: Falloff::Gamma { .. }, .. })) {
                    city.deterrence = self.gravity.take();
                    city = self.settle(&city, macro_, fleet.map(|f| f.ends))?;
                }
                let times = n.times.times(&city)?;
                self.gravity = city.deterrence.take();
                city.deterrence =
                    Some(Deterrence { falloff: Falloff::Exponential { nu: n.nu }, cells: block_cells(&city), times, flows: Vec::new() });
                city
            }
            None => {
                let mut city = self.city.clone();
                if let Some(g) = self.gravity.take() {
                    city.deterrence = Some(g);
                }
                self.settle(&city, macro_, fleet.map(|f| f.ends))?
            }
        };
        self.set_demand(self.city.demand.clone(), macro_, fleet)
    }

    /// Runs a round of development on the city under `permit` as `d` gives it
    /// ([`DevelopmentDefaults::develop`]) and sets its grown demand ([`Self::set_demand`]),
    /// keeping the map's own permit as the city's, so a map saved holds it and not `permit`,
    /// entering what `d`'s levy takes on the dwellings it adds in the open ledger, if any, at
    /// `l`'s value's price year. Returns the blocks that grew.
    pub fn develop(
        &mut self,
        d: &DevelopmentDefaults,
        l: &LevyDefaults,
        permit: Option<Permit>,
        macro_: &MacroDefaults,
        fleet: Option<&FleetDefaults>,
    ) -> Result<Vec<Growth>, String> {
        let mut city = self.city.clone();
        city.demand.permit = permit;
        let (mut demand, grown) = d.develop(&city)?;
        demand.permit = self.city.demand.permit;
        let dwellings = |d: &Demand| d.blocks.iter().filter_map(|b| b.dwellings).sum::<f64>();
        let added = dwellings(&demand) - dwellings(&city.demand);
        self.set_demand(demand, macro_, fleet)?;
        let (amount, time) = (added * d.levy_a_dwelling(l), self.lens.time());
        if let Some(ledger) = self.ledger.as_mut().filter(|_| amount > 0.0) {
            ledger.enter(LedgerEntry { label: ENTRY_LABELS[1], year: l.year, amount, time });
        }
        Ok(grown)
    }

    /// Splits the city's trips by mode, every hour's, by `defaults`, as `split_trips` does,
    /// with no cordon charged: the ends send at the split's rates at once, and assignments of the
    /// unsplit trips are dropped for one of the split at once, made before this returns if the
    /// clock has not yet run.
    pub fn set_mode_split(&mut self, defaults: ModeSplitDefaults, macro_: &MacroDefaults) -> Result<(), String> {
        self.split = Some(Split { defaults, cordon: Cordon::default(), beyond: beyond(&self.city, macro_) });
        self.resettle_split()?;
        self.resplit(self.lens.time() == 0.0)
    }

    /// Charges the vehicles driving into `cordon`'s blocks from outside them, splitting the
    /// city's trips again at once. Refused unless the trips are split by mode, as no charge acts
    /// on them otherwise, or if a block is not the city's or the charge is negative.
    pub fn set_cordon(&mut self, cordon: Cordon) -> Result<(), String> {
        let ends = self.city.ends();
        let split = self.split.as_mut().ok_or("the city's trips are not split by mode, so no charge acts on them")?;
        if let Some((c, r)) =
            cordon.blocks.iter().find(|&&(c, r)| !ends.iter().any(|e| matches!(e.place, Place::Block(a, b, _) if (a, b) == (c, r))))
        {
            return Err(format!("the city has no block at column {c}, row {r}"));
        }
        if cordon.charge.is_nan() || cordon.charge < 0.0 {
            return Err(format!("a charge of {} is not a charge", cordon.charge));
        }
        split.cordon = cordon;
        self.resettle_split()?;
        self.resplit(false)
    }

    /// The vehicles a second that drive into the cordon's blocks from outside them in `hour`, as
    /// the trips run; none if the trips are not split by mode, as no cordon is set then.
    pub fn crossing_in(&self, hour: usize) -> f64 {
        let Some(split) = &self.split else { return 0.0 };
        let ends = self.city.ends();
        let inside = |link: LinkId, on: bool| {
            ends.iter().any(|e| if on { e.on.contains(&link) } else { e.off.contains(&link) } && split.cordon.holds(e))
        };
        self.hours[hour].1.iter().filter(|t| !inside(t.origin, true) && inside(t.destination, false)).map(|t| t.rate).sum()
    }

    /// What the cordon charge takes in a year as `c` sets it, in dollars of `c`'s year: the
    /// charge on every vehicle crossing in over a day's hours, each the hour's rate for its
    /// 3,600 s, on each of `c`'s days.
    pub fn cordon_takings(&self, c: &CordonDefaults) -> f64 {
        let charge = self.cordon().map_or(0.0, |k| k.charge);
        charge * (0..24).map(|h| self.crossing_in(h) * 3600.0).sum::<f64>() * c.days
    }

    /// What `hour`'s trips carry, walk, cycle and drive, as split by mode; none if the trips are
    /// not split, as nothing is counted then.
    pub fn travel(&self, hour: usize) -> Travel {
        self.active.get(hour).copied().unwrap_or_default()
    }

    /// What the walking and cycling the day's trips make is worth to health by `h`'s WHO HEAT:
    /// the day's person-seconds walked and cycled over its person trips, by
    /// [`travel`](Self::travel), made by a worker on each of `h`'s commutes a week, as a share
    /// of the week, and the risk reduction HEAT gives each. Walking and cycling are given apart,
    /// as the pack gives no rule for combining them. None if the trips are not split by mode.
    pub fn active_health(&self, h: &HeatDefaults) -> Option<ActiveHealth> {
        const WEEK: f64 = 7.0 * 86_400.0;
        let day = (0..24).map(|hour| self.travel(hour)).fold(Travel::default(), |a, t| Travel {
            persons: a.persons + t.persons * 3600.0,
            walked: a.walked + t.walked * 3600.0,
            walking: a.walking + t.walking * 3600.0,
            cycling: a.cycling + t.cycling * 3600.0,
            driving: a.driving + t.driving * 3600.0,
            block_driving: a.block_driving + t.block_driving * 3600.0,
        });
        if self.split.is_none() || day.persons <= 0.0 {
            return None;
        }
        let (walking, cycling) = (day.walking / day.persons * h.commutes / WEEK, day.cycling / day.persons * h.commutes / WEEK);
        Some(ActiveHealth {
            persons: day.persons,
            walked: day.walked,
            walking,
            cycling,
            walking_off: h.walking.risk_reduction(walking),
            cycling_off: h.cycling.risk_reduction(cycling),
        })
    }

    /// The cordon charged, if the city's trips are split by mode.
    pub fn cordon(&self) -> Option<&Cordon> {
        self.split.as_ref().map(|s| &s.cordon)
    }

    /// `city` with its trips spread by the game's gravity model ([`settled`]), split by mode
    /// inside the feedback if the game splits them, its heavy trips by `heavy`, or by the ends
    /// it keeps them by if it keeps any, left unsplit.
    fn settle(&self, city: &StarterCity, macro_: &MacroDefaults, heavy: Option<HeavyEnds>) -> Result<StarterCity, String> {
        let heavy = heavy.or(self.fleet.as_ref().map(|_| self.heavy_ends));
        Ok(settled_with(city, &self.meso_defaults, macro_, self.split.as_ref().map(|s| (s, heavy)))?.0)
    }

    /// The flows the gravity model was last settled on, on the game's movements in the order
    /// [`assign::arcs`] gives them, at whose car times every hour's trips are split; none, so
    /// empty streets, if the trips were settled unsplit.
    fn settled_flows(&self) -> Vec<f64> {
        let d = match (&self.city.deterrence, &self.gravity) {
            (Some(d @ Deterrence { falloff: Falloff::Gamma { .. }, .. }), _)
            | (_, Some(d @ Deterrence { falloff: Falloff::Gamma { .. }, .. })) => d,
            _ => return Vec::new(),
        };
        let keys: Vec<(LinkId, Option<LinkId>)> = assign::arcs(&self.network).iter().map(|a| (a.link, a.to)).collect();
        flows_on(&keys, &d.flows)
    }

    /// Settles the gravity model again with the trips split as the game now splits them, unless
    /// near trips are set, and works each hour's trips out again, as [`Self::set_demand`] does.
    fn resettle_split(&mut self) -> Result<(), String> {
        if matches!(self.city.deterrence, Some(Deterrence { falloff: Falloff::Exponential { .. }, .. })) {
            return Ok(());
        }
        let macro_ = self.macro_.clone();
        self.city = self.settle(&self.city, &macro_, None)?;
        self.retrip_open(&macro_);
        Ok(())
    }

    /// Sets each hour's rates and trips from ITE's, split by mode if they are, and starts the
    /// ends and the assignments over on them; with `at_once`, this hour's new trips are
    /// assigned at once, as a new game's are, and not on another thread.
    fn resplit(&mut self, at_once: bool) -> Result<(), String> {
        self.edits += 1;
        if let Some(split) = &self.split {
            let flows = self.settled_flows();
            let mut active = Vec::with_capacity(24);
            self.hours = (0..24)
                .map(|h| {
                    let heavy = self.fleet.as_ref().map(|(_, hours)| &hours[h][..]);
                    let (rates, trips, a) = split_trips(&self.city, &self.network, self.bpr, split, (&self.ite[h].1, heavy), &flows)?;
                    active.push(a);
                    Ok((rates, trips.into()))
                })
                .collect::<Result<_, String>>()?;
            self.active = active;
        } else {
            self.hours = self.ite.clone();
            self.active.clear();
        }
        self.set_sources();
        self.pending.clear();
        if at_once {
            let routes = route_with(self.lens.meso(), &self.hours[self.hour].1, self.heavy_in(self.hour), self.bpr, None);
            self.apply(routes);
            self.turned();
        } else {
            self.set_heavy_shares();
            self.started_at = f64::NEG_INFINITY;
        }
        self.schedule();
        Ok(())
    }

    /// Advances the city by the game time a frame of `real_dt` seconds owes.
    pub fn frame(&mut self, real_dt: f64) -> Frame {
        let tick = self.clock.tick(real_dt);
        self.take_later();
        let began = self.lens.time();
        for _ in 0..tick.steps {
            if !self.works.is_empty() || !self.street_works.is_empty() {
                self.open_works();
            }
            let t = self.lens.time();
            self.lens.step();
            if let Some((walkers, crossings, walk, heading)) = &mut self.walkers {
                if self.clock.speed() <= LENS_MAX_SPEED {
                    // Back from above the lens's speed, with none on the walkway, they start
                    // again at the lens's time.
                    if (walkers.time() - t).abs() > MICRO_STEP / 2.0 {
                        walkers.restart_at(t);
                    }
                    let s = &self.city.signals;
                    walkers.step(|c| shows_walk(s, crossings[c].phase, *walk, t));
                }
                // The lens's vehicles give way, on its next step, to anyone on a crossing beside
                // the lanes they drive on, or heading for them if `heading`; with no one on the
                // walkway, none.
                let mut in_use = vec![[false; 2]; crossings.len()];
                for i in 0..walkers.crowd().len() {
                    if let Some(c) = walkers.crossing(i) {
                        let crowd = walkers.crowd();
                        let goal = heading.then(|| crowd.goal(i));
                        for x in std::iter::once(crowd.position(i)).chain(goal) {
                            in_use[c][usize::from(crossings[c].half(x) == crossings[c].out)] = true;
                        }
                    }
                }
                for (c, &[into, out]) in crossings.iter().zip(&in_use) {
                    self.lens.set_crossing_in_use(c.into, true, into);
                    self.lens.set_crossing_in_use(c.out, false, out);
                }
            }
            if hour_of_day(self.time_of_day()) != self.hour {
                self.hour = hour_of_day(self.time_of_day());
                self.set_sources();
                // The next hour's assignment was started before the hour turned; any started
                // for the hour gone by is dropped.
                let hour = self.hour;
                let (next, gone): (Vec<_>, Vec<_>) = self.pending.drain(..).partition(|p| p.hour == hour);
                drop(gone);
                let job = next.into_iter().next().map_or_else(|| self.start(hour), |p| p.job);
                self.apply(job.join().expect("an assignment's thread panicked"));
                self.turned();
            } else {
                let due = self.pending.iter().position(|p| p.hour == self.hour && self.lens.time() + 1e-9 >= p.due);
                if let Some(i) = due {
                    let p = self.pending.remove(i);
                    self.apply(p.job.join().expect("an assignment's thread panicked"));
                }
            }
            self.schedule();
        }
        if let Some(l) = &mut self.ledger {
            l.accrue(self.lens.time() - began);
        }
        Frame { tick, time: self.lens.time() }
    }

    /// Runs each end at what it sends in this hour, each link it starts trips on at its share.
    fn set_sources(&mut self) {
        for (end, &rate) in self.city.ends().iter().zip(&self.hours[self.hour].0) {
            for (&link, &share) in end.on.iter().zip(&end.share) {
                self.lens.set_source_rate(link, rate * share);
            }
        }
        for &link in &self.city.closed {
            if self.lens.meso().has_source(link) {
                self.lens.set_source_rate(link, 0.0);
            }
        }
    }

    /// Restarts the five-minute clock as the hour turns, and finds when it turns next.
    fn turned(&mut self) {
        self.started_at = self.lens.time();
        self.next_turn = self.lens.time() + 3600.0 - self.time_of_day().rem_euclid(3600.0);
    }

    /// Starts what is owed: every [`ASSIGNMENT_INTERVAL`], this hour's trips, unless their routes
    /// would take effect after the hour turns; and [`ASSIGNMENT_LEAD`] before the hour turns, or
    /// at once if less is left, the next hour's, to take effect as it turns.
    fn schedule(&mut self) {
        let now = self.lens.time() + 1e-9;
        if now >= self.started_at + ASSIGNMENT_INTERVAL {
            self.started_at = self.lens.time();
            let due = self.lens.time() + ASSIGNMENT_LAG;
            if due < self.next_turn - 1e-9 {
                let job = self.start(self.hour);
                self.pending.push(Pending { hour: self.hour, due, job });
            }
        }
        let next = (self.hour + 1) % 24;
        if now >= self.next_turn - ASSIGNMENT_LEAD && !self.pending.iter().any(|p| p.hour == next) {
            let job = self.start(next);
            self.pending.push(Pending { hour: next, due: self.next_turn, job });
        }
    }

    /// Routes `hour`'s trips to user equilibrium on meso's network, on a thread of its own. This hour's start from the routes in effect, which are of the same trips;
    /// another hour's from nothing.
    fn start(&self, hour: usize) -> JoinHandle<(Assignment, Turns)> {
        let (meso, trips, bpr) = (Arc::clone(&self.network), Arc::clone(&self.hours[hour].1), self.bpr);
        let heavy = self.heavy_in(hour).to_vec();
        let from = (hour == self.hour).then(|| (self.assignment.flows.clone(), self.assignment.marked.clone()));
        thread::spawn(move || route_with(&meso, &trips, &heavy, bpr, from.as_ref().map(|(f, m)| (&f[..], &m[..]))))
    }

    /// The heavy trips in `hour`, none without [`set_fleet`](Self::set_fleet).
    fn heavy_in(&self, hour: usize) -> &[Trips] {
        self.fleet.as_ref().map_or(&[], |(_, hours)| &hours[hour][..])
    }

    /// Sets each link's turning shares to the flows out of it in `routes`, and each sink's share
    /// to the flow leaving there. A link no trip passes through keeps its turning shares.
    fn apply(&mut self, (a, turns): (Assignment, Turns)) {
        turns.set_on_lens(&mut self.lens);
        self.assignment = a;
        self.assigned_at = self.lens.time();
        self.set_heavy_shares();
    }

    /// Sets each link's heavy share from the heavy trips the routes in effect follow, counting
    /// meso's heavy metres at the shares that were in effect up to now.
    fn set_heavy_shares(&mut self) {
        let Some((driver, _)) = &self.fleet else { return };
        let shares = heavy_shares(&self.network, &self.assignment);
        self.meso_heavy = (self.meso_heavy_metres(), self.lens.meso().log().link_metres.clone());
        self.lens.set_heavy(*driver, &shares);
        self.heavy_shares = shares;
    }

    /// Metres meso's heavy vehicles have driven on each link so far, by link id: meso keeps no
    /// vehicle apart from another, so its metres on a link are heavy in the share the routes then
    /// in effect gave the link.
    fn meso_heavy_metres(&self) -> Vec<f64> {
        let (heavy, then) = &self.meso_heavy;
        let now = &self.lens.meso().log().link_metres;
        (0..heavy.len()).map(|l| heavy[l] + (now[l] - then[l]) * self.heavy_shares[l]).collect()
    }

    /// Gives the city heavy vehicles: `fleet`'s share of the trip ends at its industrial parks,
    /// routed with each assignment, entering micro in each link's heavy share and driving by
    /// `fleet`'s heavy set, less the share of its excess the streets' limit takes if they are
    /// signed with one. Their metres are kept apart on micro, and on meso, which keeps no
    /// vehicle apart, are its metres in each link's share.
    /// Heavy vehicles are not split by mode.
    pub fn set_fleet(&mut self, fleet: &FleetDefaults, macro_: &MacroDefaults) {
        self.edits += 1;
        let hours = (0..24).map(|h| heavy_trips(&self.city, macro_, fleet.ends, h, &self.ite[h].1)).collect();
        (self.fleet, self.heavy_ends) = (Some((fleet.heavy, hours)), fleet.ends);
        if self.split.is_some() {
            self.resplit(false).expect("the trips were split before");
        } else {
            // The routes in effect followed no heavy trips, nor do those being found.
            self.pending.clear();
            let routes = route_with(self.lens.meso(), &self.hours[self.hour].1, self.heavy_in(self.hour), self.bpr, None);
            self.apply(routes);
        }
    }

    /// The share of the flow through each link that is heavy, by link id, as the routes in effect
    /// have it; all 0 without [`set_fleet`](Self::set_fleet).
    pub fn heavy_shares(&self) -> &[f64] {
        &self.heavy_shares
    }

    /// Metres heavy vehicles have driven on each link so far, by link id, over both of the lens's
    /// tiers; see [`set_fleet`](Self::set_fleet).
    pub fn heavy_link_metres(&self) -> Vec<f64> {
        let micro = self.lens.micro().log().heavy_link_metres.iter();
        micro.zip(self.meso_heavy_metres()).zip(&self.carried.1).map(|((a, b), c)| a + b + c).collect()
    }

    /// Seconds past midnight on the game's clock.
    pub fn time_of_day(&self) -> f64 {
        self.city.demand.starts_at * 3600.0 + self.lens.time()
    }

    /// The city's demand this hour, as a share of its busiest hour's: what its ends send in
    /// together.
    pub fn demand(&self) -> f64 {
        let sent = |(rates, _): &(Vec<f64>, Arc<[Trips]>)| rates.iter().sum::<f64>();
        sent(&self.hours[self.hour]) / self.hours.iter().map(sent).fold(0.0, f64::max)
    }

    /// What each gate sends in this hour, vehicles a second, in the order of
    /// [`StarterCity::gates`].
    pub fn gate_rates(&self) -> &[f64] {
        &self.hours[self.hour].0[..self.city.gates().len()]
    }

    /// What each of the city's ends sends in this hour, vehicles a second, in the order of
    /// [`StarterCity::ends`].
    pub fn end_rates(&self) -> &[f64] {
        &self.hours[self.hour].0
    }

    /// The city's trips in `hour` of the day, vehicles a second: as they run, split by mode if
    /// they are, and as ITE's rates give them.
    pub fn trips_in(&self, hour: usize) -> (&[Trips], &[Trips]) {
        (&self.hours[hour].1, &self.ite[hour].1)
    }

    /// `hour`'s trips split by mode as the game splits them, cordon and all, but each trip's car
    /// time on its cheapest route at `flows` on meso's arcs, as an assignment of the hour gives
    /// them, and not on empty streets: what the split would be if the traffic it makes fed back.
    /// The game runs no such split; refused unless its trips are split by mode.
    pub fn split_at(&self, hour: usize, flows: &[f64]) -> Result<Vec<Trips>, String> {
        let split = self.split.as_ref().ok_or("the city's trips are not split by mode")?;
        let heavy = self.fleet.as_ref().map(|(_, hours)| &hours[hour][..]);
        Ok(split_trips(&self.city, &self.network, self.bpr, split, (&self.ite[hour].1, heavy), flows)?.1)
    }

    /// The assignment whose routes are in effect, and the game time they took effect at.
    pub fn assignment(&self) -> (&Assignment, f64) {
        (&self.assignment, self.assigned_at)
    }

    /// Game seconds per real second; 0 pauses. Above [`LENS_MAX_SPEED`] the lens empties.
    pub fn set_speed(&mut self, speed: f64) {
        self.clock.set_speed(speed);
        self.place_lens();
    }

    pub fn speed(&self) -> f64 {
        self.clock.speed()
    }

    /// Points the camera at `view`; the lens follows it.
    pub fn set_view(&mut self, view: View) {
        self.view = view;
        self.place_lens();
    }

    pub fn view(&self) -> View {
        self.view
    }

    /// The links in view, or none above the lens's speed, when the walkers leave too.
    fn place_lens(&mut self) {
        let mut inside = self.view.links(self.lens.micro().graph());
        if self.speed() > LENS_MAX_SPEED {
            inside.fill(false);
            if let Some((walkers, _, _, _)) = &mut self.walkers {
                walkers.clear();
            }
        }
        if inside.iter().enumerate().any(|(l, &now)| now != self.lens.is_inside(LinkId(l))) {
            self.lens.set_inside(&inside);
        }
    }

    pub fn lens(&self) -> &Lens {
        &self.lens
    }

    /// Sets `trial` on or off for the lens's vehicles. It holds when the city is laid again, as
    /// after a street is built or closed.
    pub fn set_trial(&mut self, trial: Trial, on: bool) {
        trial.apply(&mut self.lens, on);
        self.trials.retain(|&(t, _)| t != trial);
        self.trials.push((trial, on));
    }

    /// Whether `trial` is on: as last set, or as the game has it by its defaults.
    pub fn trial(&self, trial: Trial) -> bool {
        self.trials.iter().find(|&&(t, _)| t == trial).map_or(trial.default_on(&self.defaults), |&(_, on)| on)
    }

    /// Lets the lens's vehicles giving way count one held for walkers, and those behind it, as
    /// not arriving, as a trial; see [`Lens::set_walker_holds_reckoned`]. Off by default, and
    /// nothing in the game turns it on.
    pub fn set_walker_holds_reckoned(&mut self, on: bool) {
        self.set_trial(Trial::WalkerHoldsReckoned, on);
    }

    /// Lets the lens's vehicles giving way judge a line early in its amber by their gap, as a
    /// trial; see [`Lens::set_yield_on_amber`]. Off by default, and nothing in the game turns
    /// it on.
    pub fn set_yield_on_amber(&mut self, on: bool) {
        self.set_trial(Trial::YieldOnAmber, on);
    }

    /// Lets the lens's vehicles judge a line in its amber, with yield on amber, only while they
    /// could still stop, as a trial; see [`Lens::set_yield_on_amber_stoppable`]. Off by
    /// default, and nothing in the game turns it on.
    pub fn set_yield_on_amber_stoppable(&mut self, on: bool) {
        self.set_trial(Trial::YieldOnAmberStoppable, on);
    }

    /// Lets the lens's vehicles judge a line in its amber, with yield on amber, while they could
    /// still reach it within the amber, as a trial; see [`Lens::set_yield_on_amber_reach`]. Off
    /// by default, and nothing in the game turns it on.
    pub fn set_yield_on_amber_reach(&mut self, on: bool) {
        self.set_trial(Trial::YieldOnAmberReach, on);
    }

    /// Lets the lens's vehicles off course stop at their lane's end and wait to change toward
    /// their route rather than miss their turn, as a trial; see [`Lens::set_wait_for_course`].
    /// Off by default, and nothing in the game turns it on.
    pub fn set_wait_for_course(&mut self, on: bool) {
        self.set_trial(Trial::WaitForCourse, on);
    }

    /// Lets the lens's vehicles hold back to let in a vehicle off course beside them ahead; see
    /// [`Lens::set_let_in`]. On in the game by the gameplay default `micro-let-in`, read into
    /// [`MicroDefaults`]; off turns it off for a trial.
    pub fn set_let_in(&mut self, on: bool) {
        self.set_trial(Trial::LetIn, on);
    }

    /// Lets the lens's vehicles off course slow to fall in behind the lane nearer their course;
    /// see [`Lens::set_fall_in`]. On in the game by the gameplay default `micro-fall-in`, read into
    /// [`MicroDefaults`]; off turns it off for a trial.
    pub fn set_fall_in(&mut self, on: bool) {
        self.set_trial(Trial::FallIn, on);
    }

    /// Lets the lens's vehicles too near a giving-way line to stop comfortably still give way
    /// while b_safe would stop them; see [`Lens::set_give_way_at_b_safe`]. On in the game by the
    /// gameplay default `micro-give-way-at-b-safe`, read into [`MicroDefaults`]; off turns it off
    /// for a trial.
    pub fn set_give_way_at_b_safe(&mut self, on: bool) {
        self.set_trial(Trial::GiveWayAtBSafe, on);
    }

    /// Lets the lens's vehicles keep a junction clear, holding at their line while the lane past
    /// it has no room, as a trial; see [`Lens::set_keep_clear`]. Off by default, and nothing in
    /// the game turns it on.
    pub fn set_keep_clear(&mut self, on: bool) {
        self.set_trial(Trial::KeepClear, on);
    }

    /// Lets keeping clear judge the room by where the rearmost vehicle past the line would come
    /// to rest, as a trial; see [`Lens::set_keep_clear_rest`]. Off by default, and nothing in the
    /// game turns it on.
    pub fn set_keep_clear_rest(&mut self, on: bool) {
        self.set_trial(Trial::KeepClearRest, on);
    }

    /// Puts walkers on the city's sidewalks and crossings, on `p`, from the next step on. They
    /// walk on micro's step while the lens is on, beside the vehicles but apart from them: a
    /// vehicle on micro that can still stop holds at its lane's end while anyone on a crossing it
    /// would drive over is on the half beside its lanes or heading for it, by the gameplay
    /// default `vehicle-yielding-to-walkers`, and nothing else a vehicle does sees a walker, nor
    /// anything a walker does a vehicle. Refused if the city's signals leave a crossing too
    /// little time to clear, by [`PedestrianDefaults::check`].
    pub fn set_walkers(&mut self, p: &PedestrianDefaults) -> Result<(), String> {
        p.check(&self.city)?;
        self.edits += 1;
        let (way, crossings) = self.city.walkway();
        let crowd = Crowd::new(p.social_force.1, MICRO_STEP);
        // Walkers come in over the middle half of a sidewalk.
        let spread = self.city.grid.sidewalk / 4.0;
        let mut walkers = Walkers::new(crowd, way, p.desired_speed, WALKER_REACH, spread, p.arrivals, WALKER_SEED)?;
        // Their clock runs from the lens's time, so a crossing's WALK follows the signals.
        walkers.restart_at(self.lens.time());
        self.lens.set_meso_walker_holds(p.meso_holds);
        self.walkers = Some((walkers, crossings, p.walk, p.yield_heading));
        self.pedestrians = Some(p.clone());
        Ok(())
    }

    /// The city's walkers and its crossings, in the walkway's order, if it has any.
    pub fn walkers(&self) -> Option<(&Walkers, &[Crossing])> {
        self.walkers.as_ref().map(|(w, c, _, _)| (w, c.as_slice()))
    }

    /// Whether each of the walkers' crossings shows WALK now, as the walkers read it on the
    /// lens's next step; none without walkers.
    pub fn walk_shown(&self) -> Vec<bool> {
        let Some((_, crossings, walk, _)) = &self.walkers else { return Vec::new() };
        crossings.iter().map(|c| shows_walk(&self.city.signals, c.phase, *walk, self.lens.time())).collect()
    }

    /// Metres driven on each link so far, summed over vehicles and over both of the lens's
    /// tiers, by link id.
    pub fn link_metres(&self) -> Vec<f64> {
        let (micro, meso) = (&self.lens.micro().log().link_metres, &self.lens.meso().log().link_metres);
        micro.iter().zip(meso).zip(&self.carried.0).map(|((a, b), c)| a + b + c).collect()
    }

    /// The ESALs each link has carried so far, by link id: the times heavy vehicles and cars
    /// have driven its length, on both of the lens's tiers, at their ESALs a time. A link's
    /// ESALs all count against its one pavement, however many lanes share them.
    pub fn link_esals(&self, p: &PavementDefaults) -> Vec<f64> {
        let g = self.network.graph();
        self.link_metres()
            .iter()
            .zip(self.heavy_link_metres())
            .enumerate()
            .map(|(l, (all, heavy))| (heavy * p.esal_heavy + (all - heavy).max(0.0) * p.esal_car) / g.link(LinkId(l)).length)
            .collect()
    }

    /// The cars and heavy vehicles crossing each link in a weekday, by link id: each hour's trips
    /// assigned to equilibrium on meso's network as the game routes them, and its heavy trips, if
    /// the city has any, put on their cheapest routes for each link's heavy share. Every trip
    /// through a link drives its length.
    pub fn vehicles_a_day(&self) -> Vec<(f64, f64)> {
        day_on(&self.network, &self.hours, self.fleet.as_ref().map(|f| &f.1[..]), self.bpr)
    }

    /// The cars and heavy vehicles crossing each link a second in each hour of a weekday, from
    /// midnight, by link id, as [`vehicles_a_day`](Self::vehicles_a_day) routes them.
    pub fn vehicles_by_hour(&self) -> Vec<Vec<(f64, f64)>> {
        by_hour_on(&self.network, &self.hours, self.fleet.as_ref().map(|f| &f.1[..]), self.bpr)
    }

    /// The vehicles a weekday of the trips `class` picks crossing each link, by link id: each
    /// hour's trips routed as [`vehicles_by_hour`](Self::vehicles_by_hour) routes them, with the
    /// picked ones followed along their routes as the assignment marks trips (see
    /// [`assign_meso_marked`](assign::assign_meso_marked)), cars and heavy vehicles alike. The
    /// links' flows are the equilibrium's, but how they divide among trips is one of many the
    /// equilibrium allows.
    pub fn vehicles_a_day_marked(&self, class: impl Fn(&Trips) -> bool) -> Vec<f64> {
        let mut day = vec![0.0; self.network.graph().link_count()];
        for (_, trips) in &self.hours {
            let marked: Vec<Trips> = trips.iter().filter(|t| class(t)).copied().collect();
            let (a, _) = route_with(&self.network, trips, &marked, self.bpr, None);
            for (arc, &f) in assign::arcs_at(&self.network, &a.flows).iter().zip(&a.marked) {
                day[arc.link.0] += f * 3600.0;
            }
        }
        day
    }

    /// The road noise at each of the city's blocks' façades in a weekday, in the order of
    /// [`block_values`]. Each hour every link's vehicles, as
    /// [`vehicles_by_hour`](Self::vehicles_by_hour) routes them, are a line of light vehicles at
    /// the cars' v0 on it, as [`link_noise`](Self::link_noise) takes them, emitting rolling noise;
    /// a façade hears its kerb's traffic and the other way's on the same street, each from the
    /// middle of its through lanes ([`Grid::facade_distances`](city::Grid::facade_distances)), by
    /// [`line_level`]; and its hours make a day–evening–night level by `n`'s periods. A weekday
    /// is taken for every day of the year.
    pub fn block_lden(&self, n: &NoiseExposureDefaults) -> Vec<BlockLden> {
        let (g, (_, rolling)) = (self.network.graph(), &n.rolling);
        let (near, far) = self.city.grid.facade_distances();
        let hours = self.vehicles_by_hour();
        let power = |h: usize, l: LinkId| {
            let (cars, heavy) = hours[h][l.0];
            let v = self.lens.micro().link_idm(l).v0;
            (cars + heavy > 0.0).then(|| rolling.per_metre(v, (cars + heavy) / v))
        };
        block_cells(&self.city)
            .into_iter()
            .map(|(column, row)| {
                let sides: Vec<Option<f64>> = self
                    .city
                    .kerbs(column, row)
                    .into_iter()
                    .map(|kerb| {
                        let (a, b) = (g.link(kerb).from, g.link(kerb).to);
                        let back = (0..g.link_count()).map(LinkId).find(|&l| g.link(l).from == b && g.link(l).to == a);
                        let hourly: [Option<f64>; 24] = std::array::from_fn(|h| {
                            let heard =
                                [power(h, kerb).map(|p| line_level(p, near)), back.and_then(|l| power(h, l)).map(|p| line_level(p, far))];
                            energy_sum(heard.into_iter().flatten().map(|db| (db, 1.0)))
                        });
                        n.lden.level(&hourly)
                    })
                    .collect();
                let db = sides.iter().flatten().copied().reduce(f64::max);
                BlockLden { column, row, sides, db }
            })
            .collect()
    }

    /// What road noise does to the city's dwellings: each block's level at its most exposed
    /// façade, by [`block_lden`](Self::block_lden), taken for all its dwellings, and the risk of
    /// ischaemic heart disease it gives them by `n`'s effect, weighted over the dwellings by
    /// [`NoiseRisk::over`]. None if the city has no dwellings.
    pub fn noise_health(&self, n: &NoiseExposureDefaults) -> Option<NoiseHealth> {
        let levels = self.block_lden(n);
        let exposed = self.dwellings_exposed(&levels);
        let (_, ihd) = &n.ihd;
        let (relative_risk, above) = ihd.over(&exposed)?;
        let heard: Vec<(f64, f64)> = exposed.iter().filter_map(|&(on, db)| db.map(|db| (on, db))).collect();
        let homes: f64 = heard.iter().map(|&(on, _)| on).sum();
        Some(NoiseHealth {
            dwellings: exposed.iter().map(|&(on, _)| on).sum(),
            average: heard.iter().map(|&(on, db)| on * db).sum::<f64>() / homes,
            loudest_home: heard.iter().filter(|&&(on, _)| on > 0.0).map(|&(_, db)| db).fold(f64::NEG_INFINITY, f64::max),
            loudest_block: levels.iter().filter_map(|l| l.db).fold(f64::NEG_INFINITY, f64::max),
            above,
            relative_risk,
        })
    }

    /// Each block's dwellings with the level at its most exposed façade, from `levels`.
    fn dwellings_exposed(&self, levels: &[BlockLden]) -> Vec<(f64, Option<f64>)> {
        let blocks = &self.city.demand.blocks;
        levels
            .iter()
            .map(|l| (blocks.iter().filter(|b| (b.column, b.row) == (l.column, l.row)).filter_map(|b| b.dwellings).sum(), l.db))
            .collect()
    }

    /// How the road noise annoys the dwellings' residents: each block's level at its most exposed
    /// façade, by [`block_lden`](Self::block_lden), taken for all its dwellings, and the share of
    /// residents highly annoyed at it by `n`'s curve, weighted over the dwellings by
    /// [`Annoyance::over`](sim_core::health::Annoyance::over); a dwelling nothing passes has
    /// none. None if the city has no dwellings.
    pub fn noise_annoyance(&self, n: &NoiseExposureDefaults) -> Option<NoiseAnnoyance> {
        let exposed = self.dwellings_exposed(&self.block_lden(n));
        let curve = &n.annoyance.annoyance;
        let (share, highly_annoyed) = curve.over(&exposed)?;
        let heard = exposed.iter().filter(|&&(on, db)| on > 0.0 && db.is_some()).map(|&(_, db)| curve.highly_annoyed(db.unwrap()));
        Some(NoiseAnnoyance {
            dwellings: exposed.iter().map(|&(on, _)| on).sum(),
            highly_annoyed,
            share,
            quietest_home: heard.clone().fold(f64::INFINITY, f64::min),
            loudest_home: heard.fold(f64::NEG_INFINITY, f64::max),
        })
    }

    /// The ESALs each link carries in a weekday, by link id: its cars and heavy vehicles
    /// ([`vehicles_a_day`](Self::vehicles_a_day)) at `p`'s ESALs a pass.
    pub fn esals_a_day(&self, p: &PavementDefaults) -> Vec<f64> {
        self.vehicles_a_day().iter().map(|&(cars, heavy)| cars * p.esal_car + heavy * p.esal_heavy).collect()
    }

    /// The ESALs each link's pavement is designed for, by link id: those it carried in a weekday
    /// as the city was founded (`pavement-design-load`), or carries now if the demand has never
    /// been set, at `p`'s ESALs a pass.
    pub fn design_esals(&self, p: &PavementDefaults) -> Vec<f64> {
        match &self.founding_vehicles {
            Some(day) => day.iter().map(|&(cars, heavy)| cars * p.esal_car + heavy * p.esal_heavy).collect(),
            None => self.esals_a_day(p),
        }
    }

    /// Each link's pavement, by link id, designed by `p` for its design ESALs (see
    /// [`design_esals`](Self::design_esals)).
    pub fn pavements(&self, p: &PavementDefaults) -> Vec<Pavement> {
        self.design_esals(p).into_iter().map(|a_day| p.design.1.pavement(a_day)).collect()
    }

    /// The improvements each link's pavement gets over `years`, by link id, each with the years
    /// from new at which it is done (see [`PavementDefaults::improvements`]): its pavement
    /// designed for its design ESALs (see [`design_esals`](Self::design_esals)), every day of the
    /// year carrying the link's weekday ESALs now (see [`esals_a_day`](Self::esals_a_day)), and
    /// the streets busiest by design classed arterials (see [`PavementDefaults::arterials`]).
    pub fn improvements(&self, p: &PavementDefaults, years: f64) -> Vec<Vec<(f64, Treatment)>> {
        let (design, a_day) = (self.design_esals(p), self.esals_a_day(p));
        design.iter().zip(&a_day).zip(p.arterials(&design)).map(|((&d, &a), arterial)| p.improvements(d, a, arterial, years)).collect()
    }

    /// The structural number HERS's Eq. 4.1 would raise each link's pavement to at an
    /// improvement, by link id: `t`'s floor for the ESALs the link is forecast to carry over the
    /// design period, its weekday ESALs now (see [`esals_a_day`](Self::esals_a_day)) over `p`'s
    /// period and growth. The game raises nothing; this is what the rule the pack holds would do.
    pub fn hers_floors(&self, p: &PavementDefaults, t: &binding::HersThickness) -> Vec<f64> {
        self.esals_a_day(p).into_iter().map(|a| t.sn_floor(p.design.1.esals(a))).collect()
    }

    /// [`improvements`](Self::improvements) as HERS's Eq. 4.1 would run them, each improvement
    /// raising the link's structural number to its floor (see [`hers_floors`](Self::hers_floors)).
    pub fn improvements_raising(&self, p: &PavementDefaults, t: &binding::HersThickness, years: f64) -> Vec<Vec<(f64, Treatment)>> {
        let (design, a_day) = (self.design_esals(p), self.esals_a_day(p));
        design
            .iter()
            .zip(&a_day)
            .zip(p.arterials(&design))
            .map(|((&d, &a), arterial)| p.improvements_raising(d, a, arterial, years, t.sn_floor(p.design.1.esals(a))))
            .collect()
    }

    /// What each link's improvements over `years` cost, by link id (see
    /// [`improvements`](Self::improvements)), each with the years from new at which it is done and
    /// its cost in dollars of `c`'s price year: its class's price a lane-metre times the link's
    /// lanes and length.
    pub fn improvement_costs(&self, p: &PavementDefaults, c: &StreetCostDefaults, years: f64) -> Vec<Vec<(f64, Treatment, f64)>> {
        let (design, a_day) = (self.design_esals(p), self.esals_a_day(p));
        design
            .iter()
            .zip(&a_day)
            .zip(p.arterials(&design))
            .zip(self.lane_metres())
            .map(|(((&d, &a), arterial), lane_metres)| {
                let done = p.improvements(d, a, arterial, years);
                done.into_iter().map(|(y, t)| (y, t, c.per_lane_metre(arterial, t) * lane_metres)).collect()
            })
            .collect()
    }

    /// Each link's lanes times its length, m, by link id.
    pub fn lane_metres(&self) -> Vec<f64> {
        let g = self.network.graph();
        (0..g.link_count()).map(|i| g.link(LinkId(i))).map(|l| l.lanes.len() as f64 * l.length).collect()
    }

    /// Each link's asphalt in the city's year `year`, by link id: its lanes' surface, m², its
    /// lanes times its length times the level's lane width, and its albedo by `a`, aged from
    /// its last resurfacing or reconstruction in `done` by then, or from new. `done` is
    /// [`improvements`](Self::improvements) over at least a check period past `year`, as an
    /// improvement in `year` itself is done in the period `year` begins. Junctions have no width
    /// in the engine, so their surface is not counted.
    pub fn street_albedo(&self, a: &AsphaltAlbedo, done: &[Vec<(f64, Treatment)>], year: f64) -> Vec<(f64, f64)> {
        let width = self.city().grid.lane_width;
        done.iter()
            .zip(self.lane_metres())
            .map(|(done, lane_metres)| {
                let laid = done.iter().map(|&(y, _)| y).filter(|&y| y <= year).fold(0.0, f64::max);
                (lane_metres * width, a.at(year - laid))
            })
            .collect()
    }

    /// What replacing each of the city's mains over `years` costs, in the order of
    /// [`mains`](Self::mains), each with the city's year it is replaced in and its cost in dollars
    /// of `r`'s price year: the cost a metre times the main's length.
    pub fn main_replacement_costs(&self, w: &WaterDefaults, r: &MainRenewalDefaults, years: f64) -> Vec<Vec<(f64, f64)>> {
        let mains = self.mains(w);
        mains.iter().map(|m| m.replacements(r, years).into_iter().map(|y| (y, r.cost.1 * m.km * 1000.0)).collect()).collect()
    }

    /// What the city's water utility bills its dwellings a year as `c` charges, in dollars of
    /// `c`'s rates' year: every dwelling's accounts at one account's bill a year. Floor for work
    /// is not billed, as the pack's volumetric rate is residential.
    pub fn water_charges(&self, c: &WaterChargeDefaults) -> f64 {
        let dwellings: f64 = self.city().demand.blocks.iter().filter_map(|b| b.dwellings).sum();
        dwellings * c.accounts * c.account_year()
    }

    /// What the city's property tax levies a year as `t` sets it, in dollars of `t`'s value's
    /// year: each dwelling at one dwelling's tax times its block's price of a dwelling's floor in
    /// `values` over the price of the average dwelling in the city `founded`, so the city as
    /// founded levies one dwelling's tax on each and a dwelling's taxable value moves with its
    /// price. Floor for work is taxed apart, by [`work_floor_tax`](Self::work_floor_tax).
    pub fn property_tax(&self, t: &PropertyTaxDefaults, values: &[BlockValue], founded: &Founding) -> f64 {
        let price =
            |b: &city::Block| values.iter().find(|v| (v.column, v.row) == (b.column, b.row)).and_then(|v| v.floor_price).unwrap_or(0.0);
        let blocks = &self.city().demand.blocks;
        blocks.iter().map(|b| b.dwellings.unwrap_or(0.0) * price(b) / founded.dwelling_price).sum::<f64>() * t.dwelling_year()
    }

    /// What the city's property tax levies a year on its floor for work as `t` sets it, in
    /// dollars of `t`'s work values' year: each m² of floor area or leasable area at the rate
    /// times the value a m² its land use takes, times its block's price of a m² of floor for work
    /// in `values` over the price of the average m² in the city `founded`, so the city as founded
    /// levies the roll's value over its floor for work as a whole and a floor's taxable value
    /// moves with its price, as a dwelling's does. A use the values give nothing for pays nothing.
    pub fn work_floor_tax(&self, t: &PropertyTaxDefaults, values: &[BlockValue], founded: &Founding) -> f64 {
        let price = |b: &city::Block| {
            values.iter().find(|v| (v.column, v.row) == (b.column, b.row)).and_then(|v| v.commercial_price).unwrap_or(0.0)
        };
        let blocks = &self.city().demand.blocks;
        blocks
            .iter()
            .map(|b| {
                let floor = b.floor_area.unwrap_or(0.0) + b.leasable_area.unwrap_or(0.0);
                floor * t.work.a_square_metre(&b.land_use) * price(b) / founded.work_price
            })
            .sum::<f64>()
            * t.rate
    }

    /// The city's budget as `b` sets it: what improving its streets and renewing its mains cost a
    /// year on average over `years`, and what its water charges, property tax on dwellings and on
    /// floor for work and cordon charge take in a year, each line in its own price year's
    /// dollars, the taxes at the prices development reads.
    pub fn budget(&self, b: &BudgetDefaults, years: f64) -> Result<Vec<BudgetLine>, String> {
        let values = b.development.values(self.city())?;
        let streets: f64 = self.improvement_costs(&b.pavement, &b.streets, years).iter().flatten().map(|&(_, _, d)| d).sum();
        let mains: f64 = self.main_replacement_costs(&b.water, &b.renewal, years).iter().flatten().map(|&(_, d)| d).sum();
        let mut street_nodes: Vec<String> = b.streets.collector.iter().chain(&b.streets.arterial).map(|c| c.0.clone()).collect();
        street_nodes.sort();
        street_nodes.dedup();
        Ok(vec![
            BudgetLine { label: STREET_LINE, side: Side::Spends, year: b.streets.year, a_year: streets / years, nodes: street_nodes },
            BudgetLine {
                label: "water main renewal",
                side: Side::Spends,
                year: b.renewal.year,
                a_year: mains / years,
                nodes: vec![b.renewal.cost.0.clone()],
            },
            BudgetLine {
                label: "water charges",
                side: Side::Takes,
                year: b.charges.year,
                a_year: self.water_charges(&b.charges),
                nodes: b.charges.nodes.to_vec(),
            },
            BudgetLine {
                label: TAX_LABELS[0],
                side: Side::Takes,
                year: b.tax.year,
                a_year: self.property_tax(&b.tax, &values, &b.development.founded),
                nodes: b.tax.nodes.to_vec(),
            },
            BudgetLine {
                label: "cordon charge",
                side: Side::Takes,
                year: b.cordon.year,
                a_year: self.cordon_takings(&b.cordon),
                nodes: vec![binding::KOPPELMAN_BHAT_NODE.to_owned()],
            },
            BudgetLine {
                label: TAX_LABELS[1],
                side: Side::Takes,
                year: b.tax.work.year,
                a_year: self.work_floor_tax(&b.tax, &values, &b.development.founded),
                nodes: {
                    let mut nodes = vec![b.tax.nodes[0].clone(), b.tax.work.nodes[0].clone(), b.tax.work.nodes[1].clone()];
                    nodes.dedup();
                    nodes
                },
            },
        ])
    }

    /// The city's water mains, one under each block of street, in the order of their lower
    /// link's id: each pairs the block's two links, a kilometre for each kilometre of block, and
    /// draws its own a from `w`'s range, in that order from a fixed seed, so the same city lays
    /// the same mains.
    pub fn mains(&self, w: &WaterDefaults) -> Vec<Main> {
        let g = self.network.graph();
        let mut rng = SplitMix64::new(WATER_SEED);
        self.blocks()
            .into_iter()
            .map(|links| Main {
                links,
                km: g.link(links[0]).length / 1000.0,
                rate: BreakRate { initial: w.initial, a: rng.uniform(w.a.0, w.a.1) },
                age: w.age,
            })
            .collect()
    }

    /// The city's distribution transformers, one serving each block of street, in the order of
    /// their lower link's id, as its water mains lie: each pairs the block's two links and draws
    /// its own loss ratio from `p`'s range and its own oil time constant from `p`'s, each in
    /// that order from a fixed seed of its own. Each is rated to carry its founding peak, `p`'s
    /// load or under `doe-triangle` its own draw from DOE's triangle from a third seed, for the
    /// weekday trip ends on its two links as the city was founded
    /// ([`trip_ends_by_hour`](Self::trip_ends_by_hour)), and carries its links' trip ends now
    /// on that rating (`transformer-load-share`): development that adds trips to a block loads
    /// the transformers on its kerbs, and a block of street founded with no trip ends carries
    /// nothing. Under the steady cycle the peak is the day's trip ends at the founding; under
    /// trip-ends-by-hour it is the block's busiest founding hour, and every hour since carries
    /// its trip ends' share of that hour's.
    pub fn transformers(&self, p: &PowerDefaults) -> Vec<Transformer> {
        let mut rng = SplitMix64::new(POWER_SEED);
        let (mut oil, mut peak) = (SplitMix64::new(POWER_OIL_SEED), SplitMix64::new(POWER_PEAK_SEED));
        let (now, founded) = (self.trip_ends_by_hour(), &self.founding_ends);
        let block = |ends: &[[f64; 24]], links: [LinkId; 2]| -> [f64; 24] {
            let mut h = ends[links[0].0];
            h.iter_mut().zip(ends[links[1].0]).for_each(|(a, b)| *a += b);
            h
        };
        self.blocks()
            .into_iter()
            .map(|links| {
                let r = rng.uniform(p.r.0, p.r.1);
                let tau_oil = oil.uniform(p.tau_oil.0, p.tau_oil.1);
                let peak = match p.peak_draw {
                    PeakDraw::Median => p.load,
                    PeakDraw::DoeTriangle => triangle(peak.uniform(0.0, 1.0), p.triangle),
                };
                let (was, is) = (block(founded, links), block(&now, links));
                let (load, shape) = match p.cycle {
                    LoadCycle::Steady => {
                        let rated: f64 = was.iter().sum();
                        (if rated > 0.0 { peak * is.iter().sum::<f64>() / rated } else { 0.0 }, None)
                    }
                    LoadCycle::TripEndsByHour => {
                        let busiest = was.iter().copied().fold(0.0, f64::max);
                        let hours = is.map(|h| if busiest > 0.0 { peak * h / busiest } else { 0.0 });
                        let load = hours.iter().copied().fold(0.0, f64::max);
                        (load, (load > 0.0).then(|| hours.map(|h| h / load)))
                    }
                };
                Transformer { links, load, r, tau_oil, tau_winding: p.tau_winding, shape, thermal: p.thermal, aging: p.aging }
            })
            .collect()
    }

    /// The weekday trip ends in each hour on each link, by link id: the vehicle trips ITE's
    /// rates start and end there in that hour, before any split by mode, so each block's are on
    /// its kerbs. A gate's links have none, as the trips there start and end beyond the city.
    /// [`trip_ends`](Self::trip_ends) is the day's sum.
    pub fn trip_ends_by_hour(&self) -> Vec<[f64; 24]> {
        let mut ends = vec![[0.0; 24]; self.network.graph().link_count()];
        for (h, (_, trips)) in self.ite.iter().enumerate() {
            for t in trips.iter() {
                ends[t.origin.0][h] += t.rate * 3600.0;
                ends[t.destination.0][h] += t.rate * 3600.0;
            }
        }
        for g in self.city.gates() {
            ends[g.entry.0] = [0.0; 24];
            ends[g.exit.0] = [0.0; 24];
        }
        ends
    }

    /// The weekday trip ends a day on each link, by link id: the vehicle trips ITE's rates start
    /// and end there over the day's 24 hours, before any split by mode, so each block's are on
    /// its kerbs. A gate's links have none, as the trips there start and end beyond the city.
    pub fn trip_ends(&self) -> Vec<f64> {
        let mut ends = vec![0.0; self.network.graph().link_count()];
        for (_, trips) in &self.ite {
            for t in trips.iter() {
                ends[t.origin.0] += t.rate * 3600.0;
                ends[t.destination.0] += t.rate * 3600.0;
            }
        }
        for g in self.city.gates() {
            ends[g.entry.0] = 0.0;
            ends[g.exit.0] = 0.0;
        }
        ends
    }

    /// Each block of street's two links, one each way, the lower id first, in the order of it.
    fn blocks(&self) -> Vec<[LinkId; 2]> {
        blocks(self.network.graph())
    }

    /// Non-exhaust PM2.5 the city's vehicles have emitted so far, kg, on both of the lens's
    /// tiers. Each micro vehicle's metres take its own mean speed on micro, to when it left or
    /// to now, as the trip mean speed. Meso keeps no vehicle apart from another, so its metres
    /// take the mean speed of all of them, its metres over its vehicle-seconds.
    pub fn pm25(&self, pm: &NonExhaustPm25) -> f64 {
        self.tier_pm25(pm).iter().map(|(kg, _)| kg).sum()
    }

    /// Non-exhaust PM2.5 emitted on each link so far, kg, by link id: each tier's emission, as
    /// [`pm25`](Self::pm25) takes it, spread over the links by the metres driven on them on that
    /// tier, so the links sum to the city's total. Trip mean speeds are not kept by link, so a
    /// link's share is its metres' and not its own traffic's speed.
    pub fn link_pm25(&self, pm: &NonExhaustPm25) -> Vec<f64> {
        let tiers = self.tier_pm25(pm);
        let mut out = vec![0.0; tiers[0].1.len()];
        for (kg, metres) in tiers {
            let all: f64 = metres.iter().sum();
            if all > 0.0 {
                out.iter_mut().zip(metres).for_each(|(o, m)| *o += kg * m / all);
            }
        }
        out
    }

    /// Non-exhaust PM2.5 emitted beside each of the city's blocks so far, kg, in the order of
    /// [`block_values`]: what [`link_pm25`](Self::link_pm25) gives its four kerbs, the links
    /// with the block on their right, so each street's emission is split between the blocks
    /// either side of it by the way its traffic runs, and the outer side of a street at the
    /// city's edge is beside no block. It is emission beside a block, not a concentration in
    /// it: the engine disperses nothing.
    pub fn block_pm25(&self, pm: &NonExhaustPm25) -> Vec<BlockPm25> {
        let links = self.link_pm25(pm);
        block_cells(&self.city)
            .into_iter()
            .map(|(column, row)| BlockPm25 { column, row, kg: self.city.kerbs(column, row).iter().map(|l| links[l.0]).sum() })
            .collect()
    }

    /// The A-weighted rolling sound power a metre of each link's traffic has averaged so far,
    /// dB re 10⁻¹² W/m, by link id, or `None` where nothing has driven it. As CNOSSOS-EU takes
    /// a road, every vehicle is a light one passing at one speed, v_m, which the game takes as
    /// the cars' v0 under the limit the link is signed with (see
    /// [`MicroSim::link_idm`](sim_core::micro::MicroSim::link_idm)). A link's passes are the metres driven on it over
    /// its length, on both tiers; its vehicles a metre are its passes a second over v_m; and their
    /// sound powers add as energy.
    pub fn link_noise(&self, noise: &RollingNoise) -> Vec<Option<f64>> {
        let (g, t) = (self.network.graph(), self.lens.time());
        self.link_metres()
            .iter()
            .enumerate()
            .map(|(l, &m)| {
                let v = self.lens.micro().link_idm(LinkId(l)).v0;
                (m > 0.0 && t > 0.0).then(|| noise.per_metre(v, m / g.link(LinkId(l)).length / t / v))
            })
            .collect()
    }

    /// The rolling noise beside each of the city's blocks, in the order of [`block_values`]:
    /// the sound power of the traffic along its four kerbs, as [`link_noise`](Self::link_noise)
    /// gives each a metre, times its length, added as energy. Like
    /// [`block_pm25`](Self::block_pm25) it is emission beside a block, not a level in it: the
    /// engine propagates nothing.
    pub fn block_noise(&self, noise: &RollingNoise) -> Vec<BlockNoise> {
        let (g, links) = (self.network.graph(), self.link_noise(noise));
        block_cells(&self.city)
            .into_iter()
            .map(|(column, row)| {
                let kerbs = self.city.kerbs(column, row).into_iter().filter_map(|l| links[l.0].map(|db| (db, g.link(l).length)));
                BlockNoise { column, row, db: energy_sum(kerbs) }
            })
            .collect()
    }

    /// Each tier's non-exhaust PM2.5 so far, kg, micro then meso, with the metres it has driven
    /// on each link.
    fn tier_pm25(&self, pm: &NonExhaustPm25) -> [(f64, &[f64]); 2] {
        let (micro, meso, t) = (self.lens.micro(), self.lens.meso().log(), self.lens.time());
        let legs = micro.log().legs.iter().copied().chain(micro.vehicles().iter().map(|v| v.leg_at(t)));
        [
            (legs.map(|l| pm.emitted(l.metres, l.mean_speed())).sum(), &micro.log().link_metres),
            (pm.emitted(meso.link_metres.iter().sum(), meso.mean_speed()), &meso.link_metres),
        ]
    }

    pub fn defaults(&self) -> &MicroDefaults {
        &self.defaults
    }

    /// The IDM set heavy vehicles drive by where the city's limit is signed; none without
    /// [`set_fleet`](Self::set_fleet).
    pub fn heavy(&self) -> Option<IdmParams> {
        self.fleet.as_ref().map(|&(p, _)| self.signed(p))
    }

    /// The limit the streets are signed with, if any.
    pub fn speed_limit(&self) -> Option<&SpeedLimit> {
        self.limit.as_ref()
    }

    /// Signs the streets with `signed`'s limit, or none, as the game runs: the cars on micro and
    /// those entering drive by its micro set, the heavy vehicles by the fleet's set less the
    /// limit's share of its excess, meso loads its cells already built by its curve and charges
    /// by its slowing, the trips are spread by the game's gravity model settled again on the new
    /// speeds ([`settled`]) unless they are near, and split and assigned again on them. Refused,
    /// with nothing changed, if a wave on the new curve would outrun a meso cell, as one on a
    /// faster curve than the cells were built for can.
    pub fn set_speed_limit(&mut self, signed: &SpeedLimitDefaults) -> Result<(), String> {
        let (m, meso) = (&signed.meso, self.lens.meso_mut());
        meso.set_flow_density(m.flow_density.1.clone())?;
        meso.set_start_up(m.start_up.1.clone());
        if let Some((_, lag)) = &m.head_lag {
            meso.set_head_lag(lag.clone());
        }
        if let Some((_, slowing)) = m.stood_slowing {
            meso.set_stood_slowing(slowing);
        }
        meso.set_approach_slowing(m.approach_slowing.as_ref().map(|a| &a.1));
        self.limit = signed.limit;
        self.defaults = signed.micro.clone();
        self.meso_defaults = signed.meso.clone();
        self.sign_streets()?;
        self.network = Arc::new(self.lens.meso().clone());
        if !matches!(self.city.deterrence, Some(Deterrence { falloff: Falloff::Exponential { .. }, .. })) {
            let macro_ = self.macro_.clone();
            self.city = self.settle(&self.city, &macro_, None)?;
            self.retrip_open(&macro_);
        }
        self.resplit(false)
    }

    /// The limit `link` is signed with in place of the city's, if any.
    pub fn street_limit(&self, link: LinkId) -> Option<SpeedLimit> {
        self.streets[link.0]
    }

    /// Signs `links` with `limit` in place of the city's, or gives them back to the city's, as
    /// the game runs: on them the cars and heavy vehicles give up the limit's share of their
    /// desired speed's excess over it, meso loads them by the curve of the cars' set so slowed,
    /// and the trips are split and assigned again. The charges meso makes for starting and
    /// slowing stay the city's, and the noise beside a link is heard at the cars' speed on it.
    /// Refused, with nothing changed, if a wave on a link's new curve would outrun one of its
    /// meso cells.
    pub fn set_street_limit(&mut self, links: &[LinkId], limit: Option<SpeedLimit>) -> Result<(), String> {
        if let Some(l) = limit {
            let (fd, meso) = (FlowDensity::from_idm(&l.on(&self.free_car)), self.lens.meso());
            let reach = fd.wave() * meso.dt();
            if let Some(&link) = links.iter().find(|&&k| meso.cell_length(k) < reach - 1e-9) {
                return Err(format!(
                    "link {}'s cells are {:.1} m, shorter than a wave's {reach:.1} m step",
                    link.0,
                    meso.cell_length(link)
                ));
            }
        }
        for &link in links {
            self.streets[link.0] = limit;
        }
        self.sign_streets()?;
        self.network = Arc::new(self.lens.meso().clone());
        self.resplit(false)
    }

    /// Closes `links` to vehicles, or opens them again, as a modal filter does: no route enters a
    /// closed link, on meso or micro, from the routes found next, and no trip starts or ends on
    /// one, so a block's trips start and end an equal share on each of its kerbs left open (see
    /// [`StarterCity::ends`]), what passed between two ends passing between them still. The trips
    /// are split again if they are split by mode, and assigned again at once. Vehicles already on
    /// a closed link, or bound for it, drive on. Refused, with nothing changed, if a link is not
    /// the city's or is a gate's, if a block would be left with no kerb open, or if a trip could
    /// no longer reach its end.
    pub fn set_closed(&mut self, links: &[LinkId], closed: bool) -> Result<(), String> {
        let n = self.network.graph().link_count();
        if let Some(l) = links.iter().find(|l| l.0 >= n) {
            return Err(format!("the city has no link {}", l.0));
        }
        if let Some(g) = self.city.gates().into_iter().find(|g| links.contains(&g.entry) || links.contains(&g.exit)) {
            return Err(format!("links {} and {} are a gate's, and a gate is never closed", g.entry.0, g.exit.0));
        }
        let mut city = self.city.clone();
        city.closed.retain(|l| !links.contains(l));
        if closed {
            city.closed.extend(links);
        }
        city.closed.sort_by_key(|l| l.0);
        city.closed.dedup();
        let (was, ends) = (self.city.ends(), city.ends());
        if let Some(e) = ends.iter().find(|e| e.on.is_empty() || e.off.is_empty()) {
            return Err(format!("{:?} would have no kerb open", e.place));
        }
        let mut network = self.lens.meso().clone();
        for l in (0..n).map(LinkId) {
            network.set_closed(l, city.closed.contains(&l));
        }
        let ite: Vec<(Vec<f64>, Arc<[Trips]>)> = self.ite.iter().map(|(r, t)| (r.clone(), respread(&was, &ends, r, t).into())).collect();
        let arcs = assign::arcs(&network);
        if let Some(t) = ite.iter().find_map(|(_, t)| assign::unreachable(n, &arcs, t)) {
            return Err(format!("the trips from link {} could no longer reach link {}", t.origin.0, t.destination.0));
        }
        for l in (0..n).map(LinkId) {
            self.lens.set_closed(l, city.closed.contains(&l));
        }
        self.network = Arc::new(self.lens.meso().clone());
        if let Some((_, hours)) = &mut self.fleet {
            hours.iter_mut().zip(&self.ite).for_each(|(h, (r, _))| *h = respread(&was, &ends, r, h));
        }
        self.ite = ite;
        self.city = city;
        self.resplit(true)
    }

    /// Starts building streets along `segments` of the lattice ([`StarterCity::buildable`]):
    /// while the works last, `b`'s construction time, each street they meet where no junction
    /// is laid yet keeps one through lane fewer each way on each link they meet, and then the
    /// streets open as the clock reaches the time, with a junction wherever they meet another
    /// street, controlled as [`set_control`](Self::set_control) chooses. The city is laid again
    /// each time, the clock and the rest of the game's state carried on and its trips assigned
    /// again at once, with the vehicles and walkers on its streets taken off. Refused, with
    /// nothing changed, where the city refuses it ([`StarterCity::build_refusal`]).
    pub fn build(&mut self, segments: &[Segment], b: &StreetBuildingDefaults) -> Result<(), String> {
        self.change(Change::Build(segments.to_vec(), b.construction))
    }

    /// Demolishes the streets built along `segments`, or stops the works on them, laying the city
    /// again. Refused, with nothing changed, where the city refuses it
    /// ([`StarterCity::demolish_refusal`]), or if a trip could no longer reach its end, as one can
    /// once a street closed beside it has only the built one round it.
    pub fn demolish(&mut self, segments: &[Segment]) -> Result<(), String> {
        self.change(Change::Demolish(segments.to_vec()))
    }

    /// Controls the junction a built street makes at the lattice's point `p` by `control`, laying
    /// the city again if one is laid there. A junction of the founded streets keeps its signals.
    pub fn set_control(&mut self, p: [usize; 2], control: Control) -> Result<(), String> {
        self.change(Change::Control(p, control))
    }

    /// Builds `street` by its points on the plan, m, off the lattice, as [`build`](Self::build)
    /// builds the lattice's segments: its works last `b`'s construction time, each street it
    /// will meet keeps one through lane fewer each way where no junction is laid yet, and then
    /// it opens with a junction wherever it meets another street, controlled as
    /// [`set_control_at`](Self::set_control_at) chooses. Refused, with nothing changed, where
    /// the city refuses it ([`StarterCity::street_refusal`]), held to `b`'s least spacing
    /// between junctions.
    pub fn build_street(&mut self, street: &Street, b: &StreetBuildingDefaults) -> Result<(), String> {
        self.change(Change::BuildStreet(street.clone(), b.construction, b.limits()))
    }

    /// Demolishes `street`, built by points, or stops the works on it, laying the city again.
    /// Refused, with nothing changed, where the city refuses it
    /// ([`StarterCity::demolish_street_refusal`]), or if a trip could no longer reach its end.
    pub fn demolish_street(&mut self, street: &Street) -> Result<(), String> {
        self.change(Change::DemolishStreet(street.clone()))
    }

    /// Divides each block's trips among its kerbs by `split`, laying the city again unless it
    /// already does: each kerb its length's share of the block's kerbs, the game's by the
    /// gameplay default kerb-split, or equal shares, kept for comparison. Refused, with nothing
    /// changed, while a change is being laid off the frame or if a trip could no longer reach
    /// its end.
    pub fn set_kerb_split(&mut self, split: KerbSplit) -> Result<(), String> {
        if self.later.is_some() {
            return Err("the city is still being laid".into());
        }
        if self.city.kerb_split == split {
            return Ok(());
        }
        let mut city = self.city.clone();
        city.kerb_split = split;
        self.lay(city)
    }

    /// Controls the junction a street built by points makes at `at` on the plan, m, by
    /// `control`, laying the city again if one is laid there. At one of the lattice's points
    /// [`set_control`](Self::set_control) chooses instead.
    pub fn set_control_at(&mut self, at: [f64; 2], control: Control) -> Result<(), String> {
        self.change(Change::ControlAt(at, control))
    }

    /// Has [`build`](Self::build), [`demolish`](Self::demolish) and
    /// [`set_control`](Self::set_control) lay the city on a thread of their own, as a player's
    /// changes are laid, so that none holds up the frame: each returns once the city refuses it
    /// or not, and the frame after the laying is done takes it on, the clock having run on
    /// meanwhile, or lays it again then if the game was changed meanwhile. While one is being
    /// laid, another is refused; one refused only when laid is told by
    /// [`take_refusal`](Self::take_refusal). Off by default, so that a run repeats.
    pub fn set_laying_off_frame(&mut self, on: bool) {
        self.off_frame = on;
    }

    /// Whether a change is being laid off the frame; see
    /// [`set_laying_off_frame`](Self::set_laying_off_frame).
    pub fn is_laying(&self) -> bool {
        self.later.is_some()
    }

    /// Why the last change laid off the frame was refused once laid, if it was, the reason given
    /// once.
    pub fn take_refusal(&mut self) -> Option<String> {
        self.refusal.take()
    }

    /// The city `change` makes of this one, and whether it must be laid again; refused, with
    /// nothing changed, where the city refuses it.
    fn planned(&self, change: &Change) -> Result<(StarterCity, bool), String> {
        let mut city = self.city.clone();
        match change {
            Change::Build(segments, _) => {
                if let Some(e) = self.city.build_refusal(segments) {
                    return Err(e);
                }
                if let Some(e) = self.ledger.as_ref().and_then(|l| l.build_refusal(self.city.lane_metres(segments))) {
                    return Err(e);
                }
                city.works.extend(segments);
            }
            Change::Demolish(segments) => {
                if let Some(e) = self.city.demolish_refusal(segments) {
                    return Err(e);
                }
                city.take_down(segments);
            }
            &Change::Control(p, control) => {
                let (xs, ys) = self.city.lattice();
                if p[0] >= xs.len() || p[1] >= ys.len() {
                    return Err(format!("the lattice has no point {p:?}"));
                }
                if self.city.founded_junction(p) {
                    return Err(format!("{p:?} is a junction of the founded streets, which keeps its signals"));
                }
                if control == Control::Signals {
                    if let Some(e) = self.city.signals_refusal_at([xs[p[0]], ys[p[1]]]) {
                        return Err(e);
                    }
                }
                city.controls.retain(|c| c.0 != p);
                city.controls.push((p, control));
                // Laid again only if a street built ends or passes there, on the lattice or by
                // points; the lattice's own junctions are chosen by the same point.
                let at = [xs[p[0]], ys[p[1]]];
                let same = |a: [f64; 2]| (a[0] - at[0]).abs() < plan::RESOLUTION && (a[1] - at[1]).abs() < plan::RESOLUTION;
                let laid = city.built.iter().any(|s| s.a == p || s.b == p) || self.city.built_junctions().into_iter().any(same);
                return Ok((city.clone(), laid));
            }
            Change::BuildStreet(street, _, limits) => {
                if let Some(e) = self.city.street_refusal(street, *limits) {
                    return Err(e);
                }
                if let Some(e) = self.ledger.as_ref().and_then(|l| l.build_refusal(self.city.street_lane_metres(street))) {
                    return Err(e);
                }
                city.street_works.push(street.clone());
            }
            Change::DemolishStreet(street) => {
                if let Some(e) = self.city.demolish_street_refusal(street) {
                    return Err(e);
                }
                city.take_down_streets(std::slice::from_ref(street));
            }
            &Change::ControlAt(at, control) => {
                if !at.iter().all(|v| v.is_finite()) {
                    return Err(format!("no junction can be at {at:?}"));
                }
                if let Some(p) = self.city.lattice_point(at) {
                    return Err(format!("{at:?} is the lattice's point {p:?}, whose control is chosen there"));
                }
                if control == Control::Signals {
                    if let Some(e) = self.city.signals_refusal_at(at) {
                        return Err(e);
                    }
                }
                let same = |a: [f64; 2], b: [f64; 2]| (a[0] - b[0]).abs() < plan::RESOLUTION && (a[1] - b[1]).abs() < plan::RESOLUTION;
                city.junctions.retain(|j| !same(j.0, at));
                city.junctions.push((at, control));
                let laid = self.city.chosen_junctions().into_iter().any(|j| same(j, at));
                return Ok((city, laid));
            }
        }
        Ok((city, true))
    }

    /// Makes `change`, laying the city again on the frame or, if
    /// [`set_laying_off_frame`](Self::set_laying_off_frame), off it.
    fn change(&mut self, change: Change) -> Result<(), String> {
        if self.later.is_some() {
            return Err("the city is still being laid".into());
        }
        let (city, lay) = self.planned(&change)?;
        if !lay {
            self.edits += 1;
            self.city = city;
        } else if self.off_frame {
            let basis = self.basis(city, self.hour);
            let job = thread::spawn(move || Game::laid(basis));
            self.later = Some(Later { change, edits: self.edits, job });
        } else {
            self.lay(city)?;
            self.made(&change);
        }
        Ok(())
    }

    /// What `change` leaves to do once the city is laid: the works it starts, from now, or
    /// those it stops.
    fn made(&mut self, change: &Change) {
        match change {
            Change::Build(segments, construction) => {
                if let Some(l) = &mut self.ledger {
                    l.charge_building(self.city.lane_metres(segments), self.lens.time());
                }
                let opens = self.lens.time() + construction;
                self.works.extend(segments.iter().map(|&s| (s, opens)));
            }
            Change::Demolish(segments) => self.works.retain(|w| !segments.contains(&w.0)),
            Change::Control(..) => {}
            Change::BuildStreet(street, construction, _) => {
                if let Some(l) = &mut self.ledger {
                    l.charge_building(self.city.street_lane_metres(street), self.lens.time());
                }
                self.street_works.push((street.clone(), self.lens.time() + construction));
            }
            Change::DemolishStreet(street) => self.street_works.retain(|w| &w.0 != street),
            Change::ControlAt(..) => {}
        }
    }

    /// Takes on the change laid off the frame, once it is laid or the game has changed since it
    /// started, when it is planned and laid again on the frame.
    fn take_later(&mut self) {
        if !self.later.as_ref().is_some_and(|l| l.edits != self.edits || l.job.is_finished()) {
            return;
        }
        let l = self.later.take().expect("checked above");
        let fresh = l.edits == self.edits;
        let laid = l.job.join().expect("a laying's thread panicked");
        let done = match laid {
            Ok(laid) if fresh && laid.game.hour == self.hour => {
                self.adopt(laid);
                Ok(())
            }
            Err(e) if fresh => Err(e),
            _ => self.planned(&l.change).and_then(|(city, _)| self.lay(city)),
        };
        match done {
            Ok(()) => self.made(&l.change),
            Err(e) => self.refusal = Some(e),
        }
    }

    /// Opens `ledger` on the city, in place of any before: from now it books the budget as the
    /// game's time passes and is charged for the streets [`build`](Self::build) starts, which
    /// refuses a build past its debt limit if it [borrows](Ledger::borrow). The first opened on
    /// a game [read from a map](Self::load_text) saved with a ledger carries on from it: its
    /// balances, entries and game time booked, and, if it borrows, the interest paid.
    pub fn open_ledger(&mut self, mut ledger: Ledger) {
        if let Some(b) = self.booked.take() {
            ledger.carry_on(&b);
        }
        self.ledger = Some(ledger);
    }

    /// Holds `f` as the city as founded, which development prices it against, so that a map
    /// saved holds it and a game loaded from it is priced as this one is, however it has grown.
    pub fn set_founding(&mut self, f: Founding) {
        self.founding = Some(f);
    }

    /// The city as founded, if the game holds it: as set, or as read from a map.
    pub fn founding(&self) -> Option<Founding> {
        self.founding
    }

    /// Holds `levy`, a share of what building a home costs, as the levy on building homes a
    /// player has set, so that a map saved holds it. A round of development
    /// ([`develop`](Self::develop)) is levied by the defaults it is given, which a player's
    /// front end sets from this. Refused, with nothing changed, unless it is finite and at or
    /// above nothing.
    pub fn set_levy(&mut self, levy: f64) -> Result<(), String> {
        if !(levy >= 0.0 && levy.is_finite()) {
            return Err(format!("a levy of {levy} is not a share of what building costs"));
        }
        self.levy = levy;
        Ok(())
    }

    /// The levy on building homes a player has set, none unless one is.
    pub fn levy(&self) -> f64 {
        self.levy
    }

    /// Holds `permit` as the permit a player has chosen, so that a map saved holds it beside the
    /// map's own. A round of development ([`develop`](Self::develop)) grows under the permit it
    /// is given, which a player's front end sets from this. Refused, with nothing changed, if a
    /// floor it lets a block hold is below nothing or not finite.
    pub fn set_permit(&mut self, permit: Option<Permit>) -> Result<(), String> {
        if let Some(p) = permit {
            if [p.dwellings, p.floor_area].iter().flatten().any(|&x| !(x >= 0.0 && x.is_finite())) {
                return Err(format!("a permit of {p:?} does not let a block hold 0 or more of its floor"));
            }
        }
        self.permit = permit;
        Ok(())
    }

    /// The permit a player has chosen, the map's own unless one is.
    pub fn permit(&self) -> Option<Permit> {
        self.permit
    }

    /// The city's ledger, if one is open.
    pub fn ledger(&self) -> Option<&Ledger> {
        self.ledger.as_ref()
    }

    /// Has the open ledger, if any, book `lines` from now on, as the city they are the budget
    /// of changes.
    pub fn set_ledger_lines(&mut self, lines: Vec<BudgetLine>) {
        if let Some(l) = &mut self.ledger {
            l.set_lines(lines);
        }
    }

    /// The streets being built, each segment with the game time it opens at, s.
    pub fn works(&self) -> &[(Segment, f64)] {
        &self.works
    }

    /// The streets being built by points, each with the game time it opens at, s.
    pub fn street_works(&self) -> &[(Street, f64)] {
        &self.street_works
    }

    /// Runs the city, a game second a real second, until every street being built has opened,
    /// then puts the speed back. [`build`](Self::build) with no construction time leaves the
    /// city in its works' state until a frame runs: each street the works meet keeps one through
    /// lane fewer each way and nothing built is laid, so a budget read then is the works' budget,
    /// not the built city's. A ledger open meanwhile accrues the few game seconds this takes.
    pub fn run_works(&mut self) {
        let speed = self.speed();
        self.set_speed(1.0);
        while !self.works.is_empty() || !self.street_works.is_empty() {
            self.frame(0.01);
        }
        self.set_speed(speed);
    }

    /// What building `segments` costs, in dollars of `b`'s price year: the lane-metres of
    /// through lane they lay ([`StarterCity::lane_metres`]) at `b`'s price a lane-metre.
    pub fn build_cost(&self, segments: &[Segment], b: &StreetBuildingDefaults) -> f64 {
        self.city.lane_metres(segments) * b.per_lane_metre
    }

    /// What building `street` by points costs, in dollars of `b`'s price year: the lane-metres
    /// of through lane it lays ([`StarterCity::street_lane_metres`]) at `b`'s price a lane-metre.
    pub fn street_cost(&self, street: &Street, b: &StreetBuildingDefaults) -> f64 {
        self.city.street_lane_metres(street) * b.per_lane_metre
    }

    /// Opens the streets whose works are done: [`LAY_LEAD`] before the first are due, the city
    /// with them open is laid on a thread of its own, and is taken on as the clock reaches
    /// their time, or laid then on the frame if the game was changed meanwhile.
    fn open_works(&mut self) {
        let now = self.lens.time() + 1e-9;
        if self.opening.as_ref().is_some_and(|o| o.edits != self.edits) {
            self.opening = None;
        }
        if self.opening.is_none() {
            let Some(due) = self.works.iter().map(|w| w.1).chain(self.street_works.iter().map(|w| w.1)).min_by(f64::total_cmp) else {
                return;
            };
            if now < due - LAY_LEAD {
                return;
            }
            let done: Vec<Segment> = self.works.iter().filter(|w| w.1 <= due).map(|w| w.0).collect();
            let done_streets: Vec<Street> = self.street_works.iter().filter(|w| w.1 <= due).map(|w| w.0.clone()).collect();
            let mut city = self.city.clone();
            city.open(&done);
            city.open_streets(&done_streets);
            let hour = hour_of_day(self.city.demand.starts_at * 3600.0 + due.max(self.lens.time()));
            let basis = self.basis(city.clone(), hour);
            let job = thread::spawn(move || Game::laid(basis));
            self.opening = Some(Opening { due, done, done_streets, city, edits: self.edits, job });
        }
        if self.opening.as_ref().is_some_and(|o| now >= o.due) {
            let o = self.opening.take().expect("checked above");
            let laid = o.job.join().expect("a laying's thread panicked");
            match laid {
                Ok(laid) if laid.game.hour == self.hour => self.adopt(laid),
                _ => self.lay(o.city).expect("a street opened takes no route away"),
            }
            self.works.retain(|w| !o.done.contains(&w.0));
            self.street_works.retain(|w| !o.done_streets.contains(&w.0));
        }
    }

    /// Lays `city`, its streets built or being built changed, as the game runs: a game is made
    /// on it as [`with_seed`](Self::with_seed) makes one, and this one's state carried on to it,
    /// its clock at the same step, speed and view, its limits, cordon, closures, demand, mode
    /// split, fleet and walkers, its founding loads and the metres driven so far; and its trips
    /// assigned again at once. A founded link keeps its id, and a part of one cut where a built
    /// street meets it is signed and loaded as the link was; a built street is signed with the
    /// city's limit, and is designed for what it carries as it opens. The vehicles and walkers on
    /// the streets are taken off, and the lens's other counts start again. Refused, with nothing
    /// changed, if a trip could no longer reach its end.
    fn lay(&mut self, city: StarterCity) -> Result<(), String> {
        let laid = Game::laid(self.basis(city, self.hour))?;
        self.adopt(laid);
        Ok(())
    }

    /// What laying `city` reads of this game, to be laid in `hour`.
    fn basis(&self, city: StarterCity, hour: usize) -> Basis {
        Basis {
            recount: city.ends() != self.city.ends(),
            city,
            hour,
            defaults: self.defaults.clone(),
            meso_defaults: self.meso_defaults.clone(),
            macro_: self.macro_.clone(),
            seed: self.seed,
            network: Arc::clone(&self.network),
            hours: self.hours.clone(),
            ite: self.ite.clone(),
            split: self.split.clone(),
            fleet: self.fleet.clone(),
            bpr: self.bpr,
            limit: self.limit,
            free_car: self.free_car,
            streets: self.streets.clone(),
            pedestrians: self.pedestrians.clone(),
            founding_ends: self.founding_ends.clone(),
            founding_vehicles: self.founding_vehicles.clone(),
            heavy_ends: self.heavy_ends,
        }
    }

    /// The half of [`lay`](Self::lay) that reads nothing of the clock, and so can run on a
    /// thread of its own: the new game, its lens not yet started, with its trips assigned at
    /// once for `basis`'s hour.
    fn laid(basis: Basis) -> Result<Laid, String> {
        let Basis {
            city,
            hour,
            defaults,
            meso_defaults,
            macro_,
            seed,
            network,
            hours,
            ite,
            split,
            fleet,
            bpr,
            limit,
            free_car,
            streets,
            pedestrians,
            founding_ends,
            founding_vehicles,
            heavy_ends,
            recount,
        } = basis;
        // New streets move the drive between the blocks, and so where the gravity model sends
        // their trips; ARSW's near trips keep the times worked out when they were set.
        let (city, recount) = match city.deterrence {
            Some(Deterrence { falloff: Falloff::Exponential { .. }, .. }) => (city, recount),
            _ => {
                let heavy = fleet.as_ref().map(|_| heavy_ends);
                (settled_with(&city, &meso_defaults, &macro_, split.as_ref().map(|s| (s, heavy)))?.0, true)
            }
        };
        // A street that cuts a block or a kerb moves where the block's trips start and end.
        let (ite, split, fleet) = if recount {
            let ite: Vec<(Vec<f64>, Arc<[Trips]>)> =
                (0..24).map(|h| (end_rates(&city, &macro_, h), city_trips(&city, &macro_, h).into())).collect();
            let split = split.map(|s| Split { beyond: beyond(&city, &macro_), ..s });
            let fleet = fleet.map(|(p, _)| (p, (0..24).map(|h| heavy_trips(&city, &macro_, heavy_ends, h, &ite[h].1)).collect()));
            (ite, split, fleet)
        } else {
            (ite, split, fleet)
        };
        let founded = founding_vehicles.unwrap_or_else(|| day_on(&network, &hours, fleet.as_ref().map(|f| &f.1[..]), bpr));
        let mut open = city.clone();
        open.closed.clear();
        let mut next = Game::with_seed(&open, defaults, &meso_defaults, &macro_, seed);
        next.city = city;
        let (old, new) = (network.graph(), next.network.graph());
        let n = new.link_count();
        // The founded link each link is, or is a part of, if any.
        let parent = |l: LinkId| -> Option<LinkId> {
            if l.0 < old.link_count() {
                return Some(l);
            }
            let (a, b) = (new.junction(new.link(l).from).position, new.junction(new.link(l).to).position);
            (0..old.link_count()).map(LinkId).find(|&k| {
                let (p, q) = (old.junction(old.link(k).from).position, old.junction(old.link(k).to).position);
                let on = |x: [f64; 2]| (0..2).all(|i| x[i] >= p[i].min(q[i]) - 1e-9 && x[i] <= p[i].max(q[i]) + 1e-9);
                let along = |d: [f64; 2], e: [f64; 2]| (d[0] * e[1] - d[1] * e[0]).abs() < 1e-9 && d[0] * e[0] + d[1] * e[1] > 0.0;
                on(a) && on(b) && along([b[0] - a[0], b[1] - a[1]], [q[0] - p[0], q[1] - p[1]])
            })
        };
        let parents: Vec<Option<LinkId>> = (0..n).map(LinkId).map(parent).collect();
        for &l in &next.city.closed {
            next.lens.set_closed(l, true);
        }
        let arcs = assign::arcs(next.lens.meso());
        if let Some(t) = ite.iter().find_map(|(_, t)| assign::unreachable(n, &arcs, t)) {
            return Err(format!("the trips from link {} could no longer reach link {}", t.origin.0, t.destination.0));
        }
        next.hour = hour;
        (next.limit, next.free_car) = (limit, free_car);
        next.streets = parents.iter().map(|p| p.and_then(|k| streets[k.0])).collect();
        (next.ite, next.split, next.fleet, next.heavy_ends) = (ite, split, fleet, heavy_ends);
        next.founding_ends = carry(&founding_ends, n);
        next.sign_streets()?;
        next.network = Arc::new(next.lens.meso().clone());
        if let Some(p) = &pedestrians {
            next.set_walkers(p)?;
        }
        next.resplit(true)?;
        let now = next.vehicles_a_day();
        next.founding_vehicles = Some(
            parents
                .iter()
                .enumerate()
                .map(|(l, p)| match p {
                    Some(k) => founded.get(l).copied().unwrap_or(founded[k.0]),
                    None => now[l],
                })
                .collect(),
        );
        Ok(Laid { game: next })
    }

    /// The half of [`lay`](Self::lay) that reads the clock, on the frame: `laid` takes this
    /// game's place at its step, with its clock, view, works, metres driven so far and any
    /// change being laid off the frame, which is then laid again, its
    /// routes in effect from now and the next assignments owed from now.
    fn adopt(&mut self, laid: Laid) {
        let mut next = laid.game;
        next.lens.start_at((self.lens.time() / MICRO_STEP).round() as u64);
        next.clock = self.clock.clone();
        next.view = self.view;
        let n = next.network.graph().link_count();
        next.carried = (carry(&self.link_metres(), n), carry(&self.heavy_link_metres(), n));
        next.works = std::mem::take(&mut self.works);
        next.street_works = std::mem::take(&mut self.street_works);
        next.edits = self.edits + 1;
        (next.off_frame, next.later, next.refusal) = (self.off_frame, self.later.take(), self.refusal.take());
        next.ledger = self.ledger.take();
        for &(trial, on) in &self.trials {
            trial.apply(&mut next.lens, on);
        }
        next.trials = std::mem::take(&mut self.trials);
        next.pending.clear();
        next.assigned_at = next.lens.time();
        next.turned();
        next.schedule();
        next.place_lens();
        *self = next;
    }

    /// The city with `built` open as well, laid on a thread of its own as
    /// [`build`](Self::build) would lay it, for a forecast: the game it gives starts from no
    /// time, its trips assigned for this hour, and carries nothing driven so far. Refused at
    /// once where the city refuses building `built` ([`StarterCity::build_refusal`]); and when
    /// joined, if a trip could no longer reach its end.
    pub fn laying(&self, built: &[Segment]) -> Result<Laying, String> {
        if !built.is_empty() {
            if let Some(e) = self.city.build_refusal(built) {
                return Err(e);
            }
        }
        let mut city = self.city.clone();
        city.open(built);
        let basis = self.basis(city, self.hour);
        Ok(Laying(thread::spawn(move || Game::laid(basis).map(|l| l.game))))
    }

    /// The city with `street`, built by points, open as well, laid on a thread of its own as
    /// [`build_street`](Self::build_street) would lay it, for a forecast as
    /// [`laying`](Self::laying) gives one. Refused at once where the city refuses building it
    /// ([`StarterCity::street_refusal`]), held to `b`'s limits on the junctions it makes.
    pub fn laying_street(&self, street: &Street, b: &StreetBuildingDefaults) -> Result<Laying, String> {
        if let Some(e) = self.city.street_refusal(street, b.limits()) {
            return Err(e);
        }
        let mut city = self.city.clone();
        city.open_streets(std::slice::from_ref(street));
        let basis = self.basis(city, self.hour);
        Ok(Laying(thread::spawn(move || Game::laid(basis).map(|l| l.game))))
    }

    /// The links closed to vehicles, in order; see [`set_closed`](Self::set_closed).
    pub fn closed(&self) -> &[LinkId] {
        &self.city.closed
    }

    /// Every link along a kerb of a block with dwellings, both ways, in order.
    pub fn streets_beside_homes(&self) -> Vec<LinkId> {
        let g = self.network.graph();
        let mut links: Vec<LinkId> = block_cells(&self.city)
            .into_iter()
            .filter(|&(column, row)| {
                self.city.demand.blocks.iter().any(|b| (b.column, b.row) == (column, row) && b.dwellings.is_some_and(|d| d > 0.0))
            })
            .flat_map(|(column, row)| self.city.kerbs(column, row))
            .flat_map(|kerb| {
                let (a, b) = (g.link(kerb).from, g.link(kerb).to);
                std::iter::once(kerb).chain((0..g.link_count()).map(LinkId).filter(move |&l| g.link(l).from == b && g.link(l).to == a))
            })
            .collect();
        links.sort_by_key(|l| l.0);
        links.dedup();
        links
    }

    /// Gives micro the cars' and heavy vehicles' sets with no limit, and signs each link with
    /// its own limit, or else the city's: micro's vehicles on it drive by that limit, and meso
    /// loads it by the city's curve or, with a limit of its own, the curve of the cars' set
    /// under it.
    fn sign_streets(&mut self) -> Result<(), String> {
        self.edits += 1;
        self.lens.set_drivers(self.free_car, self.fleet.as_ref().map(|&(h, _)| h));
        let caps = self.bend_caps();
        // One curve per (limit, cap) pair, so a city of one limit builds one.
        let mut curves: Vec<(Option<SpeedLimit>, Option<f64>, FlowDensity)> = Vec::new();
        for (l, street) in self.streets.iter().enumerate() {
            let fd = match (*street, caps[l]) {
                (None, None) => self.lens.meso().flow_density().clone(),
                (limit, cap) => match curves.iter().find(|(s, c, _)| (*s, *c) == (limit, cap)) {
                    Some((_, _, fd)) => fd.clone(),
                    None => {
                        let p = limit.or(self.limit).map_or(self.free_car, |s| s.on(&self.free_car));
                        let p = cap.map_or(p, |c| IdmParams { v0: p.v0.min(c), ..p });
                        curves.push((limit, cap, FlowDensity::from_idm(&p)));
                        curves[curves.len() - 1].2.clone()
                    }
                },
            };
            self.lens.set_link_limit(LinkId(l), street.or(self.limit), caps[l], fd)?;
        }
        Ok(())
    }

    /// The speed each link's desired speed is capped at, m/s, if it ends at a bend: the pack's
    /// relation at the bend's radius, or at the gameplay default's where the street gives none,
    /// a cul-de-sac's head at its own default's, and the lesser where both its ends are bends
    /// ([`BendDefaults`]).
    fn bend_caps(&self) -> Vec<Option<f64>> {
        let bends = self.city.bends();
        let BendDefaults { speed, radius, head_radius, .. } = &self.defaults.bend;
        let g = self.lens.meso().graph();
        let cap = |b: city::Bend| speed.at(if b.head { *head_radius } else { b.radius.unwrap_or(*radius) });
        (0..g.link_count())
            .map(|l| {
                let link = g.link(LinkId(l));
                [link.from, link.to].iter().filter_map(|j| bends[j.0]).map(cap).reduce(f64::min)
            })
            .collect()
    }

    /// The speed each link's desired speed is capped at, m/s, if it ends at a bend; see
    /// [`BendDefaults`].
    pub fn link_cap(&self, link: LinkId) -> Option<f64> {
        self.lens.micro().link_cap(link)
    }

    /// `p` less the share of its excess the streets' limit takes, if they are signed with one.
    fn signed(&self, p: IdmParams) -> IdmParams {
        self.limit.map_or(p, |l| l.on(&p))
    }

    pub fn city(&self) -> &StarterCity {
        &self.city
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sim_core::emission::SpeedCorrected;
    use sim_core::micro::Leg;

    fn game() -> Game {
        Game::load(&pack::repo_root().unwrap()).unwrap()
    }

    #[test]
    fn a_trip_ending_on_a_block_takes_that_block_s_own_work_density() {
        let root = pack::repo_root().unwrap();
        let start = StarterCity::parse(&std::fs::read_to_string(root.join("starter-city.toml")).unwrap()).unwrap();
        let s = ModeSplitDefaults::load(&root).unwrap();
        let f = &s.work_floor;
        let acre = pack::units::Unit::EmployeePerCommercialAcre;
        assert!((f.per_floor_area - 3.3 / (1000.0 * 0.092_903_04)).abs() < 1e-12, "{}", f.per_floor_area);
        assert_eq!(f.per_leasable_area, f.per_floor_area);
        assert!((f.most - acre.to_si(1068.0)).abs() < 1e-15);
        let ends = start.ends();
        let beyond = s.traveller.employment_density;
        let density = work_densities(&start, &ends, f, beyond);
        let land = start.grid.block * start.grid.block;
        for (e, &d) in ends.iter().zip(&density) {
            match e.place {
                Place::Gate(_) => assert_eq!(d, beyond),
                Place::Block(column, row, _) => {
                    let here = start.demand.blocks.iter().filter(|b| (b.column, b.row) == (column, row));
                    let floor: f64 = here.map(|b| b.floor_area.unwrap_or(0.0) + b.leasable_area.unwrap_or(0.0)).sum();
                    assert!((d - floor * f.per_floor_area / land).abs() < 1e-12, "({column}, {row}): {d}");
                }
            }
        }
        assert!(density.contains(&0.0) && density.iter().any(|&d| d > acre.to_si(24.0)));
        let tight = binding::WorkFloor { most: acre.to_si(1.0), ..*f };
        assert!(work_densities(&start, &ends, &tight, beyond).iter().all(|&d| d <= tight.most || d == beyond));
    }

    #[test]
    fn the_design_measures_read_the_half_mile_buffer_and_the_pack_s_design_effects_and_apply_them_to_nothing() {
        let root = pack::repo_root().unwrap();
        let d = DesignMeasureDefaults::load(&root).unwrap();
        assert!((d.buffer - 804.672).abs() < 1e-6, "{}", d.buffer);
        assert_eq!(d.legs, 3);
        let vmt: Vec<(&str, f64)> = d.vmt.iter().map(|e| (e.id.as_str(), e.elasticity)).collect();
        assert_eq!(vmt, [("design-decreases-vmt-ewing-cervero-2010", -0.12), ("design-decreases-vmt-stevens-2017", -0.14)]);
        assert_eq!((d.walking.id.as_str(), d.walking.elasticity, d.walking.tier), ("design-increases-walking", 0.39, pack::Tier::Verified));
        assert!(d.walking.basis.contains("pooled"), "{}", d.walking.basis);
        // The four-way share's effects the corpus holds and the pack omits, read around it.
        let four_way: Vec<(&str, f64, &str)> = d.four_way_vmt.iter().map(|e| (e.id.as_str(), e.elasticity, e.node.as_str())).collect();
        assert_eq!(
            four_way,
            [
                ("four-way-vmt-elasticity-ewing-cervero-2010", -0.12, "built-environment-dimension/design.yml"),
                ("four-way-vmt-elasticity-stevens-2017", -0.06, "pathway/design-reduces-vmt.yml")
            ]
        );
        let w = &d.four_way_walking;
        assert_eq!(
            (w.id.as_str(), w.elasticity, w.tier, w.node.as_str()),
            ("four-way-walking-elasticity", -0.06, pack::Tier::Verified, "pathway/design-increases-walking.yml")
        );
        assert!(w.span.contains("−0.06 over 5 studies") && w.span.ends_with("[verified]"), "{}", w.span);
        assert_eq!(d.clifton_beta_std, ("model-i".to_string(), -0.117));
        let city = StarterCity::parse(&std::fs::read_to_string(root.join("starter-city.toml")).unwrap()).unwrap();
        let m = d.measure(&city);
        assert_eq!((m.intersections, m.blocks.len(), m.four_way, m.four_way_share), (16, 9, 16, Some(1.0)));
        assert!((m.density * 1e6 - 16.0 / 0.5776).abs() < 1e-9, "{} a km²", m.density * 1e6);
        // Block size, the third measure, is read from the plan's faces and set beside nothing: the
        // corpus holds no elasticity to it, and the defaults carry none.
        let s = m.block_size.unwrap();
        assert_eq!((s.faces, s.mean_area.round(), s.mean_perimeter.round()), (9, 14_400.0, 480.0));
    }

    #[test]
    fn a_settled_city_settled_again_keeps_its_drive_in_a_pass_and_one_settled_cold_reaches_it() {
        let root = pack::repo_root().unwrap();
        let (macro_, meso) = (MacroDefaults::load(&root).unwrap(), MesoDefaults::load(&root).unwrap());
        let g = game();
        let split = Some((g.split.as_ref().unwrap(), Some(g.heavy_ends)));
        let (again, passes) = settled_with(g.city(), &meso, &macro_, split).unwrap();
        assert_eq!((again.deterrence.as_ref(), passes), (g.city().deterrence.as_ref(), 1));
        let mut cold = g.city().clone();
        cold.deterrence = None;
        let (unsplit, _) = settled_in(&cold, &meso, &macro_);
        assert!(unsplit.deterrence.unwrap().flows.is_empty());
        let (cold, passes) = settled_with(&cold, &meso, &macro_, split).unwrap();
        assert!(passes > 1, "{passes}");
        let hour = busiest_hour(&cold, &macro_);
        let (a, b) = (city_trips(&cold, &macro_, hour), city_trips(g.city(), &macro_, hour));
        let moved: f64 = a.iter().zip(&b).map(|(x, y)| (x.rate - y.rate).abs()).sum();
        assert!(moved < 2.0 * macro_.distribution.settled * b.iter().map(|t| t.rate).sum::<f64>(), "{moved}");
    }

    #[test]
    fn every_hour_s_split_reads_the_car_times_of_the_flows_the_settle_left_not_empty_streets() {
        let g = game();
        let d = g.city().deterrence.as_ref().unwrap();
        assert!(d.flows.iter().any(|&(_, _, f)| f > 0.0));
        let flows = g.settled_flows();
        assert_eq!(flows.len(), assign::arcs(&g.network).len());
        let split = g.split.as_ref().unwrap();
        let hour = busiest_hour(g.city(), &g.macro_);
        let heavy = g.fleet.as_ref().map(|(_, hours)| &hours[hour][..]);
        let at = |flows: &[f64]| -> Vec<f64> {
            let (_, trips, _) = split_trips(g.city(), &g.network, g.bpr, split, (&g.ite[hour].1, heavy), flows).unwrap();
            trips.iter().map(|t| t.rate).collect()
        };
        let settled = at(&flows);
        assert_eq!(settled, g.hours[hour].1.iter().map(|t| t.rate).collect::<Vec<_>>());
        // The settled streets are slower than empty ones, so fewer drive.
        assert!(settled.iter().sum::<f64>() < at(&[]).iter().sum::<f64>());
    }

    #[test]
    fn the_larger_city_keeps_most_of_its_trips_on_its_blocks_and_its_gates_with_no_site_send_none() {
        let root = pack::repo_root().unwrap();
        let city = StarterCity::parse(&std::fs::read_to_string(root.join("larger-city.toml")).unwrap()).unwrap();
        let (macro_, meso) = (MacroDefaults::load(&root).unwrap(), MesoDefaults::load(&root).unwrap());
        macro_.check(&city).unwrap();
        assert_eq!(block_cells(&city).len(), 49);
        let hour = busiest_hour(&city, &macro_);
        let ends = city.ends();
        let block = |l: LinkId| ends.iter().any(|e| matches!(e.place, Place::Block(..)) && (e.on.contains(&l) || e.off.contains(&l)));
        let trips = city_trips(&city, &macro_, hour);
        let all: f64 = trips.iter().map(|t| t.rate).sum();
        let between: f64 = trips.iter().filter(|t| block(t.origin) && block(t.destination)).map(|t| t.rate).sum();
        assert!(between > 0.5 * all, "{between} of {all}");
        // 28 of its 32 gates have no site beyond them, and their sources send nothing.
        let silent = gate_rates(&city, &macro_, hour).iter().filter(|&&r| r == 0.0).count();
        assert_eq!(silent, 28);
        meso_city(&city, &meso, &macro_, hour);
    }

    #[test]
    fn development_founded_on_the_starter_city_is_development_as_loaded() {
        let root = pack::repo_root().unwrap();
        let d = DevelopmentDefaults::load(&root).unwrap();
        let city = Game::load(&root).unwrap().city().clone();
        assert_eq!(d.clone().founded_on(&city).unwrap().founded, d.founded);
        let larger = StarterCity::parse(&std::fs::read_to_string(root.join("larger-city.toml")).unwrap()).unwrap();
        assert_ne!(d.founded_on(&larger).unwrap().founded, DevelopmentDefaults::load(&root).unwrap().founded);
    }

    #[test]
    fn near_and_gravity_trips_keep_what_each_end_sends_and_its_gates_and_draw_its_blocks_closer() {
        let root = pack::repo_root().unwrap();
        let (macro_, near) = (MacroDefaults::load(&root).unwrap(), NearDefaults::load(&root).unwrap());
        let fleet = FleetDefaults::load(&root, &MicroDefaults::load(&root).unwrap()).unwrap();
        let mut game = Game::load(&root).unwrap();
        // The blocks' trips drive some of the city's vehicle-metres, and the gates' between them the rest.
        let (all, blocks) = (0..24).map(|h| game.travel(h)).fold((0.0, 0.0), |a, t| (a.0 + t.driving, a.1 + t.block_driving));
        assert!(blocks > 0.0 && blocks < all, "{blocks} of {all}");
        let gravity = game.city().clone();
        let g = gravity.deterrence.clone().expect("the game's city is settled");
        assert_eq!((g.falloff, g.cells.len()), (Falloff::Gamma { b: macro_.distribution.b, c: macro_.distribution.c }, 9));
        let mut free = gravity.clone();
        free.deterrence = None;
        game.set_near(Some(&near), &macro_, Some(&fleet)).unwrap();
        let n = game.city().deterrence.clone().expect("near");
        assert_eq!((n.falloff, n.cells.len()), (Falloff::Exponential { nu: near.nu }, 9));
        let ends = free.ends();
        let block = |l: LinkId, on: bool| {
            ends.iter().find(|e| if on { e.on.contains(&l) } else { e.off.contains(&l) }).and_then(|e| match e.place {
                Place::Block(c, r, _) => Some((c, r)),
                Place::Gate(_) => None,
            })
        };
        let hour = busiest_hour(&free, &macro_);
        let was = city_trips(&free, &macro_, hour);
        for (spread, d) in [(&gravity, &g), (game.city(), &n)] {
            let now = city_trips(spread, &macro_, hour);
            assert_eq!(was.len(), now.len());
            let mut sent = std::collections::HashMap::new();
            let (mut apart_was, mut apart_now, mut between) = (0.0, 0.0, 0.0);
            for (w, t) in was.iter().zip(&now) {
                assert_eq!((w.origin, w.destination), (t.origin, t.destination));
                *sent.entry(w.origin).or_insert(0.0) += w.rate - t.rate;
                match (block(w.origin, true), block(w.destination, false)) {
                    (Some(a), Some(b)) => {
                        let s = d.time(a, b).unwrap();
                        (apart_was, apart_now, between) = (apart_was + w.rate * s, apart_now + t.rate * s, between + w.rate);
                    }
                    _ if block(w.destination, false).is_none() => assert!((w.rate - t.rate).abs() < 1e-12, "a gate's trips moved"),
                    _ => {}
                }
            }
            assert!(sent.values().all(|d: &f64| d.abs() < 1e-9), "an end sends what it did");
            assert!(between > 0.0 && apart_now < apart_was, "{apart_was} to {apart_now}");
        }
        game.set_near(None, &macro_, Some(&fleet)).unwrap();
        assert_eq!(game.city().deterrence, Some(g));
        assert_eq!(city_trips(game.city(), &macro_, hour), city_trips(&gravity, &macro_, hour));
    }

    fn conserved(g: &Game) {
        let l = g.lens();
        let gap = l.entered() - l.exited() - l.in_city();
        assert!(gap.abs() < 1e-6, "entered {:.3}, left {:.3}, in the city {:.3}", l.entered(), l.exited(), l.in_city());
    }

    /// Runs `g` at 60 frames a second until game time `t`, checking that it keeps every vehicle.
    fn run(g: &mut Game, t: f64) {
        while g.lens().time() + 1e-9 < t {
            g.frame(1.0 / 60.0);
            conserved(g);
        }
    }

    #[test]
    fn the_starter_city_fills_and_drains() {
        // The whole city is in view, so every vehicle drives on micro once it is in.
        let mut g = game();
        g.set_speed(LENS_MAX_SPEED);
        run(&mut g, 300.0);
        let (lens, micro) = (g.lens(), g.lens().micro());
        let log = micro.log();
        assert!(lens.exited() > 100.0, "{:.1} left", lens.exited());
        assert!(lens.meso().vehicles() < 1e-9, "{:.2} on meso links", lens.meso().vehicles());
        assert!(log.min_gap > 0.0, "min gap {}", log.min_gap);
        assert!(!log.crossings.iter().any(|c| c.on_red), "a vehicle crossed on red");
        assert!(log.crossings.iter().any(|c| c.on_amber), "no vehicle went on amber");
        let lefts = log.crossings.iter().filter(|c| micro.graph().lane(c.lane).index == g.city().grid.lanes).count();
        assert!(lefts > 10, "{lefts} left turns");
        // Some go after their arrow and its amber, giving way on their street's through green.
        let s = &g.city().signals;
        let arrows = city::Signals { permissive_left: false, ..s.clone() };
        let on_arrow = |t: f64| {
            let u = t.rem_euclid(s.cycle);
            [city::Phase::EastWestLeft, city::Phase::NorthSouthLeft].iter().any(|&p| {
                let (a, b) = arrows.green(p);
                u >= a && u < b + s.amber
            })
        };
        let permissive = log.crossings.iter().filter(|c| micro.graph().lane(c.lane).index == g.city().grid.lanes && !on_arrow(c.t)).count();
        assert!(permissive > 10, "{permissive} of {lefts} left turns went after their arrow");
        let least = log.conflicts.iter().map(|c| c.pet).fold(f64::INFINITY, f64::min);
        assert!(least >= g.city().signals.all_red, "least post-encroachment time {least:.2} s");
    }

    #[test]
    fn the_ledger_books_each_line_as_time_passes_and_charges_a_build_once_as_its_works_start() {
        let root = pack::repo_root().unwrap();
        let b = StreetBuildingDefaults::load(&root).unwrap();
        let d = LedgerDefaults::load(&root).unwrap();
        assert_eq!(d.years_per_day, 1.0);
        let budget = BudgetDefaults::load(&root).unwrap();
        let mut g = game();
        let lines = g.budget(&budget, 100.0).unwrap();
        g.open_ledger(Ledger::new(lines.clone(), &b, &d));
        let opened: Vec<u16> = g.ledger().unwrap().accounts().iter().map(|a| a.0).collect();
        assert_eq!(opened, [1990, 2002, 2021, 2023, 2025]);
        g.set_speed(LENS_MAX_SPEED);
        run(&mut g, 60.0);
        let l = g.ledger().unwrap();
        let years = 60.0 / 86400.0;
        assert!((l.years() - years).abs() < 1e-12);
        // The property tax is booked in 2025 with the water charges and the tax on floor for work.
        let tax = l.accounts().iter().find(|a| a.0 == 2025).unwrap().1;
        assert!((tax / ((lines[2].a_year + lines[3].a_year + lines[5].a_year) * years) - 1.0).abs() < 1e-9, "{tax}");
        let streets = l.accounts().iter().find(|a| a.0 == 2002).unwrap().1;
        assert!((streets / (-lines[0].a_year * years) - 1.0).abs() < 1e-9, "{streets}");
        let cross: Vec<Segment> = [([4, 5], [4, 6]), ([4, 6], [4, 7]), ([3, 6], [4, 6]), ([4, 6], [5, 6])]
            .into_iter()
            .map(|(p, q)| Segment::new(p, q).unwrap())
            .collect();
        assert!(g.build(&cross[..1], &b).is_err(), "part way across a block");
        assert!(g.ledger().unwrap().entries().is_empty(), "a refused build is not charged");
        g.set_laying_off_frame(true);
        g.build(&cross, &b).unwrap();
        assert!(g.ledger().unwrap().entries().is_empty(), "charged as the works start, once laid");
        while g.works().is_empty() {
            g.frame(1.0 / 60.0);
        }
        let l = g.ledger().expect("the ledger is carried as the city is laid again");
        let cost = g.build_cost(&cross, &b);
        assert_eq!(l.entries().len(), 1);
        let e = &l.entries()[0];
        assert_eq!((e.label, e.year), ("building streets", 2021));
        assert!((e.amount + cost).abs() < 1e-6 && e.time >= 60.0);
        let building = l.accounts().iter().find(|a| a.0 == 2021).unwrap().1;
        assert!((building + cost).abs() < 1e-6, "{building} {cost}");
        let streets_now = l.accounts().iter().find(|a| a.0 == 2002).unwrap().1;
        let booked = -lines[0].a_year * l.years();
        assert!((streets_now - booked).abs() < 1e-6, "{streets_now} {booked}");
    }

    #[test]
    fn a_city_saved_after_building_and_development_loads_again_with_its_streets_floor_and_trips() {
        let root = pack::repo_root().unwrap();
        let (d, l, macro_) =
            (DevelopmentDefaults::load(&root).unwrap(), LevyDefaults::load(&root).unwrap(), MacroDefaults::load(&root).unwrap());
        let fleet = FleetDefaults::load(&root, &MicroDefaults::load(&root).unwrap()).unwrap();
        let b = StreetBuildingDefaults { construction: 0.0, ..StreetBuildingDefaults::load(&root).unwrap() };
        let mut g = game();
        let across = [Segment::new([2, 1], [2, 2]).unwrap(), Segment::new([2, 2], [2, 3]).unwrap()];
        g.build(&across, &b).unwrap();
        g.build(&g.city().ring(), &b).unwrap();
        g.set_speed(1.0);
        while !g.works().is_empty() {
            g.frame(0.01);
        }
        g.set_control([0, 1], Control::Signals).unwrap();
        for _ in 0..3 {
            g.develop(&d, &l, None, &macro_, Some(&fleet)).unwrap();
        }
        assert!(g.city().demand.blocks.iter().any(|b| (b.column, b.row, b.part) == (1, 1, Part::West)));
        let map = g.map().unwrap();
        assert!(map.starts_with("# A city saved") && map.contains("[[built]]") && map.contains("part = \"west\""));
        let again = Game::load_text(&root, &map, None).unwrap();
        assert_eq!((&again.city().built, &again.city().controls), (&g.city().built, &g.city().controls));
        assert_eq!(again.lens().meso().graph().link_count(), g.lens().meso().graph().link_count());
        let floor = |g: &Game| {
            g.city()
                .demand
                .blocks
                .iter()
                .map(|b| (b.column, b.row, b.part, b.land_use.clone(), b.dwellings, b.floor_area, b.leasable_area))
                .collect::<Vec<_>>()
        };
        assert_eq!(floor(&again), floor(&g));
        assert_eq!(again.city().demand.workers, g.city().demand.workers);
        assert!(g.city().demand.workers > 1.0, "development has grown the workers");
        let trips = |g: &Game, h| g.trips_in(h).0.iter().map(|t| (t.origin, t.destination, t.rate)).collect::<Vec<_>>();
        for h in 0..24 {
            assert_eq!(trips(&again, h), trips(&g, h), "hour {h}");
        }
        let city = g.city().map().unwrap();
        let half = city.replacen("[[built]]\na = [2, 2]\nb = [2, 3]\n", "", 1);
        assert_ne!(half, city);
        assert!(StarterCity::parse(&half).unwrap_err().starts_with("built: the street would end at [2, 2]"));
    }

    #[test]
    fn a_game_saved_after_development_grows_again_as_the_game_it_was_saved_from() {
        let root = pack::repo_root().unwrap();
        let (l, macro_) = (LevyDefaults::load(&root).unwrap(), MacroDefaults::load(&root).unwrap());
        let mut g = game();
        let d = DevelopmentDefaults::load(&root).unwrap().founded_for(&g).unwrap();
        g.set_founding(d.founded);
        g.develop(&d, &l, None, &macro_, None).unwrap();
        let map = g.map().unwrap();
        assert!(map.contains("[game.founding]"));
        let mut again = Game::load_text(&root, &map, None).unwrap();
        let held = DevelopmentDefaults::load(&root).unwrap().founded_for(&again).unwrap();
        assert_eq!(held.founded, d.founded);
        let anew = DevelopmentDefaults::load(&root).unwrap().founded_on(again.city()).unwrap();
        assert_ne!(anew.founded, d.founded, "the city grown is not the city founded");
        assert_eq!(held.values(again.city()).unwrap(), d.values(g.city()).unwrap());
        let grown = |g: &mut Game| {
            g.develop(&d, &l, None, &macro_, None).unwrap();
            g.city().demand.blocks.iter().map(|b| (b.dwellings, b.floor_area)).collect::<Vec<_>>()
        };
        assert_eq!(grown(&mut again), grown(&mut g));
        let bad = map.replacen("dwelling_price = ", "dwelling_price = -", 1);
        assert!(Game::load_text(&root, &bad, None).err().unwrap().starts_with("game: a founding of"));
    }

    #[test]
    fn a_game_saved_with_a_levy_set_loads_again_with_it_set() {
        let root = pack::repo_root().unwrap();
        let mut g = game();
        assert!(!g.map().unwrap().contains("levy"), "no levy, nothing saved");
        g.set_levy(0.1).unwrap();
        assert!(g.set_levy(-0.5).is_err() && g.levy() == 0.1);
        let map = g.map().unwrap();
        assert!(map.contains("levy = 0.1"));
        assert_eq!(Game::load_text(&root, &map, None).unwrap().levy(), 0.1);
        let bad = map.replace("levy = 0.1", "levy = -0.1");
        assert_eq!(Game::load_text(&root, &bad, None).err().unwrap(), "game: a levy of -0.1 is not a share of what building costs");
    }

    #[test]
    fn a_game_saved_with_a_permit_chosen_loads_again_with_it_chosen_and_the_map_s_own_kept() {
        let root = pack::repo_root().unwrap();
        let mut g = game();
        assert_eq!(g.permit(), None);
        assert!(!g.map().unwrap().contains("permit"), "the map's own, nothing saved");
        let most = Permit { dwellings: Some(40.0), floor_area: None };
        assert!(g.set_permit(Some(Permit { dwellings: Some(-1.0), floor_area: None })).is_err() && g.permit().is_none());
        g.set_permit(Some(most)).unwrap();
        let (d, l, m) =
            (DevelopmentDefaults::load(&root).unwrap(), LevyDefaults::load(&root).unwrap(), MacroDefaults::load(&root).unwrap());
        g.develop(&d.founded_on(g.city()).unwrap(), &l, g.permit(), &m, None).unwrap();
        assert_eq!(g.city().demand.permit, None, "a round keeps the map's own permit");
        let map = g.map().unwrap();
        assert!(map.contains("[game.permit]") && !map.contains("[demand.permit]"), "{map}");
        let again = Game::load_text(&root, &map, None).unwrap();
        assert_eq!((again.permit(), again.city().demand.permit), (Some(most), None));
        // Choosing none on a map with a permit of its own is saved as a permit with no floor set.
        let mut own = Game::load_text(&root, &map.replace("[game.permit]", "[demand.permit]"), None).unwrap();
        assert_eq!(own.permit(), Some(most));
        own.set_permit(None).unwrap();
        let map = own.map().unwrap();
        assert!(map.contains("[game.permit]") && map.contains("[demand.permit]"));
        assert_eq!(Game::load_text(&root, &map, None).unwrap().permit(), None);
    }

    #[test]
    fn a_game_saved_with_trials_switched_loads_again_with_them_switched() {
        let root = pack::repo_root().unwrap();
        let mut g = game();
        let (off, on) = (
            Trial::ALL.into_iter().find(|t| g.trial(*t)).expect("a trial on by default"),
            Trial::ALL.into_iter().find(|t| !g.trial(*t)).expect("a trial off by default"),
        );
        g.set_trial(off, false);
        g.set_trial(on, true);
        let map = g.map().unwrap();
        assert!(map.contains("[game.trials]"));
        let again = Game::load_text(&root, &map, None).unwrap();
        assert!(Trial::ALL.iter().all(|&t| again.trial(t) == g.trial(t)));
        assert!(!game().map().unwrap().contains("[game.trials]"), "nothing switched, nothing saved");
        let bad = map.replace(&format!("{:?}", on.name()), "\"fly\"");
        assert_eq!(Game::load_text(&root, &bad, None).err().unwrap(), "game: the game has no trial \"fly\"");
    }

    #[test]
    fn a_game_saved_while_streets_are_built_loads_again_with_them_opening_when_they_would() {
        let root = pack::repo_root().unwrap();
        let b = StreetBuildingDefaults::load(&root).unwrap();
        let mut g = game();
        let ring = g.city().ring();
        let (first, rest) = ring.split_at(2);
        g.build(first, &StreetBuildingDefaults { construction: 600.0, ..b }).unwrap();
        g.set_speed(LENS_MAX_SPEED);
        while g.lens().time() < 60.0 {
            g.frame(0.1);
        }
        g.build(rest, &StreetBuildingDefaults { construction: 1200.0, ..b }).unwrap();
        let map = g.map().unwrap();
        assert!(map.contains("[[game.work]]"));
        let mut again = Game::load_text(&root, &map, None).unwrap();
        let left = |g: &Game| g.works().iter().map(|(s, opens)| (*s, opens - g.lens().time())).collect::<Vec<_>>();
        assert_eq!(again.city().works, g.city().works);
        assert!(left(&again).iter().zip(left(&g)).all(|(a, b)| a.0 == b.0 && (a.1 - b.1).abs() < 1e-6));
        assert_eq!(again.lens().meso().graph().link_count(), g.lens().meso().graph().link_count());
        again.set_speed(LENS_MAX_SPEED);
        while !again.works().is_empty() {
            again.frame(0.1);
        }
        assert_eq!(again.city().built.len(), ring.len());
        let bad = map.replacen("opens_in = ", "opens_in = -", 1);
        assert!(Game::load_text(&root, &bad, None).err().unwrap().starts_with("game: works open in -"));
    }

    #[test]
    fn a_map_saved_with_its_settled_flows_splits_on_them_and_one_saved_without_settles_them_again() {
        let root = pack::repo_root().unwrap();
        let g = game();
        let map = g.map().unwrap();
        assert!(map.contains("[[game.settled.flows]]"));
        let trips = |g: &Game, h| g.trips_in(h).0.iter().map(|t| t.rate).collect::<Vec<_>>();
        let again = Game::load_text(&root, &map, None).unwrap();
        assert!((0..24).all(|h| trips(&again, h) == trips(&g, h)));
        let mut table: toml::Table = map.parse().unwrap();
        table["game"]["settled"].as_table_mut().unwrap().remove("flows");
        let old = Game::load_text(&root, &toml::to_string(&table).unwrap(), None).unwrap();
        assert_eq!(old.city().deterrence.as_ref().map(|d| d.flows.len()), g.city().deterrence.as_ref().map(|d| d.flows.len()));
        let h = g.hour;
        let moved: f64 = trips(&old, h).iter().zip(trips(&g, h)).map(|(a, b)| (a - b).abs()).sum();
        assert!(moved < 2.0 * g.macro_.distribution.settled * trips(&g, h).iter().sum::<f64>(), "{moved}");
    }

    #[test]
    fn a_game_saved_with_streets_closed_and_signed_loads_again_closed_and_signed_alike() {
        let root = pack::repo_root().unwrap();
        let mut g = game();
        let map = g.map().unwrap();
        assert!(map.contains("[game.settled]") && !map.contains("[game]"), "nothing of the game's to save but its settled drive");
        let shut = (0..80).map(LinkId).find(|&l| g.set_closed(&[l], true).is_ok()).unwrap();
        assert!(g.city().map().unwrap_err().contains("closed"), "the city alone holds no closures");
        g.set_speed_limit(&SpeedLimitDefaults::load(&root, Some(40.0)).unwrap()).unwrap();
        let homes = g.streets_beside_homes();
        g.set_street_limit(&homes, SpeedLimitDefaults::load(&root, Some(30.0)).unwrap().limit).unwrap();
        let map = g.map().unwrap();
        assert!(map.contains("[game]") && map.contains("km_h = 40.0") && map.contains("[[game.street]]"));
        let again = Game::load_text(&root, &map, None).unwrap();
        assert_eq!(again.city().closed, vec![shut]);
        assert_eq!(again.speed_limit(), g.speed_limit());
        let n = g.lens().meso().graph().link_count();
        assert!((0..n).map(LinkId).all(|l| again.street_limit(l) == g.street_limit(l)));
        assert_eq!(again.defaults().idm.1, g.defaults().idm.1);
        let trips = |g: &Game, h| g.trips_in(h).0.iter().map(|t| (t.origin, t.destination, t.rate)).collect::<Vec<_>>();
        for h in 0..24 {
            assert_eq!(trips(&again, h), trips(&g, h), "hour {h}");
        }
        let bad = map.replace("[game]\n", "[game]\nclosed = [9999]\n").replace(&format!("closed = [{}]\n", shut.0), "");
        assert!(Game::load_text(&root, &bad, None).err().unwrap().contains("no link 9999"));
    }

    #[test]
    fn a_game_saved_with_a_cordon_charged_loads_again_charged_at_the_hour_it_reached() {
        let root = pack::repo_root().unwrap();
        let mut g = game();
        let offices: Vec<(usize, usize)> =
            g.city().demand.blocks.iter().filter(|b| b.land_use == "710").map(|b| (b.column, b.row)).collect();
        g.set_cordon(Cordon { blocks: offices.clone(), charge: 2.0 }).unwrap();
        g.set_speed(LENS_MAX_SPEED);
        while g.time_of_day() < (g.city().demand.starts_at + 1.5) * 3600.0 {
            g.frame(0.1);
        }
        let map = g.map().unwrap();
        assert!(map.contains("[game.cordon]") && map.contains("charge = 2.0"));
        let again = Game::load_text(&root, &map, None).unwrap();
        assert_eq!(again.cordon(), g.cordon());
        assert!((again.time_of_day() - g.time_of_day().rem_euclid(86_400.0)).abs() < 1e-6);
        assert!((0..24).all(|h| again.crossing_in(h) == g.crossing_in(h)));
        assert!(g.crossing_in(8) > 0.0, "vehicles cross in at 8");
        let bad = map.replace("charge = 2.0", "charge = -1.0");
        assert!(Game::load_text(&root, &bad, None).err().unwrap().starts_with("game: a charge of -1"));
    }

    #[test]
    fn a_game_saved_with_its_ledger_open_carries_on_from_what_it_booked() {
        let root = pack::repo_root().unwrap();
        let (b, budget, d) =
            (StreetBuildingDefaults::load(&root).unwrap(), BudgetDefaults::load(&root).unwrap(), LedgerDefaults::load(&root).unwrap());
        let open = |g: &mut Game| {
            let mut l = Ledger::new(g.budget(&budget, 100.0).unwrap(), &b, &d);
            l.borrow(BorrowingDefaults::load(&root).unwrap());
            g.open_ledger(l);
        };
        let mut g = game();
        open(&mut g);
        g.build(&g.city().ring(), &StreetBuildingDefaults { construction: 0.0, ..b }).unwrap();
        g.set_speed(LENS_MAX_SPEED);
        while !g.works().is_empty() || g.time_of_day() < (g.city().demand.starts_at + 1.0) * 3600.0 {
            g.frame(0.1);
        }
        let (l, map) = (g.ledger().unwrap(), g.map().unwrap());
        assert!(l.interest_paid() > 0.0 && l.entries().len() == 1, "the ring is charged and the city borrows");
        assert!(map.contains("[game.ledger]") && map.contains("[[game.ledger.entry]]"));
        let mut again = Game::load_text(&root, &map, None).unwrap();
        assert!(again.ledger().is_none(), "a map opens no ledger");
        open(&mut again);
        let a = again.ledger().unwrap();
        assert_eq!((a.accounts(), a.entries(), a.years(), a.interest_paid()), (l.accounts(), l.entries(), l.years(), l.interest_paid()));
        open(&mut again);
        assert!(again.ledger().unwrap().entries().is_empty(), "only the first ledger opened carries on");
        let bad = map.replace("label = \"building streets\"", "label = \"a gift\"");
        assert_eq!(Game::load_text(&root, &bad, None).err().unwrap(), "game: ledger: the game enters nothing as \"a gift\"");
    }

    #[test]
    fn a_levy_on_building_homes_slows_them_and_the_ledger_takes_it_on_the_dwellings_added() {
        let root = pack::repo_root().unwrap();
        let l = LevyDefaults::load(&root).unwrap();
        assert_eq!((l.cost, l.year), (166349.0, 2025));
        let (b, budget) = (StreetBuildingDefaults::load(&root).unwrap(), BudgetDefaults::load(&root).unwrap());
        let macro_ = MacroDefaults::load(&root).unwrap();
        let free = DevelopmentDefaults::load(&root).unwrap();
        assert_eq!(free.levy, 0.0);
        let dwellings = |g: &Game| g.city().demand.blocks.iter().filter_map(|b| b.dwellings).sum::<f64>();
        let round = |d: &DevelopmentDefaults| {
            let mut g = game();
            g.open_ledger(Ledger::new(g.budget(&budget, 100.0).unwrap(), &b, &LedgerDefaults::load(&root).unwrap()));
            let before = dwellings(&g);
            let grown = g.develop(d, &l, None, &macro_, None).unwrap();
            (dwellings(&g) - before, grown, g)
        };
        let (added, grown, g) = round(&free);
        assert!(added > 0.0 && grown.iter().any(|g| g.living));
        assert!(g.ledger().unwrap().entries().is_empty(), "no levy, nothing taken");
        let levied = DevelopmentDefaults { levy: 0.05, ..free.clone() };
        let a_dwelling = levied.levy_a_dwelling(&l);
        assert!((a_dwelling - 0.05 * 166349.0).abs() < 1e-6);
        let values = free.values(game().city()).unwrap();
        for v in &values {
            let (homes, work) = (free.residuals(v), levied.residuals(v));
            assert_eq!(homes.1, work.1, "work is not levied");
            if let (Some(a), Some(b)) = (homes.0, work.0) {
                assert!(b < a);
            }
        }
        let (added, _, g) = round(&levied);
        let e = &g.ledger().unwrap().entries()[0];
        assert_eq!((e.label, e.year), ("development levy", 2025));
        assert!((e.amount - added * a_dwelling).abs() < 1e-6 && added > 0.0);
        let (added, grown, g) = round(&DevelopmentDefaults { levy: 1.0, ..free });
        assert!(added == 0.0 && !grown.iter().any(|g| g.living), "a levy as large as the cost stops homes");
        assert!(g.ledger().unwrap().entries().is_empty());
    }

    #[test]
    fn a_ring_takes_lanes_while_it_is_built_then_opens_on_the_clock_and_carries_traffic() {
        let root = pack::repo_root().unwrap();
        let b = StreetBuildingDefaults::load(&root).unwrap();
        assert_eq!((b.construction, b.year), (24.0 * 3600.0, 2021));
        // FDOT's U01, $4,285,161.73 a mile of two lanes.
        assert!((b.per_lane_metre * 1609.344 * 2.0 / 4285161.73 - 1.0).abs() < 1e-12, "{}", b.per_lane_metre);
        let mut g = game();
        g.set_speed(LENS_MAX_SPEED);
        run(&mut g, 60.0);
        let founded = g.vehicles_a_day();
        let lanes = |g: &Game| (0..80).map(|l| g.lens().micro().graph().link(LinkId(l)).lanes.len()).sum::<usize>();
        let before = lanes(&g);
        let ring = g.city().ring();
        g.build(&ring, &StreetBuildingDefaults { construction: 60.0, ..b }).unwrap();
        // The clock runs on from where it was; each gate's street loses a lane each way at both
        // ends while the works last.
        assert!((g.lens().time() - 60.0).abs() < 1e-9 && g.speed() == LENS_MAX_SPEED);
        assert_eq!(g.lens().meso().graph().link_count(), 80);
        assert_eq!(before - lanes(&g), 32);
        assert_eq!(g.works().len(), 32);
        assert!(g.build(&ring[..1], &b).is_err(), "built twice");
        run(&mut g, 150.0);
        assert!(g.works().is_empty());
        assert_eq!(g.lens().meso().graph().link_count(), 152);
        assert_eq!(g.city().built.len(), 32);
        let on_ring: f64 = g.vehicles_a_day()[112..].iter().map(|(c, h)| c + h).sum();
        assert!(on_ring > 1000.0, "{on_ring:.0} vehicles a day on the ring");
        run(&mut g, 300.0);
        assert!(g.lens().exited() > 50.0, "{:.1} left since the ring opened", g.lens().exited());
        let cost = g.build_cost(&ring, &b);
        assert!((cost / (g.city().lane_metres(&ring) * b.per_lane_metre) - 1.0).abs() < 1e-12);
        // Taken down again, the city carries what it was founded to, near enough: its settle
        // starts from the ring's drive and flows, and stops within its tolerance of where the
        // founding's did.
        g.demolish(&ring).unwrap();
        assert_eq!(g.lens().meso().graph().link_count(), 80);
        for (a, b) in g.vehicles_a_day().iter().zip(&founded) {
            assert!((a.0 + a.1 - b.0 - b.1).abs() <= 5e-3 * (b.0 + b.1).max(1.0), "{a:?} against {b:?}");
        }
    }

    #[test]
    fn a_street_across_a_block_opens_its_halves_trips_onto_it_and_demolished_makes_it_whole() {
        let root = pack::repo_root().unwrap();
        let b = StreetBuildingDefaults::load(&root).unwrap();
        let mut g = game();
        g.set_speed(LENS_MAX_SPEED);
        let cut = [Segment::new([2, 1], [2, 2]).unwrap(), Segment::new([2, 2], [2, 3]).unwrap()];
        g.build(&cut, &StreetBuildingDefaults { construction: 60.0, ..b }).unwrap();
        let homes =
            |g: &Game| g.city().demand.blocks.iter().filter(|b| (b.column, b.row) == (1, 1)).filter_map(|b| b.dwellings).sum::<f64>();
        assert_eq!(homes(&g), 240.0, "the block stands until the street opens");
        run(&mut g, 120.0);
        assert!(g.works().is_empty());
        assert!((homes(&g) - 240.0 * (1.0 - g.city().strip())).abs() < 1e-9);
        // The new street's two links, last laid, carry trips that start and end on them.
        let n = g.lens().meso().graph().link_count();
        assert_eq!(n, 86);
        let ends = g.trip_ends();
        assert!(ends[n - 2] > 0.0 && ends[n - 1] > 0.0, "{:?}", &ends[n - 2..]);
        let day = g.vehicles_a_day();
        assert!(day[n - 2..].iter().all(|(c, h)| c + h > 0.0));
        let n_ = NoiseExposureDefaults::load(&root).unwrap();
        let lden = g.block_lden(&n_);
        assert_eq!(lden.iter().find(|l| (l.column, l.row) == (1, 1)).unwrap().sides.len(), 8);
        g.demolish(&cut).unwrap();
        assert_eq!(g.lens().meso().graph().link_count(), 80);
        assert!(g.city().demand.blocks.iter().all(|b| b.part == Part::Whole));
        assert!((homes(&g) - 240.0 * (1.0 - g.city().strip())).abs() < 1e-9, "the strip is not rebuilt");
    }

    #[test]
    fn streets_by_points_queued_behind_one_another_all_open_and_a_lattice_point_s_control_lays_the_junction_one_makes() {
        let root = pack::repo_root().unwrap();
        let b = StreetBuildingDefaults { construction: 0.0, ..StreetBuildingDefaults::load(&root).unwrap() };
        let mut g = game();
        let (xs, ys) = g.city().lattice();
        let point = |p: [usize; 2]| [xs[p[0]], ys[p[1]]];
        let hub = point([4, 1]);
        let spoke = |p: [usize; 2]| Street { points: vec![hub, point(p)], bends: Vec::new() };
        g.build_street(&spoke([4, 3]), &b).unwrap();
        // The T it makes on the lattice's point runs signals, as the grid's junctions do, and a
        // second street there would leave the legs unpaired; given way, both the next two are
        // built in a row, and both open.
        assert_eq!(g.city().control_at(hub), Control::Signals);
        assert!(g.build_street(&spoke([5, 2]), &b).unwrap_err().contains("do not pair up across it"));
        g.set_control([4, 1], Control::GiveWay).unwrap();
        g.set_speed(1.0);
        while !g.street_works().is_empty() {
            g.frame(0.01);
        }
        assert_eq!(g.city().control_at(hub), Control::GiveWay);
        assert!(g.lens().meso().graph().junction_count() > 0);
        g.build_street(&spoke([5, 2]), &b).unwrap();
        g.build_street(&spoke([3, 2]), &b).unwrap();
        assert_eq!((g.street_works().len(), g.city().street_works.len()), (2, 2));
        while !g.street_works().is_empty() {
            g.frame(0.01);
        }
        assert_eq!((g.city().streets.len(), g.city().street_works.len()), (3, 0));
        let legs: Vec<f64> = g.city().legs_at(hub).unwrap().iter().map(|b| b.to_degrees().round()).collect();
        assert_eq!(legs, vec![0.0, 45.0, 90.0, 135.0, 180.0]);
        assert!(g.set_control([4, 1], Control::Signals).unwrap_err().contains("with 5 legs"));
        assert!(!g.city().yields_at(hub).is_empty());
    }

    #[test]
    fn a_street_built_by_points_across_a_block_s_middle_cuts_it_as_the_lattice_s_does_and_is_saved() {
        let root = pack::repo_root().unwrap();
        let b = StreetBuildingDefaults { construction: 0.0, ..StreetBuildingDefaults::load(&root).unwrap() };
        assert_eq!(b.least_spacing, 40.0);
        let finish = |g: &mut Game| {
            g.set_speed(1.0);
            while !g.works().is_empty() || !g.street_works().is_empty() {
                g.frame(0.01);
            }
        };
        let mut lattice = game();
        let cut = [Segment::new([2, 1], [2, 2]).unwrap(), Segment::new([2, 2], [2, 3]).unwrap()];
        lattice.build(&cut, &b).unwrap();
        finish(&mut lattice);
        let mut free = game();
        let lattice_points = free.city().lattice();
        let point = |p: [usize; 2]| [lattice_points.0[p[0]], lattice_points.1[p[1]]];
        let middle = Street { points: vec![point([2, 1]), point([2, 3])], bends: Vec::new() };
        assert_eq!(middle.length(), 120.0);
        assert_eq!(free.street_cost(&middle, &b), lattice.build_cost(&cut, &b));
        free.build_street(&middle, &b).unwrap();
        assert_eq!(free.street_works().len(), 1);
        finish(&mut free);
        assert_eq!((free.city().streets.clone(), free.city().cut(1, 1)), (vec![middle.clone()], Some(vec![Part::West, Part::East])));
        let blocks = |g: &Game| {
            let mut b: Vec<(usize, usize, Part, f64)> =
                g.city().demand.blocks.iter().map(|b| (b.column, b.row, b.part, b.dwellings.unwrap_or(0.0))).collect();
            b.sort_by(|a, b| a.partial_cmp(b).unwrap());
            b
        };
        for (a, b) in blocks(&free).iter().zip(blocks(&lattice)) {
            assert!((a.0, a.1, a.2) == (b.0, b.1, b.2) && (a.3 - b.3).abs() < 1e-9, "{a:?} against {b:?}");
        }
        assert_eq!(free.lens().meso().graph().link_count(), lattice.lens().meso().graph().link_count());
        let day = |g: &Game| g.vehicles_a_day().iter().map(|(c, h)| c + h).sum::<f64>();
        assert!((day(&free) - day(&lattice)).abs() < 1e-6 * day(&lattice), "{} against {}", day(&free), day(&lattice));
        assert_eq!(free.city().control_at(point([2, 1])), Control::Signals);

        // What is refused: too few points, a point outside, a slant, a loose end, a street along
        // another, junctions too near, and a control at a lattice point or nowhere.
        let street = |points: &[[f64; 2]]| Street { points: points.to_vec(), bends: Vec::new() };
        let refused = |g: &mut Game, s: &Street| g.build_street(s, &b).unwrap_err();
        assert_eq!(refused(&mut free, &street(&[point([2, 1])])), "a street runs between at least two points");
        assert_eq!(
            refused(&mut free, &street(&[[-1.0, 200.0], [260.0, 200.0]])),
            "the street would reach [-1.0, 200.0], which is not within the city"
        );
        assert_eq!(
            refused(&mut free, &street(&[[320.0, 200.0], [380.0, 320.0]])),
            "the street would meet another at [320.0, 200.0] at 27°, shallower than the least 45° between streets"
        );
        assert_eq!(
            refused(&mut free, &street(&[[200.0, 260.0], [100.0, 260.0]])),
            "the street would end at [100.0, 260.0] outside the blocks"
        );
        assert_eq!(refused(&mut free, &street(&[point([2, 1]), point([2, 2])])), "the street would lie along another");
        assert_eq!(
            refused(&mut free, &street(&[[330.0, 200.0], [330.0, 320.0]])),
            "the street would make junctions 10 m apart, nearer than the least 40 m between them"
        );
        assert!(free.set_control_at(point([2, 1]), Control::GiveWay).unwrap_err().contains("the lattice's point [2, 1]"));
        assert_eq!(free.demolish_street(&street(&[[368.0, 200.0], [368.0, 320.0]])), Err("no street is built along those points".into()));

        // A second street across the next block, off the lattice: its parts are named by their
        // centres, its junctions take the control chosen, and the map saved holds them both.
        let off = street(&[[368.0, 200.0], [368.0, 320.0]]);
        free.build_street(&off, &b).unwrap();
        finish(&mut free);
        let parts = free.city().cut(2, 1).unwrap();
        assert!(parts.len() == 2 && parts.iter().all(|p| matches!(p, Part::At(_))), "{parts:?}");
        assert_eq!(free.city().control_at([368.0, 200.0]), Control::Signals);
        free.set_control_at([368.0, 200.0], Control::GiveWay).unwrap();
        assert_eq!(free.city().control_at([368.0, 200.0]), Control::GiveWay);
        let map = free.map().unwrap();
        assert!(map.contains("[[street]]") && map.contains("[[junction]]"), "{map}");
        let again = Game::load_text(&root, &map, None).unwrap();
        assert_eq!((&again.city().streets, &again.city().junctions), (&free.city().streets, &free.city().junctions));
        assert_eq!(again.lens().meso().graph().link_count(), free.lens().meso().graph().link_count());
        assert_eq!(blocks(&again), blocks(&free));

        // Works by points are saved as works and start again on loading; demolished, a block is
        // whole again.
        let mut g = game();
        g.build_street(&middle, &StreetBuildingDefaults { construction: 600.0, ..b }).unwrap();
        let map = g.map().unwrap();
        assert!(map.contains("[[game.work]]") && map.contains("points = [[260.0, 200.0], [260.0, 320.0]]"), "{map}");
        let again = Game::load_text(&root, &map, None).unwrap();
        assert_eq!(again.street_works().len(), 1);
        assert_eq!(again.city().street_works, vec![middle.clone()]);
        free.demolish_street(&off).unwrap();
        free.demolish_street(&middle).unwrap();
        assert!(free.city().streets.is_empty() && free.city().cut(1, 1).is_none() && free.city().cut(2, 1).is_none());
        assert_eq!(free.lens().meso().graph().link_count(), 80);
    }

    #[test]
    fn a_cul_de_sac_s_head_is_a_bend_where_a_street_turns_back_on_itself_at_the_head_radius() {
        let root = pack::repo_root().unwrap();
        let b = StreetBuildingDefaults { construction: 0.0, ..StreetBuildingDefaults::load(&root).unwrap() };
        let mut g = game();
        let BendDefaults { speed, head_radius, .. } = g.defaults().bend.clone();
        assert_eq!(head_radius, 6.0);
        let (xs, ys) = g.city().lattice();
        // Up from the first row's street into the middle of the south-west block.
        let spur = Street { points: vec![[xs[2], ys[1]], [xs[2], ys[2]]], bends: Vec::new() };
        let (links, junctions) = (g.lens().meso().graph().link_count(), g.lens().meso().graph().junction_count());
        g.build_street(&spur, &b).unwrap();
        g.set_speed(1.0);
        while !g.street_works().is_empty() {
            g.frame(0.01);
        }
        let graph = g.lens().meso().graph();
        assert_eq!((graph.link_count(), graph.junction_count()), (links + 4, junctions + 2));
        let head = (0..graph.junction_count()).map(JunctionId).find(|&j| graph.junction(j).position == [xs[2], ys[2]]).unwrap();
        let bends = g.city().bends();
        assert_eq!(bends[head.0], Some(city::Bend { radius: None, deflection: std::f64::consts::PI, head: true }));
        assert_eq!(bends.iter().flatten().count(), 1);
        // The street's last piece, out and back, is capped at the relation at the head's radius,
        // about 17 km/h, and no other link is; its lanes in run on into its lanes out.
        let cap = speed.at(head_radius);
        assert!((cap * 3.6 - 16.6).abs() < 0.1, "{}", cap * 3.6);
        let spur_links: Vec<LinkId> =
            (0..graph.link_count()).map(LinkId).filter(|&l| graph.link(l).from == head || graph.link(l).to == head).collect();
        assert_eq!(spur_links.len(), 2);
        for l in (0..graph.link_count()).map(LinkId) {
            assert_eq!(g.link_cap(l), spur_links.contains(&l).then_some(cap), "link {}", l.0);
        }
        let into = spur_links.iter().find(|&&l| graph.link(l).to == head).unwrap();
        let out = spur_links.iter().find(|&&l| graph.link(l).from == head).unwrap();
        for &lane in &graph.link(*into).lanes {
            let next = graph.successors(lane);
            assert!(!next.is_empty() && next.iter().all(|n| graph.link(*out).lanes.contains(n)), "lane {} goes to {next:?}", lane.0);
        }
        // The mouth, a T, is one intersection more; the head is none.
        assert_eq!(g.city().design_measures(400.0, 3).intersections, game().city().design_measures(400.0, 3).intersections + 1);
    }

    #[test]
    fn a_bend_in_a_street_by_points_caps_the_pieces_either_side_at_the_pack_s_relation() {
        let root = pack::repo_root().unwrap();
        let b = StreetBuildingDefaults { construction: 0.0, ..StreetBuildingDefaults::load(&root).unwrap() };
        let finish = |g: &mut Game| {
            g.set_speed(1.0);
            while !g.street_works().is_empty() {
                g.frame(0.01);
            }
        };
        let mut g = game();
        let BendDefaults { set, speed, radius, head_radius } = g.defaults().bend.clone();
        assert_eq!((set.as_str(), radius, head_radius), ("cross-slope-e-minus-0-02", 30.0, 6.0));
        // The relation in SI: 3.4614 mph at 1 ft, to the 0.3673, so 18.8 mph at 100 ft.
        assert!((speed.at(100.0 * 0.3048) - 3.4614 * 100f64.powf(0.3673) * 0.44704).abs() < 1e-9);
        let (xs, ys) = g.city().lattice();
        let bent = Street { points: vec![[xs[2], ys[1]], [xs[2] + 30.0, ys[2]], [xs[2], ys[3]]], bends: Vec::new() };
        g.build_street(&bent, &b).unwrap();
        finish(&mut g);
        let junction_at = |g: &Game, p: [f64; 2]| {
            let graph = g.lens().meso().graph();
            (0..graph.junction_count()).map(JunctionId).find(|&j| graph.junction(j).position == p).unwrap()
        };
        let bend = junction_at(&g, [xs[2] + 30.0, ys[2]]);
        let bends = g.city().bends();
        let turned = bends[bend.0].unwrap();
        assert!((turned.deflection.to_degrees() - 53.13).abs() < 0.01 && turned.radius.is_none(), "{turned:?}");
        assert_eq!(bends.iter().flatten().count(), 1);
        // The pieces either side, both ways, are capped at the relation's speed at the default
        // radius, about 30 km/h, on both tiers; no other link is.
        let cap = speed.at(radius);
        assert!((cap * 3.6 - 30.1).abs() < 0.1, "{}", cap * 3.6);
        let capped = |g: &Game| -> Vec<LinkId> {
            let graph = g.lens().meso().graph();
            (0..graph.link_count()).map(LinkId).filter(|&l| g.link_cap(l).is_some()).collect()
        };
        let n = g.lens().meso().graph().link_count();
        for l in (0..n).map(LinkId) {
            let link = g.lens().meso().graph().link(l);
            let at_bend = link.from == bend || link.to == bend;
            assert_eq!(g.link_cap(l), at_bend.then_some(cap), "link {}", l.0);
            let free = g.lens().meso().link_flow_density(l).free_speed();
            assert_eq!(free == cap, at_bend, "link {} runs {free} m/s free", l.0);
        }
        assert_eq!(capped(&g).len(), 4);
        g.set_speed(LENS_MAX_SPEED);
        run(&mut g, 300.0);
        let on_bend: Vec<f64> = g
            .lens()
            .micro()
            .vehicles()
            .iter()
            .filter(|v| capped(&g).contains(&g.lens().micro().graph().lane(v.lane).link))
            .map(|v| v.driver().v0)
            .collect();
        assert!(!on_bend.is_empty() && on_bend.iter().all(|&v0| v0 == cap), "{on_bend:?}");

        // A radius given is taken instead, and saved with the street.
        g.demolish_street(&bent).unwrap();
        finish(&mut g);
        let tight = Street { bends: vec![15.0], ..bent.clone() };
        g.build_street(&tight, &b).unwrap();
        finish(&mut g);
        let bend = junction_at(&g, [xs[2] + 30.0, ys[2]]);
        assert_eq!(g.city().bends()[bend.0].unwrap().radius, Some(15.0));
        let tighter = capped(&g);
        assert!(tighter.len() == 4 && tighter.iter().all(|&l| g.link_cap(l) == Some(speed.at(15.0))));
        let map = g.map().unwrap();
        assert!(map.contains("bends = [15.0]"), "{map}");
        let again = Game::load_text(&root, &map, None).unwrap();
        assert_eq!(again.city().streets, vec![tight.clone()]);
        assert_eq!(capped(&again), tighter);
        g.build_street(&tight, &StreetBuildingDefaults { construction: 600.0, ..b }).unwrap_err();
        g.demolish_street(&tight).unwrap();
        finish(&mut g);
        g.build_street(&tight, &StreetBuildingDefaults { construction: 600.0, ..b }).unwrap();
        let again = Game::load_text(&root, &g.map().unwrap(), None).unwrap();
        assert_eq!(again.city().street_works, vec![tight.clone()]);

        // A point between the ends the street goes straight through is no bend.
        let mut g = game();
        let straight = Street { points: vec![[xs[2], ys[1]], [xs[2], ys[2]], [xs[2], ys[3]]], bends: Vec::new() };
        g.build_street(&straight, &b).unwrap();
        finish(&mut g);
        assert!(g.city().bends().iter().all(Option::is_none) && capped(&g).is_empty());

        // What is refused: a radius for each point between the ends, each above 0, and the arcs
        // fitting along the stretches.
        let refused = |g: &mut Game, s: Street| g.build_street(&s, &b).unwrap_err();
        assert_eq!(refused(&mut g, Street { bends: vec![30.0, 30.0], ..bent.clone() }), "a street through 3 points has 1 bends, not 2");
        assert_eq!(refused(&mut g, Street { bends: vec![0.0], ..bent.clone() }), "a bend's radius is more than 0 m, not 0");
        assert_eq!(
            refused(&mut g, Street { bends: vec![200.0], ..bent.clone() }),
            "the bends either side of the stretch from [260.0, 200.0] to [290.0, 260.0] need 100 m of it, and it runs 67 m"
        );
    }

    #[test]
    fn streets_open_on_their_time_laid_off_the_frame_or_again_if_the_game_changed_meanwhile() {
        let root = pack::repo_root().unwrap();
        let b = StreetBuildingDefaults { construction: LAY_LEAD + 120.0, ..StreetBuildingDefaults::load(&root).unwrap() };
        let limit = SpeedLimitDefaults::load(&root, Some(30.0)).unwrap().limit;
        for change in [false, true] {
            let mut g = game();
            g.set_speed(LENS_MAX_SPEED);
            run(&mut g, 60.0);
            let ring = g.city().ring();
            g.build(&ring, &b).unwrap();
            let due = 60.0 + b.construction;
            run(&mut g, due - LAY_LEAD - 1.0);
            assert!(g.opening.is_none(), "laid before its lead");
            run(&mut g, due - LAY_LEAD + 1.0);
            let edits = g.opening.as_ref().map(|o| o.edits);
            assert_eq!(edits, Some(g.edits), "laid at its lead");
            let homes = g.streets_beside_homes();
            if change {
                g.set_street_limit(&homes, limit).unwrap();
            }
            run(&mut g, due - 1.0);
            assert_eq!((g.works().len(), g.lens().meso().graph().link_count()), (32, 80));
            run(&mut g, due + 1.0);
            assert!(g.works().is_empty() && g.opening.is_none());
            assert_eq!((g.city().built.len(), g.lens().meso().graph().link_count()), (32, 152));
            assert!(homes.iter().all(|&l| g.street_limit(l) == if change { limit } else { None }));
            let on_ring: f64 = g.vehicles_a_day()[112..].iter().map(|(c, h)| c + h).sum();
            assert!(on_ring > 1000.0, "{on_ring:.0} vehicles a day on the ring");
        }
    }

    #[test]
    fn a_change_laid_off_the_frame_is_taken_on_once_laid_or_laid_again_if_the_game_changed() {
        let root = pack::repo_root().unwrap();
        let b = StreetBuildingDefaults::load(&root).unwrap();
        let limit = SpeedLimitDefaults::load(&root, Some(30.0)).unwrap().limit;
        for change in [false, true] {
            let mut g = game();
            g.set_laying_off_frame(true);
            g.set_speed(LENS_MAX_SPEED);
            run(&mut g, 30.0);
            let ring = g.city().ring();
            g.build(&ring, &b).unwrap();
            assert!(g.is_laying() && g.works().is_empty() && g.city().works.is_empty());
            assert_eq!(g.build(&ring, &b), Err("the city is still being laid".into()));
            let homes = g.streets_beside_homes();
            if change {
                g.set_street_limit(&homes, limit).unwrap();
            }
            while g.is_laying() {
                g.frame(1.0 / 60.0);
                conserved(&g);
            }
            assert!(g.take_refusal().is_none());
            assert_eq!((g.works().len(), g.city().works.len()), (32, 32));
            let opens = g.works()[0].1;
            assert!(opens >= 30.0 + b.construction && opens < g.lens().time() + b.construction + 1e-9);
            assert!(homes.iter().all(|&l| g.street_limit(l) == if change { limit } else { None }));
            g.demolish(&ring).unwrap();
            while g.is_laying() {
                g.frame(1.0 / 60.0);
            }
            assert!(g.works().is_empty() && g.city().works.is_empty());
        }
    }

    #[test]
    fn a_laying_forecasts_the_city_with_streets_open_and_refuses_what_the_city_refuses() {
        let g = game();
        let ring = g.city().ring();
        let now = g.laying(&[]).unwrap().join().unwrap();
        for (a, b) in now.vehicles_a_day().iter().zip(&g.vehicles_a_day()) {
            assert!((a.0 + a.1 - b.0 - b.1).abs() <= 1e-3 * (b.0 + b.1).max(1.0), "{a:?} against {b:?}");
        }
        let then = g.laying(&ring).unwrap().join().unwrap();
        assert_eq!((then.lens().meso().graph().link_count(), then.city().built.len()), (152, 32));
        assert_eq!(g.lens().meso().graph().link_count(), 80, "the game laid nothing");
        assert!(g.laying(&[ring[0], ring[0]]).is_err(), "built twice");
    }

    #[test]
    fn walkers_run_the_1995_set_from_the_pack() {
        let d = PedestrianDefaults::load(&pack::repo_root().unwrap()).unwrap();
        let (set, p) = d.social_force;
        assert_eq!(set, "1995-simulation");
        assert_eq!((p.tau, p.sigma, p.r, p.c, p.vmax_ratio), (0.5, 0.3, 0.2, 0.5, 1.3));
        assert_eq!((p.v0_repulsion, p.u0, p.ellipse_step), (2.1, 10.0, 2.0));
        assert!((p.sight_angle - 200f64.to_radians()).abs() < 1e-12);
        assert_eq!((d.desired_speed.mean, d.desired_speed.sd), (1.34, 0.26));
    }

    #[test]
    fn micro_s_vehicles_let_in_by_the_gameplay_default() {
        assert!(MicroDefaults::load(&pack::repo_root().unwrap()).unwrap().let_in);
    }

    #[test]
    fn micro_s_vehicles_fall_in_by_the_gameplay_default() {
        assert!(MicroDefaults::load(&pack::repo_root().unwrap()).unwrap().fall_in);
    }

    #[test]
    fn micro_s_turners_give_way_at_b_safe_by_the_gameplay_default() {
        assert!(MicroDefaults::load(&pack::repo_root().unwrap()).unwrap().give_way_at_b_safe);
    }

    #[test]
    fn vehicle_trips_become_person_trips_at_nchrp_758_s_baseline_with_no_one_off_the_road() {
        let p = PersonTripDefaults::load(&pack::repo_root().unwrap()).unwrap();
        assert_eq!(p.baseline, ModeShares { occupancy: 1.035, transit: 0.0, walk_bike: 0.0 });
        assert_eq!(p.occupancy_3plus, 3.5);
        assert!((sim_core::trips::person_trips(1000.0, p.baseline) - 1035.0).abs() < 1e-9);
        // The pick must lie within the range the pack holds.
        let lua = pack::load(&pack::repo_root().unwrap().join("packs/land-use-activity.json")).unwrap();
        assert!(binding::person_trip_baseline(&lua, 1.02).is_ok() && binding::person_trip_baseline(&lua, 1.05).is_ok());
        assert!(binding::person_trip_baseline(&lua, 1.1).is_err());
    }

    #[test]
    fn workers_choose_by_model_26w_with_the_bike_income_term_from_its_node() {
        let (set, m) = ModeChoiceDefaults::load(&pack::repo_root().unwrap()).unwrap().work;
        assert_eq!(set, "table-9-3-model-26w");
        assert_eq!((m.motorized_theta, m.shared_ride_theta), (0.725, 0.242));
        assert_eq!(m.constant, [0.0, -1.23, -1.62, -0.401, -1.38, 0.337]);
        assert_eq!(m.vehicles_per_worker, [0.0, -0.224, -0.224, -0.7, -0.742, -0.774]);
        // Table 9-3's units, per minute and per thousand 1990 dollars, in SI.
        assert!((m.time_motorized * 60.0 + 0.0149).abs() < 1e-15);
        let per_thousand = m.income.map(|x| x * 1000.0);
        let want = [0.0, 0.0, 0.0, -0.004, -0.0097, -0.0068];
        assert!(per_thousand.iter().zip(want).all(|(a, b)| (a - b).abs() < 1e-15), "{per_thousand:?}");
        m.tree().unwrap();
    }

    #[test]
    fn non_exhaust_pm25_takes_each_trip_s_mean_speed_at_tier_2() {
        let (set, pm) = EnvironmentDefaults::load(&pack::repo_root().unwrap()).unwrap().pm25;
        let NonExhaustPm25::Tier2 { tyre, brake, .. } = pm else { panic!("set {set} is not Tier 2") };
        // The source term's own figures for a medium car, in g a vehicle-kilometre: 0.0045 and
        // 0.0048 at a correction of 1, about 0.0062 and 0.0080 below 40 km/h.
        let gkm = |w: &SpeedCorrected, c: f64| w.factor * c * 1e6;
        let near = |g: f64, want: f64| (g - want).abs() < 1e-4;
        assert!(near(gkm(&tyre, 1.0), 0.0045) && near(gkm(&brake, 1.0), 0.0048));
        assert!(near(gkm(&tyre, tyre.slow), 0.0062) && near(gkm(&brake, brake.slow), 0.0080));
        let mut g = game();
        g.set_speed(LENS_MAX_SPEED);
        run(&mut g, 300.0);
        let micro = g.lens().micro();
        let t = g.lens().time();
        let legs: Vec<Leg> = micro.log().legs.iter().copied().chain(micro.vehicles().iter().map(|v| v.leg_at(t))).collect();
        let metres: f64 = g.link_metres().iter().sum();
        assert!((legs.iter().map(|l| l.metres).sum::<f64>() - metres).abs() < 1e-6 * metres);
        let slow = legs.iter().filter(|l| l.mean_speed() < 40.0 / 3.6).map(|l| l.metres).sum::<f64>() / metres;
        let total = g.pm25(&pm);
        let at = |kmh: f64| pm.emitted(metres, kmh / 3.6);
        // Most of the city's metres are on trips slower than 40 km/h, which emit at the slow
        // corrections; the rest emit less.
        assert!(slow > 0.5, "{:.0}% of metres below 40 km/h", 100.0 * slow);
        assert!(total <= at(0.0) + 1e-15 && total >= slow * at(0.0) + (1.0 - slow) * at(200.0), "{:.3} g", total * 1e3);
    }

    #[test]
    fn each_link_s_pm25_follows_its_metres_and_the_links_sum_to_the_city_s() {
        let (_, pm) = EnvironmentDefaults::load(&pack::repo_root().unwrap()).unwrap().pm25;
        let mut g = game();
        g.set_speed(LENS_MAX_SPEED);
        g.set_view(middle(&g));
        run(&mut g, 300.0);
        let (links, metres) = (g.link_pm25(&pm), g.link_metres());
        let total = g.pm25(&pm);
        assert!(total > 0.0 && (links.iter().sum::<f64>() - total).abs() < 1e-9 * total);
        assert!(links.iter().zip(&metres).all(|(&kg, &m)| (kg > 0.0) == (m > 0.0)));
        assert!(links.iter().zip(&metres).filter(|(_, &m)| m > 0.0).count() > 1);
    }

    #[test]
    fn a_limit_slows_the_cars_and_every_curve_built_from_them_and_quietens_the_facades() {
        let root = pack::repo_root().unwrap();
        let n = NoiseExposureDefaults::load(&root).unwrap();
        let (free, limited) = (Game::load(&root).unwrap(), Game::load_under(&root, Some(50.0)).unwrap());
        let (v, w) = (free.defaults.idm.1.v0, limited.defaults.idm.1.v0);
        assert!((w - (v - 0.4 * (v - 50.0 / 3.6))).abs() < 1e-12, "{v} to {w}");
        assert!((limited.network.flow_density().free_speed() - w).abs() < 1e-9);
        let heavy = |g: &Game| g.fleet.as_ref().map(|(p, _)| p.v0).unwrap();
        assert!(heavy(&free) < 50.0 / 3.6 && heavy(&limited) == heavy(&free));
        let (loud, quiet) = (free.block_lden(&n), limited.block_lden(&n));
        assert!(loud.iter().zip(&quiet).all(|(a, b)| b.db.unwrap() < a.db.unwrap()));
        assert!(Game::load_under(&root, Some(-5.0)).is_err());
    }

    #[test]
    fn a_limit_signed_as_the_game_runs_drives_as_one_loaded_with_it_and_lifts_again() {
        let root = pack::repo_root().unwrap();
        let n = NoiseExposureDefaults::load(&root).unwrap();
        let (mut g, loaded) = (game(), Game::load_under(&root, Some(40.0)).unwrap());
        let free = (g.defaults.idm.1, g.heavy().unwrap(), g.block_lden(&n));
        run(&mut g, 60.0);
        g.set_speed_limit(&SpeedLimitDefaults::load(&root, Some(40.0)).unwrap()).unwrap();
        assert_eq!((g.defaults.idm.1, g.heavy(), g.speed_limit()), (loaded.defaults.idm.1, loaded.heavy(), loaded.speed_limit()));
        assert_eq!(g.lens.meso().flow_density(), loaded.lens.meso().flow_density());
        assert!(g.lens.micro().vehicles().iter().all(|v| v.heavy() || *v.driver() == g.defaults.idm.1));
        run(&mut g, 120.0);
        // Each settles its drive from where it stood, to within the feedback's share of the trips
        // and not to one figure, so here and once lifted the levels agree to a hundredth of a dB.
        let (signed, at_load) = (g.block_lden(&n), loaded.block_lden(&n));
        assert!(signed.iter().zip(&at_load).all(|(a, b)| (a.db.unwrap() - b.db.unwrap()).abs() < 0.01));
        let (macro_, fleet) =
            (MacroDefaults::load(&root).unwrap(), FleetDefaults::load(&root, &MicroDefaults::load(&root).unwrap()).unwrap());
        g.set_demand(g.city.demand.clone(), &macro_, Some(&fleet)).unwrap();
        assert_eq!(g.heavy(), loaded.heavy());
        g.set_speed_limit(&SpeedLimitDefaults::load(&root, None).unwrap()).unwrap();
        assert_eq!((g.defaults.idm.1, g.heavy().unwrap(), g.speed_limit()), (free.0, free.1, None));
        assert!(g.block_lden(&n).iter().zip(&free.2).all(|(a, b)| (a.db.unwrap() - b.db.unwrap()).abs() < 0.01));
    }

    #[test]
    fn streets_signed_beside_homes_slow_alone_quieten_the_homes_and_lift_again() {
        let root = pack::repo_root().unwrap();
        let n = NoiseExposureDefaults::load(&root).unwrap();
        let mut g = game();
        let homes = g.streets_beside_homes();
        let links = g.lens.meso().graph().link_count();
        assert!(!homes.is_empty() && homes.len() < links, "{} of {links}", homes.len());
        let other = (0..links).map(LinkId).find(|l| !homes.contains(l)).unwrap();
        let heard = |g: &Game| {
            g.block_lden(&n)
                .iter()
                .map(|l| {
                    let on: f64 =
                        g.city.demand.blocks.iter().filter(|b| (b.column, b.row) == (l.column, l.row)).filter_map(|b| b.dwellings).sum();
                    on * l.db.unwrap_or(0.0)
                })
                .sum::<f64>()
        };
        let free = (g.lens.micro().link_idm(homes[0]), g.lens.meso().flow_density().clone(), heard(&g));
        run(&mut g, 60.0);
        let limit = SpeedLimitDefaults::load(&root, Some(30.0)).unwrap().limit;
        g.set_street_limit(&homes, limit).unwrap();
        assert_eq!(g.street_limit(homes[0]), limit);
        assert_eq!((g.street_limit(other), g.speed_limit()), (None, None));
        assert!(g.lens.micro().link_idm(homes[0]).v0 < free.0.v0);
        assert_eq!(g.lens.micro().link_idm(other), free.0);
        assert!(g.lens.meso().link_flow_density(homes[0]).free_speed() < free.1.free_speed());
        assert_eq!(g.lens.meso().link_flow_density(other), &free.1);
        assert!(heard(&g) < free.2);
        run(&mut g, 120.0);
        let signed = (g.lens.micro().link_idm(homes[0]), heard(&g));
        assert!(g.set_street_limit(&homes, Some(SpeedLimit { limit: 0.0, share: -3.0 })).is_err());
        assert_eq!((g.street_limit(homes[0]), g.lens.micro().link_idm(homes[0]), heard(&g)), (limit, signed.0, signed.1));
        g.set_street_limit(&homes, None).unwrap();
        assert_eq!((g.street_limit(homes[0]), g.lens.micro().link_idm(homes[0])), (None, free.0));
        assert_eq!(g.lens.meso().link_flow_density(homes[0]), &free.1);
        assert!((heard(&g) - free.2).abs() < 1e-6 * free.2);
    }

    #[test]
    fn a_closed_street_carries_no_route_and_its_blocks_trips_leave_by_their_other_kerbs() {
        let mut g = game();
        let n = g.network.graph().link_count();
        let kerb = g.city.kerbs(2, 2)[1];
        let gr = g.network.graph();
        let back = (0..n).map(LinkId).find(|&l| gr.link(l).from == gr.link(kerb).to && gr.link(l).to == gr.link(kerb).from).unwrap();
        let mut street = vec![kerb, back];
        street.sort_by_key(|l| l.0);
        let (day, ite) = (g.vehicles_a_day(), g.ite.clone());
        let rate = |t: &[Trips]| t.iter().map(|t| t.rate).sum::<f64>();
        // A gate, a block's every kerb and a link the city lacks are refused, with nothing changed.
        let gate = g.city.gates()[0];
        assert!(g.set_closed(&[gate.entry], true).is_err());
        assert!(g.set_closed(&g.city.kerbs(1, 1), true).is_err());
        assert!(g.set_closed(&[LinkId(n)], true).is_err());
        assert!(g.closed().is_empty() && !g.lens.meso().closed(kerb));
        g.set_closed(&street, true).unwrap();
        assert_eq!(g.closed(), &street[..]);
        assert!(street.iter().all(|&l| g.lens.meso().closed(l) && g.network.closed(l)));
        let shut = g.vehicles_a_day();
        for &l in &street {
            assert_eq!(shut[l.0], (0.0, 0.0), "link {} against {:?}", l.0, day[l.0]);
            assert!(day[l.0].0 > 0.0);
        }
        for (h, (_, t)) in g.ite.iter().enumerate() {
            assert!(!t.iter().any(|t| street.contains(&t.origin) || street.contains(&t.destination)));
            assert!((rate(t) - rate(&ite[h].1)).abs() < 1e-9 * rate(&ite[h].1), "hour {h}");
        }
        let ends = g.city.ends();
        assert_eq!(ends.iter().find(|e| e.place == Place::Block(2, 2, Part::Whole)).unwrap().on.len(), 3);
        // From the start, nothing drives onto the closed street, on micro or meso.
        run(&mut g, 600.0);
        let metres = g.link_metres();
        assert!(street.iter().all(|l| metres[l.0] == 0.0), "{:?}", street.iter().map(|l| metres[l.0]).collect::<Vec<_>>());
        assert!(metres.iter().sum::<f64>() > 0.0);
        // Opened again, the trips are as founded, and the routes with them.
        g.set_closed(&street, false).unwrap();
        assert!(g.closed().is_empty() && !g.lens.meso().closed(kerb));
        for (h, (_, t)) in g.ite.iter().enumerate() {
            assert_eq!(t.len(), ite[h].1.len());
            for (a, b) in t.iter().zip(ite[h].1.iter()) {
                assert!((a.origin, a.destination) == (b.origin, b.destination) && (a.rate - b.rate).abs() < 1e-12 * b.rate.max(1.0));
            }
        }
        let open = g.vehicles_a_day();
        for (l, (a, b)) in open.iter().zip(&day).enumerate() {
            assert!((a.0 + a.1 - b.0 - b.1).abs() < 1e-3 * (b.0 + b.1).max(1.0), "link {l}: {a:?} against {b:?}");
        }
    }

    #[test]
    fn marked_trips_divide_each_link_s_vehicles_between_a_class_and_the_rest() {
        let g = game();
        let day = g.vehicles_a_day();
        let all = g.vehicles_a_day_marked(|_| true);
        let none = g.vehicles_a_day_marked(|_| false);
        let gates: Vec<LinkId> = g.city.ends().into_iter().filter(|e| matches!(e.place, Place::Gate(_))).flat_map(|e| e.on).collect();
        let (from, rest) =
            (g.vehicles_a_day_marked(|t| gates.contains(&t.origin)), g.vehicles_a_day_marked(|t| !gates.contains(&t.origin)));
        for (l, &(cars, heavy)) in day.iter().enumerate() {
            let total = cars + heavy;
            assert!((all[l] - total).abs() < 1e-6 * total.max(1.0), "link {l}: {} against {total}", all[l]);
            assert!(none[l].abs() < 1e-9 && from[l] >= -1e-9 && rest[l] >= -1e-9);
            assert!((from[l] + rest[l] - total).abs() < 1e-3 * total.max(1.0), "link {l}: {} and {} against {total}", from[l], rest[l]);
        }
        assert!(from.iter().sum::<f64>() > 0.0 && rest.iter().sum::<f64>() > 0.0);
    }

    #[test]
    fn a_facade_hears_both_ways_of_its_street_and_a_block_hears_its_loudest_side() {
        let n = NoiseExposureDefaults::load(&pack::repo_root().unwrap()).unwrap();
        let g = game();
        let (near, far) = g.city.grid.facade_distances();
        assert!((near - 6.6).abs() < 1e-9 && (far - 17.4).abs() < 1e-9, "{near} and {far}");
        let day = g.vehicles_a_day();
        let hours = g.vehicles_by_hour();
        assert_eq!(hours.len(), 24);
        for (l, (cars, heavy)) in day.iter().enumerate() {
            let (c, h) = hours.iter().fold((0.0, 0.0), |(c, h), hour| (c + 3600.0 * hour[l].0, h + 3600.0 * hour[l].1));
            assert!((c - cars).abs() < 1e-6 && (h - heavy).abs() < 1e-6);
        }
        let levels = g.block_lden(&n);
        assert_eq!(levels.len(), 9);
        let (_, rolling) = &n.rolling;
        let v = g.defaults.idm.1.v0;
        for b in &levels {
            assert!(b.sides.iter().all(Option::is_some), "{b:?}");
            assert_eq!(b.db, b.sides.iter().flatten().copied().reduce(f64::max));
            // A side hears at least its kerb's own traffic alone, at the near distance, in the
            // day's busiest hour, averaged over the day with no penalty.
            let kerb = g.city.kerbs(b.column, b.row)[0];
            let busiest = hours.iter().map(|h| h[kerb.0].0 + h[kerb.0].1).fold(0.0, f64::max);
            let alone = line_level(rolling.per_metre(v, busiest / v), near) - 10.0 * 24f64.log10();
            assert!(b.sides[0].unwrap() > alone, "{b:?} against {alone}");
        }
        let (_, ihd) = &n.ihd;
        assert_eq!((ihd.per_10_db, ihd.threshold), (0.05, 54.0));
    }

    #[test]
    fn the_dwellings_noise_risk_weights_each_block_s_loudest_side_by_its_dwellings() {
        let n = NoiseExposureDefaults::load(&pack::repo_root().unwrap()).unwrap();
        let g = game();
        let levels = g.block_lden(&n);
        let h = g.noise_health(&n).expect("the starter city has dwellings");
        let (_, ihd) = &n.ihd;
        let (mut homes, mut risk, mut heard) = (0.0, 0.0, 0.0);
        for l in &levels {
            let on: f64 = g.city.demand.blocks.iter().filter(|b| (b.column, b.row) == (l.column, l.row)).filter_map(|b| b.dwellings).sum();
            homes += on;
            risk += on * ihd.relative_risk(l.db.unwrap());
            heard += on * l.db.unwrap();
        }
        assert_eq!(h.dwellings, homes);
        assert!((h.relative_risk - risk / homes).abs() < 1e-12 && (h.average - heard / homes).abs() < 1e-9);
        assert!(h.relative_risk > 1.0 && h.loudest_home <= h.loudest_block && h.above <= h.dwellings);
    }

    #[test]
    fn the_dwellings_annoyance_reads_guski_s_curve_at_each_block_s_loudest_side_and_falls_with_the_speeds() {
        let root = pack::repo_root().unwrap();
        let n = NoiseExposureDefaults::load(&root).unwrap();
        let a = &n.annoyance;
        assert_eq!(a.annoyance.coefficients, [78.9270, -3.1162, 0.0342]);
        assert_eq!((a.annoyance.range, a.annoyance.odds_per_10_db), ((40.0, 80.0), 3.033));
        assert_eq!((a.node.as_str(), a.tier), (binding::ROAD_NOISE_ANNOYANCE_NODE, pack::Tier::Verified));
        let g = game();
        let levels = g.block_lden(&n);
        let s = g.noise_annoyance(&n).expect("the starter city has dwellings");
        let (mut homes, mut annoyed) = (0.0, 0.0);
        for l in &levels {
            let on: f64 = g.city.demand.blocks.iter().filter(|b| (b.column, b.row) == (l.column, l.row)).filter_map(|b| b.dwellings).sum();
            homes += on;
            annoyed += on * a.annoyance.highly_annoyed(l.db.unwrap()) / 100.0;
        }
        assert_eq!(s.dwellings, homes);
        assert!((s.highly_annoyed - annoyed).abs() < 1e-9 && (s.share - 100.0 * annoyed / homes).abs() < 1e-9, "{s:?}");
        assert!(s.quietest_home <= s.share && s.share <= s.loudest_home && s.share > 20.0 && s.share < 26.0, "{s:?}");
        let slow = Game::load_under(&root, Some(30.0)).unwrap().noise_annoyance(&n).unwrap();
        assert!(slow.share < s.share && slow.highly_annoyed < s.highly_annoyed && slow.dwellings == s.dwellings, "{s:?} to {slow:?}");
    }

    #[test]
    fn a_link_s_rolling_noise_follows_its_passes_and_a_block_s_adds_its_kerbs() {
        let (_, noise) = EnvironmentDefaults::load(&pack::repo_root().unwrap()).unwrap().noise;
        let mut g = game();
        g.set_speed(LENS_MAX_SPEED);
        run(&mut g, 300.0);
        let (links, metres) = (g.link_noise(&noise), g.link_metres());
        assert!(links.iter().zip(&metres).all(|(db, &m)| db.is_some() == (m > 0.0)));
        // Twice the passes on a link of the same length is 3 dB more.
        let graph = g.network.graph();
        let v = g.defaults.idm.1.v0;
        for (l, db) in links.iter().enumerate().filter_map(|(l, db)| db.map(|d| (l, d))) {
            let passes = metres[l] / graph.link(LinkId(l)).length / g.lens.time();
            assert!((db - noise.per_metre(v, passes / v)).abs() < 1e-9);
            assert!((noise.per_metre(v, 2.0 * passes / v) - db - 10.0 * 2f64.log10()).abs() < 1e-9);
        }
        // Four kerbs' powers added lie from the loudest kerb's to 10 lg 4 dB above it.
        for b in g.block_noise(&noise) {
            let kerb = |l: &LinkId| links[l.0].unwrap() + 10.0 * graph.link(*l).length.log10();
            let loudest = g.city().kerbs(b.column, b.row).iter().map(kerb).fold(f64::MIN, f64::max);
            let db = b.db.unwrap();
            assert!(db >= loudest - 1e-9 && db <= loudest + 10.0 * 4f64.log10() + 1e-9, "({}, {})", b.column, b.row);
        }
    }

    #[test]
    fn a_block_s_pm25_is_its_kerbs_and_the_blocks_share_the_inner_streets() {
        let (_, pm) = EnvironmentDefaults::load(&pack::repo_root().unwrap()).unwrap().pm25;
        let mut g = game();
        g.set_speed(LENS_MAX_SPEED);
        run(&mut g, 300.0);
        let (links, blocks) = (g.link_pm25(&pm), g.block_pm25(&pm));
        let cells = block_cells(g.city());
        assert_eq!(blocks.iter().map(|b| (b.column, b.row)).collect::<Vec<_>>(), cells);
        let mut kerbs: Vec<LinkId> = Vec::new();
        for b in &blocks {
            let k = g.city().kerbs(b.column, b.row);
            assert!((b.kg - k.iter().map(|l| links[l.0]).sum::<f64>()).abs() < 1e-18);
            assert!(b.kg > 0.0, "({}, {})", b.column, b.row);
            kerbs.extend(k);
        }
        // No link is beside two blocks, so the blocks together take no more than the city's.
        let n = kerbs.len();
        kerbs.sort_by_key(|l| l.0);
        kerbs.dedup();
        assert_eq!(kerbs.len(), n);
        let beside: f64 = blocks.iter().map(|b| b.kg).sum();
        assert!(beside > 0.0 && beside < g.pm25(&pm));
    }

    #[test]
    fn heavy_vehicles_wear_the_streets_most_and_each_link_s_esals_are_its_passes_by_class() {
        let p = PavementDefaults::load(&pack::repo_root().unwrap()).unwrap();
        assert_eq!((p.esal_car, p.esal_heavy), (0.0008, 1.09));
        let mut g = game();
        g.set_speed(LENS_MAX_SPEED);
        g.set_view(middle(&g));
        run(&mut g, 300.0);
        let (esals, heavy, all) = (g.link_esals(&p), g.heavy_link_metres(), g.link_metres());
        let graph = g.lens().micro().graph();
        for (l, ((&e, &h), &m)) in esals.iter().zip(&heavy).zip(&all).enumerate() {
            let passes = (1.09 * h + 0.0008 * (m - h)) / graph.link(LinkId(l)).length;
            assert!((e - passes).abs() < 1e-12, "link {l}: {e} {passes}");
        }
        // Cars wear the links no heavy vehicle drove, but the most worn is one heavy vehicles drove.
        assert!(esals.iter().zip(&heavy).any(|(&e, &h)| e > 0.0 && h == 0.0));
        let worst = (0..esals.len()).max_by(|&a, &b| esals[a].total_cmp(&esals[b])).unwrap();
        assert!(heavy[worst] > 0.0);
        // Each link's pavement is built for 15 years of its weekday ESALs, so minutes of traffic
        // are nothing to it, and a busier link's is stronger.
        let (day, pavements) = (g.esals_a_day(&p), g.pavements(&p));
        assert!(day.iter().all(|&d| d > 0.0));
        for ((&d, pave), &e) in day.iter().zip(&pavements).zip(&esals) {
            assert!((pave.life_esals() / (d * 365.0 * 15.0) - 1.0).abs() < 1e-6);
            assert!(e < 1e-4 * pave.life_esals() && pave.serviceability(e) > pave.terminal);
        }
        let (quiet, busy) =
            (0..day.len()).fold((0, 0), |(q, b), l| (if day[l] < day[q] { l } else { q }, if day[l] > day[b] { l } else { b }));
        assert!(pavements[busy].structure.sn > pavements[quiet].structure.sn);
    }

    #[test]
    fn a_street_is_designed_for_the_city_as_founded_and_wears_by_its_traffic_now() {
        let root = pack::repo_root().expect("repo root");
        let mut g = Game::load(&root).expect("starter city");
        let p = PavementDefaults::load(&root).expect("pavement defaults");
        let (macro_, d) = (MacroDefaults::load(&root).unwrap(), DevelopmentDefaults::load(&root).unwrap());
        let fleet = FleetDefaults::load(&root, &MicroDefaults::load(&root).unwrap()).unwrap();
        // Before the demand is ever set, a street is designed for what it carries.
        let founded = g.esals_a_day(&p);
        assert_eq!(g.design_esals(&p), founded);
        let (demand, _) = d.develop(g.city()).unwrap();
        g.set_demand(demand, &macro_, Some(&fleet)).unwrap();
        // After development, it keeps its founding design and carries the city's traffic now.
        let now = g.esals_a_day(&p);
        assert_eq!(g.design_esals(&p), founded);
        assert!(now.iter().zip(&founded).any(|(n, f)| n > f) && now.iter().zip(&founded).any(|(n, f)| n < f));
        for (pave, &f) in g.pavements(&p).iter().zip(&founded) {
            assert!((pave.life_esals() / (f * 365.0 * 15.0) - 1.0).abs() < 1e-6);
        }
        // A street carrying more than it was designed for is first resurfaced no later than as
        // founded, and one carrying less no sooner.
        let first = |done: &[(f64, Treatment)]| done.first().map_or(f64::INFINITY, |&(y, _)| y);
        let arterials = p.arterials(&founded);
        for (l, done) in g.improvements(&p, 60.0).iter().enumerate() {
            let was = first(&p.improvements(founded[l], founded[l], arterials[l], 60.0));
            if now[l] > founded[l] {
                assert!(first(done) <= was, "link {l}");
            } else {
                assert!(first(done) >= was, "link {l}");
            }
        }
    }

    #[test]
    fn hers_s_floor_would_thicken_every_starter_street_at_its_first_improvement_and_end_its_resurfacing() {
        let root = pack::repo_root().expect("repo root");
        let g = Game::load(&root).expect("starter city");
        let p = PavementDefaults::load(&root).expect("pavement defaults");
        let t = ThicknessDefaults::load(&root).expect("thickness defaults");
        // Table 4-9 as the pack carries it: 1.5 in up to 50,000 ESALs, 5.5 over 7,000,000, and
        // Eq. 4.1 at the pack's 1.5 + 0.75/in.
        let floor = |esals: f64| t.rule.sn_floor(esals);
        assert!((t.rule.thickness(50_000.0) / 0.0254 - 1.5).abs() < 1e-9 && (t.rule.thickness(1e8) / 0.0254 - 5.5).abs() < 1e-9);
        assert!((floor(150_000.0) - (1.5 + 0.75 * 2.5)).abs() < 1e-9 && (floor(150_001.0) - (1.5 + 0.75 * 3.0)).abs() < 1e-9);
        let sn: Vec<f64> = g.pavements(&p).iter().map(|pv| pv.structure.sn).collect();
        let floors = g.hers_floors(&p, &t.rule);
        assert!(sn.iter().zip(&floors).all(|(s, f)| f > s), "{sn:?} {floors:?}");
        let (plain, raised) = (g.improvements(&p, 60.0), g.improvements_raising(&p, &t.rule, 60.0));
        for (a, b) in plain.iter().zip(&raised) {
            assert!(a.first() == b.first() && b.len() == 1 && a.len() > 1, "{a:?} {b:?}");
        }
        // From civic-infrastructure's 6024615 the set carries the whole table in inches, and the
        // defaults are gone; one standing beside it is refused, and a set carrying part of the
        // table is read as none of it.
        let mut ci = pack::load(&root.join("packs/civic-infrastructure.json")).expect("pack");
        let (_, defaults) = traffic_design(&root).expect("defaults");
        fn hers(ci: &mut pack::Pack) -> &mut Vec<pack::model::Parameter> {
            &mut ci.models.iter_mut().find(|m| m.node == binding::HERS_IMPROVEMENT_NODE).expect("HERS").parameter_sets[0].parameters
        }
        let e = binding::game_hers_thickness(&ci, &standing(&defaults, "pavement-hers-thickness-to-50000-esal")).expect_err("beside");
        assert!(e.contains("df_flexible_150000_esal") && e.contains("delete pavement-hers-thickness-*"), "{e}");
        let full = ci.clone();
        hers(&mut ci).retain(|p| p.name != "df_flexible_50000_esal");
        let e = binding::game_hers_thickness(&ci, &defaults).expect_err("five of six");
        assert!(e.contains("and not [\"df_flexible_50000_esal\"]") && e.contains("read whole"), "{e}");
        let mut ci = full;
        hers(&mut ci).iter_mut().find(|p| p.name == "df_flexible_over_7000000_esal").unwrap().unit = pack::units::Unit::PerInch;
        let e = binding::game_hers_thickness(&ci, &defaults).expect_err("per inch");
        assert!(e.contains("df_flexible_over_7000000_esal is in 1/in"), "{e}");
    }

    #[test]
    fn the_clearance_speed_is_read_from_the_pack_in_ft_s_and_a_default_beside_it_is_refused() {
        let root = pack::repo_root().expect("repo root");
        let (mut td, mut defaults) = traffic_design(&root).expect("defaults");
        let id = "pedestrian-clearance-speed";
        // From traffic-design's 7df02bda the MUTCD's set carries its 3.5 ft/s, and the default is gone.
        let (walk, speed) = binding::game_walk_signals(&td, &defaults).expect("timing");
        assert_eq!(walk, 7.0);
        assert!((speed - 1.0668).abs() < 1e-12, "{speed}");
        assert!(defaults.get(id).is_none());
        fn timing(td: &mut pack::Pack) -> &mut pack::model::ParameterSet {
            let m = td.models.iter_mut().find(|m| m.node == binding::MUTCD_PEDESTRIAN_TIMING_NODE).expect("MUTCD");
            m.parameter_sets.first_mut().expect("the 11th edition's set")
        }
        let mut stale = defaults.entries[0].clone();
        stale.id = id.into();
        defaults.entries.push(stale);
        let e = binding::game_walk_signals(&td, &defaults).expect_err("a figure beside the pack's");
        assert!(e.contains("now carries clearance_walking_speed") && e.contains("delete gameplay default"), "{e}");
        defaults.entries.retain(|c| c.id != id);
        timing(&mut td).parameters.iter_mut().find(|p| p.name == "clearance_walking_speed").unwrap().unit = pack::units::Unit::Foot;
        let e = binding::game_walk_signals(&td, &defaults).expect_err("a length in the pack");
        assert!(e.contains("clearance_walking_speed is in ft;"), "{e}");
        timing(&mut td).parameters.retain(|p| p.name != "clearance_walking_speed");
        assert!(binding::game_walk_signals(&td, &defaults).is_err(), "neither the pack nor a default gives the speed");
    }

    #[test]
    fn the_subgrade_modulus_is_read_in_psi_and_picked_from_the_pack_the_day_it_carries_one() {
        let root = pack::repo_root().expect("repo root");
        let mut ci = pack::load(&root.join("packs/civic-infrastructure.json")).expect("pack");
        let (_, mut defaults) = traffic_design(&root).expect("defaults");
        let id = "pavement-subgrade-resilient-modulus-psi";
        // From civic-infrastructure's 6024615 the equation's set carries FHWA's two moduli, and the
        // default names the silty clay among them.
        let (_, as_default) = binding::game_pavement(&ci, &defaults).expect("design");
        assert_eq!(as_default.mr_psi, 7500.0);
        fn aashto(ci: &mut pack::Pack) -> &mut pack::model::ParameterSet {
            ci.models
                .iter_mut()
                .find(|m| m.node == binding::AASHTO_93_NODE)
                .expect("AASHTO")
                .parameter_sets
                .iter_mut()
                .find(|s| s.get("mr_coefficient").is_some())
                .expect("the equation's set")
        }
        fn entry<'a>(defaults: &'a mut pack::defaults::ChoicesFile, id: &str) -> &'a mut pack::defaults::Choice {
            defaults.entries.iter_mut().find(|c| c.id == id).expect("entry")
        }
        let (_, soft) = {
            entry(&mut defaults, id).value = toml::Value::String("m_r_soft_clay".into());
            binding::game_pavement(&ci, &defaults).expect("soft")
        };
        assert!((soft.mr_psi - 3800.0).abs() < 1e-9, "{}", soft.mr_psi);
        // A weaker subgrade needs a thicker pavement for the same traffic.
        assert!(soft.pavement(500.0).structure.sn > as_default.pavement(500.0).structure.sn);
        entry(&mut defaults, id).value = toml::Value::String("m_r_granite".into());
        let e = binding::game_pavement(&ci, &defaults).expect_err("not carried");
        assert!(e.contains("names m_r_granite") && e.contains("carries moduli"), "{e}");
        // A figure beside the pack's moduli is refused.
        entry(&mut defaults, id).value = toml::Value::Float(7500.0);
        entry(&mut defaults, id).unit = Some(pack::units::Unit::Psi);
        let e = binding::game_pavement(&ci, &defaults).expect_err("figure beside the pack's");
        assert!(e.contains("carries moduli [\"m_r_silty_clay\", \"m_r_soft_clay\"]") && e.contains("must name one of them"), "{e}");
        // Without the pack's moduli a figure is read in psi, and one in another unit, or in none, is refused.
        let carried = aashto(&mut ci).parameters.clone();
        aashto(&mut ci).parameters.retain(|p| !p.name.starts_with("m_r_"));
        assert_eq!(binding::game_pavement(&ci, &defaults).expect("figure").1.mr_psi, 7500.0);
        entry(&mut defaults, id).unit = Some(pack::units::Unit::PerInch);
        let e = binding::game_pavement(&ci, &defaults).expect_err("per inch");
        assert!(e.contains("is in 1/in") && e.contains("takes M_R in psi"), "{e}");
        entry(&mut defaults, id).unit = None;
        let e = binding::game_pavement(&ci, &defaults).expect_err("no unit");
        assert!(e.contains("with no unit"), "{e}");
        aashto(&mut ci).parameters = carried;
        entry(&mut defaults, id).value = toml::Value::String("m_r_soft_clay".into());
        aashto(&mut ci).parameters.iter_mut().find(|p| p.name == "m_r_soft_clay").unwrap().unit = pack::units::Unit::PerInch;
        let e = binding::game_pavement(&ci, &defaults).expect_err("per inch in the pack");
        assert!(e.contains("/m_r_soft_clay is in 1/in"), "{e}");
    }

    #[test]
    fn each_street_is_resurfaced_near_its_design_period_and_none_is_reconstructed() {
        let root = pack::repo_root().expect("repo root");
        let g = Game::load(&root).expect("starter city");
        let p = PavementDefaults::load(&root).expect("pavement defaults");
        let design = p.design.1.years;
        let arterials = p.arterials(&g.esals_a_day(&p));
        assert_eq!(arterials.iter().filter(|&&a| a).count(), (p.arterial.2 * arterials.len() as f64).round() as usize);
        for (done, arterial) in g.improvements(&p, 3.0 * design).into_iter().zip(arterials) {
            // Designed to reach 2.5 at the design period, a collector falls below its 2.4 just
            // after it and is resurfaced the year before, and an arterial is resurfaced before
            // it reaches its 2.6; resurfaced, each wears again.
            let &(first, t) = done.first().expect("a street carrying ESALs is resurfaced");
            let window = if arterial { design - 5.0..=design } else { design - 1.0..=design + 2.0 };
            assert!(t == Treatment::Resurface && window.contains(&first), "{arterial} {done:?}");
            assert!(done.len() >= 2 && done.iter().all(|&(_, t)| t == Treatment::Resurface), "{done:?}");
        }
    }

    #[test]
    fn a_street_s_improvement_costs_its_class_s_price_for_each_lane_metre_in_2002_dollars() {
        let root = pack::repo_root().expect("repo root");
        let g = Game::load(&root).expect("starter city");
        let p = PavementDefaults::load(&root).expect("pavement defaults");
        let c = StreetCostDefaults::load(&root, &p).expect("street costs");
        // Collectors and minor arterials share HERS-ST's cost class, so every street resurfaces
        // at 205 thousand 2002 dollars a lane-mile, small urban.
        assert_eq!(c.year, 2002);
        let per = 205_000.0 / 1609.344;
        assert!((c.per_lane_metre(false, Treatment::Resurface) - per).abs() < 1e-9);
        assert_eq!(c.per_lane_metre(true, Treatment::Resurface), c.per_lane_metre(false, Treatment::Resurface));
        assert!(c.per_lane_metre(false, Treatment::Reconstruct) > c.per_lane_metre(false, Treatment::Resurface));
        let costs = g.improvement_costs(&p, &c, 40.0);
        for ((done, plain), lane_metres) in costs.iter().zip(g.improvements(&p, 40.0)).zip(g.lane_metres()) {
            assert_eq!(done.iter().map(|&(y, t, _)| (y, t)).collect::<Vec<_>>(), plain);
            for &(_, _, dollars) in done {
                assert!((dollars - per * lane_metres).abs() < 1e-6);
            }
        }
    }

    #[test]
    fn a_main_is_replaced_when_it_would_break_once_a_km_a_year_at_fort_worth_s_cost_a_foot() {
        let root = pack::repo_root().expect("repo root");
        let g = Game::load(&root).expect("starter city");
        let w = WaterDefaults::load(&root).expect("water defaults");
        let r = MainRenewalDefaults::load(&root, &w).expect("main renewal");
        assert_eq!((r.year, r.replace_at), (2023, 1.0));
        assert!((r.cost.1 - 350.0 / 0.3048).abs() < 1e-9);
        let mains = g.mains(&w);
        let costs = g.main_replacement_costs(&w, &r, 100.0);
        for (m, done) in mains.iter().zip(&costs) {
            // A main laid new is first replaced when its rate reaches the level, 50 times its
            // laid rate, and every main costs its length at the one price.
            let &(first, dollars) = done.first().expect("each main is replaced within 100 years");
            assert!((m.rate.at(first) - 1.0).abs() < 1e-9, "{first}");
            assert!((dollars - r.cost.1 * m.km * 1000.0).abs() < 1e-6);
            assert!(m.breaks_replaced(&r, 0.0, 100.0) < m.breaks(0.0, 100.0));
        }
    }

    #[test]
    fn a_cost_line_named_by_node_is_refused_the_day_it_carries_another_part_of_the_life_cycle() {
        use pack::CostComponent::{Capital, Renewal};
        let root = pack::repo_root().expect("repo root");
        let mut ci = pack::load(&root.join("packs/civic-infrastructure.json")).expect("pack");
        let (_, defaults) = traffic_design(&root).expect("defaults");
        let w = WaterDefaults::load(&root).expect("water");
        // From 6024615 the pack carries every line's component, Fort Worth's main renewal and
        // U01's street capital.
        assert!(ci.costs.iter().all(|c| c.component.is_some()));
        let plain = binding::game_main_renewal(&ci, &defaults, w.initial).expect("renewal");
        let built = binding::game_street_build_cost(&ci, &defaults).expect("build");
        let main = defaults.get("water-main-replacement-cost").and_then(|c| c.as_str()).expect("the main line").to_owned();
        let street = defaults.get("street-build-cost").and_then(|c| c.as_str()).expect("the street line").to_owned();
        let set = |ci: &mut pack::Pack, node: &str, component| {
            ci.costs.iter_mut().find(|c| c.node == node).expect("the line").component = Some(component);
        };
        // Setting each to what it carries changes nothing the game reads.
        set(&mut ci, &main, Renewal);
        set(&mut ci, &street, Capital);
        assert_eq!(binding::game_main_renewal(&ci, &defaults, w.initial).expect("renewal"), plain);
        assert_eq!(binding::game_street_build_cost(&ci, &defaults).expect("build"), built);
        // A line carrying the other part is refused, naming the default to re-point.
        set(&mut ci, &main, Capital);
        let e = binding::game_main_renewal(&ci, &defaults, w.initial).expect_err("a capital line prices no renewal");
        assert!(e.contains("is a capital line; the game prices renewal") && e.contains("water-main-replacement-cost"), "{e}");
        set(&mut ci, &street, Renewal);
        let e = binding::game_street_build_cost(&ci, &defaults).expect_err("a renewal line prices no build");
        assert!(e.contains("is a renewal line; the game prices capital") && e.contains("street-build-cost"), "{e}");
    }

    #[test]
    fn each_dwelling_is_billed_fort_worth_s_2025_water_charge_on_its_use() {
        let root = pack::repo_root().expect("repo root");
        let g = Game::load(&root).expect("starter city");
        let c = WaterChargeDefaults::load(&root).expect("water charge");
        assert_eq!((c.year, c.tariff.fixed, c.accounts), (2025, 13.75, 1.0));
        // 10.09 CCF a month: the 13.75 service charge, 6 CCF at 2.28 and the 4.09 beyond at 3.19.
        let ccf = 2.8316846592;
        assert!((c.used / ccf - 10.09).abs() < 1e-3);
        let bill = 13.75 + 6.0 * 2.28 + (c.used / ccf - 6.0) * 3.19;
        assert!((c.tariff.monthly_bill(c.used) - bill).abs() < 1e-9);
        let dwellings: f64 = g.city().demand.blocks.iter().filter_map(|b| b.dwellings).sum();
        assert!((g.water_charges(&c) - dwellings * 12.0 * bill).abs() < 1e-6);
    }

    #[test]
    fn the_held_break_fits_are_read_around_the_pack_and_refused_the_day_a_set_carries_one() {
        let root = pack::repo_root().expect("repo root");
        let mut ci = pack::load(&root.join("packs/civic-infrastructure.json")).expect("pack");
        let (_, defaults) = traffic_design(&root).expect("defaults");
        let f = binding::game_main_break_fits(&ci, &defaults).expect("fits");
        assert_eq!(f.cast_iron, (0.073, 0.046));
        assert_eq!(f.ductile_iron, (0.064, 0.037));
        assert_eq!((f.age_zero, f.tier), (0.1, pack::Tier::Verified));
        // Every held fit starts above the game's 0.02 and grows slower than the range's low end.
        let w = WaterDefaults::load(&root).expect("water");
        assert!(w.initial < f.ductile_iron.0 && f.ductile_iron.0 < f.cast_iron.0 && f.cast_iron.0 < f.age_zero);
        assert!(f.ductile_iron.1 < f.cast_iron.1 && f.cast_iron.1 < w.a.0, "{:?} {:?}", f.cast_iron, w.a);
        // The default must be in the node's unit.
        let mut d = defaults.clone();
        d.entries.iter_mut().find(|c| c.id == "water-main-a-cast-iron-1961-71").unwrap().unit = Some(pack::units::Unit::PerKilometreYear);
        let e = binding::game_main_break_fits(&ci, &d).expect_err("a rate, not a coefficient");
        assert!(e.contains("water-main-a-cast-iron-1961-71 must be in 1/yr"), "{e}");
        // The pack carries the cast iron's N0 in Kleiner and Rajani's set, read from the N(t0) node.
        let carry = |ci: &mut pack::Pack, value: f64, unit: pack::units::Unit| {
            let m = ci.models.iter_mut().find(|m| m.node == binding::SHAMIR_HOWARD_NODE).expect("model");
            let set = m.parameter_sets.iter_mut().find(|s| s.get("n_t0").is_some()).expect("Kleiner and Rajani's set");
            set.parameters.retain(|p| p.source.node != binding::SHAMIR_HOWARD_N_T0_NODE);
            let mut p = set.get("n_t0").unwrap().clone();
            p.value = Some(value);
            p.unit = unit;
            p.source.node = binding::SHAMIR_HOWARD_N_T0_NODE.into();
            set.parameters.push(p);
        };
        carry(&mut ci, 0.073, pack::units::Unit::PerKilometreYear);
        let e = binding::game_main_break_fits(&ci, &defaults).expect_err("the figure beside the pack's");
        assert!(e.contains("now carries n_t0") && e.contains("delete gameplay default water-main-n0-cast-iron-1961-71"), "{e}");
        // A set carrying another figure from the node, or this one in another unit, refuses nothing.
        carry(&mut ci, 0.116, pack::units::Unit::PerKilometreYear);
        binding::game_main_break_fits(&ci, &defaults).expect("another fit");
        carry(&mut ci, 0.073, pack::units::Unit::PerYear);
        binding::game_main_break_fits(&ci, &defaults).expect("another unit");
    }

    #[test]
    fn the_held_truck_figures_are_read_around_the_pack_and_refused_the_day_a_set_carries_one() {
        let root = pack::repo_root().expect("repo root");
        let (mut td, defaults) = traffic_design(&root).expect("defaults");
        let c = binding::game_heavy_driver_comparators(&td, &defaults).expect("comparators");
        assert!((c.freeway_v0 - 80.0 / 3.6).abs() < 1e-9);
        assert_eq!((c.freeway_t, c.freeway_s0, c.freeway_a, c.freeway_b, c.order_t), (1.8, 3.0, 0.5, 1.0, 2.0));
        assert_eq!((c.simulator_t_factor, c.simulator_a_factor, c.simulator_city_length), (1.1, 0.8, 10.0));
        assert_eq!((c.saturation_headways, c.semitrailer_length, c.semitrailer_a), ((4.42, 2.19), 19.8, 0.57));
        assert_eq!(c.tier, pack::Tier::Inference, "the metric acceleration is the node's inference");
        assert!((c.kentucky_pce() - 2.0183).abs() < 1e-4);
        // Each held truck is made from the game's car set as the node says, and the game's own
        // heavy vehicle is none of them.
        let micro = MicroDefaults::load(&root).expect("micro");
        let car = micro.idm.1;
        let game = FleetDefaults::load(&root, &micro).expect("fleet").heavy;
        let f = c.freeway_truck(car, game.length);
        assert_eq!((f.v0, f.t, f.s0, f.a, f.b, f.delta, f.s1, f.length), (car.v0, 1.8, 3.0, 0.5, 1.0, car.delta, car.s1, 12.0));
        let s = c.simulator_truck(car);
        assert_eq!((s.v0, s.t, s.a, s.b, s.s0, s.length), (car.v0, car.t * 1.1, car.a * 0.8, car.b, car.s0, 10.0));
        let o = c.order_truck(car, game.length);
        assert_eq!((o.t, o.length, o.a), (2.0, 12.0, car.a));
        let t = c.semitrailer(car);
        assert_eq!((t.length, t.a, t.t), (19.8, 0.57, 1.8));
        assert!(car.v0 < c.freeway_v0, "the cap binds nothing on the starter city's streets");
        assert!(game.t == car.t && game.a == car.a && game.v0 < car.v0);
        for held in [f, s, o, t] {
            assert_ne!(held, game);
        }
        // The default must be in the node's unit.
        let mut d = defaults.clone();
        d.entries.iter_mut().find(|c| c.id == "heavy-freeway-time-headway").unwrap().unit = Some(pack::units::Unit::Metre);
        let e = binding::game_heavy_driver_comparators(&td, &d).expect_err("a time, not a length");
        assert!(e.contains("heavy-freeway-time-headway must be in s"), "{e}");
        // The pack carries the column's T in a set of the model, read from the model's node.
        let carry = |td: &mut pack::Pack, value: f64, unit: pack::units::Unit| {
            let m = td.models.iter_mut().find(|m| m.node == binding::IDM_NODE).expect("model");
            let set = m.parameter_sets.iter_mut().find(|s| s.id == "treiber-kesting-2013-city-cars").expect("the city cars");
            let p = set.parameters.iter_mut().find(|p| p.name == "time_headway").expect("T");
            assert_eq!(p.source.node, binding::IDM_NODE);
            (p.value, p.unit) = (Some(value), unit);
        };
        carry(&mut td, 1.8, pack::units::Unit::Second);
        let e = binding::game_heavy_driver_comparators(&td, &defaults).expect_err("the figure beside the pack's");
        assert!(e.contains("now carries time_headway") && e.contains("delete gameplay default heavy-freeway-time-headway"), "{e}");
        // A set carrying another figure from the node, or this one in another unit, refuses nothing.
        carry(&mut td, 1.0, pack::units::Unit::Second);
        binding::game_heavy_driver_comparators(&td, &defaults).expect("the city cars' own T");
        carry(&mut td, 1.8, pack::units::Unit::Minute);
        binding::game_heavy_driver_comparators(&td, &defaults).expect("another unit");
        HeavyComparatorDefaults::load(&root).expect("the loader");
    }

    #[test]
    fn the_narrowing_falls_are_read_around_the_pack_and_refused_the_day_a_set_carries_one() {
        let root = pack::repo_root().expect("repo root");
        let (mut td, defaults) = traffic_design(&root).expect("defaults");
        let c = binding::game_narrowing_comparators(&td, &defaults).expect("comparators");
        let mph = 1609.344 / 3600.0;
        assert!((c.rumble_strips - 4.5 * mph).abs() < 1e-12);
        assert!((c.chokers.0 - mph).abs() < 1e-12 && (c.chokers.1 - 4.0 * mph).abs() < 1e-12);
        assert!((c.review - 2.6 * mph).abs() < 1e-12);
        assert_eq!(c.tier, pack::Tier::Inference, "the node holds the felt falls as its inference");
        // The default must be in the node's unit, and the chokers' range the right way round.
        let mut d = defaults.clone();
        d.entries.iter_mut().find(|c| c.id == "narrowing-review-speed-fall").unwrap().unit = Some(pack::units::Unit::Metre);
        let e = binding::game_narrowing_comparators(&td, &d).expect_err("a speed, not a length");
        assert!(e.contains("narrowing-review-speed-fall must be in mph"), "{e}");
        let mut d = defaults.clone();
        d.entries.iter_mut().find(|c| c.id == "narrowing-choker-speed-fall-low").unwrap().value = toml::Value::Float(5.0);
        let e = binding::game_narrowing_comparators(&td, &d).expect_err("a range the wrong way round");
        assert!(e.contains("must be below"), "{e}");
        // A set carrying the fall from the node refuses the default; another fall refuses nothing.
        let carry = |td: &mut pack::Pack, value: f64| {
            let p = td
                .models
                .iter_mut()
                .flat_map(|m| m.parameter_sets.iter_mut())
                .flat_map(|s| s.parameters.iter_mut())
                .next()
                .expect("a parameter");
            p.source.node = binding::LANE_NARROWING_NODE.into();
            (p.value, p.unit) = (Some(value), pack::units::Unit::MilePerHour);
        };
        carry(&mut td, 4.5);
        let e = binding::game_narrowing_comparators(&td, &defaults).expect_err("the fall beside the pack's");
        assert!(e.contains("delete gameplay default narrowing-rumble-strip-speed-fall"), "{e}");
        carry(&mut td, 7.0);
        binding::game_narrowing_comparators(&td, &defaults).expect("another fall");
        NarrowingComparatorDefaults::load(&root).expect("the loader");
    }

    #[test]
    fn the_water_bill_s_shape_is_read_around_the_pack_and_a_year_within_one_block_bills_as_its_mean() {
        let root = pack::repo_root().expect("repo root");
        let c = WaterChargeDefaults::load(&root).expect("water charge");
        let s = WaterUseShapeDefaults::load(&root).expect("water use shape").shape;
        let ccf = 2.8316846592;
        assert!((s.indoor / ccf - 6.0).abs() < 1e-9);
        assert!((s.fixed_share - 0.30).abs() < 1e-12);
        assert_eq!(s.tier, pack::Tier::Verified);
        assert_eq!(s.meters.len(), 10);
        assert_eq!(s.meters[0], ("5/8\" x 3/4\"".to_owned(), 13.75));
        assert_eq!(s.meters[9], ("10\"".to_owned(), 2142.8));
        // The indoor volume fills the first block exactly.
        assert!((c.account_year_at(s.indoor) - 12.0 * (13.75 + 6.0 * 2.28)).abs() < 1e-9);
        // From 6024615 the pack's lines carry the use billed, the winter volume and the fixed
        // share as design points, and a default standing beside one is refused.
        let (_, defaults) = traffic_design(&root).unwrap();
        let civic = pack::load(&root.join("packs/civic-infrastructure.json")).unwrap();
        assert!((c.used / ccf - 10.09).abs() < 1e-9);
        let e = binding::game_water_charge(&civic, &standing(&defaults, "water-use-per-account")).unwrap_err();
        assert!(e.contains("billed_water_usage") && e.contains("delete water-use-per-account"), "{e}");
        let e = binding::game_water_use_shape(&civic, &standing(&defaults, "water-indoor-use-per-account")).unwrap_err();
        assert!(e.contains("billed_sewer_volume") && e.contains("delete water-indoor-use-per-account"), "{e}");
        let e = binding::game_water_use_shape(&civic, &standing(&defaults, "water-fixed-revenue-share")).unwrap_err();
        assert!(e.contains("fixed_revenue_target") && e.contains("delete water-fixed-revenue-share"), "{e}");
        assert!((c.fixed_share_at(c.used) - 13.75 / c.tariff.monthly_bill(c.used)).abs() < 1e-12);
        // Three winter months at the indoor volume and nine raised to keep the year's mean at the
        // billed average all lie in the 6 to 18 CCF block, so the year bills as the flat one does.
        let rest = (12.0 * c.used - 3.0 * s.indoor) / 9.0;
        assert!(rest < 18.0 * ccf);
        let mut months = [rest; 12];
        months[..3].copy_from_slice(&[s.indoor; 3]);
        assert!((c.year_of(&months) - c.account_year()).abs() < 1e-9);
        // A month pushed into the third block raises the year's bill above the flat one's.
        let mut peaked = [c.used; 12];
        peaked[6] = 20.0 * ccf;
        peaked[0] = 12.0 * c.used - 11.0 * c.used - (20.0 - 10.09) * ccf;
        assert!((peaked.iter().sum::<f64>() / 12.0 - c.used).abs() < 1e-9);
        assert!(c.year_of(&peaked) > c.account_year() + 1.0);
        // 240 dwellings pooled on one 10" meter: the first 6 CCF at 2.28, 12 at 3.19, 12 at 4.29
        // and the rest at 5.37, under one service charge.
        let pooled = 240.0 * 10.09;
        let month = 2142.8 + 6.0 * 2.28 + 12.0 * 3.19 + 12.0 * 4.29 + (pooled - 30.0) * 5.37;
        assert!((c.pooled_year(240.0, c.used, 2142.8) - 12.0 * month).abs() < 1e-6);
    }

    #[test]
    fn each_dwelling_is_taxed_at_fort_worth_s_rate_on_the_taxable_value_in_its_year() {
        let root = pack::repo_root().expect("repo root");
        let g = Game::load(&root).expect("starter city");
        let t = PropertyTaxDefaults::load(&root).expect("property tax");
        assert!((t.rate - 0.006725).abs() < 1e-12);
        assert_eq!((t.value, t.year), (160016.0, 2025));
        assert!((t.dwelling_year() - 1076.108).abs() < 1e-3);
        // As founded, every dwelling is taxed on the taxable value.
        let d = DevelopmentDefaults::load(&root).unwrap();
        let values = d.values(g.city()).unwrap();
        let dwellings: f64 = g.city().demand.blocks.iter().filter_map(|b| b.dwellings).sum();
        assert!((g.property_tax(&t, &values, &d.founded) - dwellings * 0.006725 * 160016.0).abs() < 1e-6);
    }

    #[test]
    fn floor_for_work_is_taxed_on_the_roll_s_value_a_square_metre_in_its_year() {
        let root = pack::repo_root().expect("repo root");
        let g = Game::load(&root).expect("starter city");
        let t = PropertyTaxDefaults::load(&root).expect("property tax");
        let ft2 = 0.3048 * 0.3048;
        assert_eq!(t.work.year, 2025);
        assert!((t.work.office - 115.88 / ft2).abs() < 1e-9 && (t.work.retail - 117.2 / ft2).abs() < 1e-9);
        assert_eq!(
            (t.work.a_square_metre("710"), t.work.a_square_metre("820"), t.work.a_square_metre("130")),
            (t.work.office, t.work.retail, 0.0)
        );
        // As founded, the city's floor for work is taxed on the roll's value over the whole of it,
        // each m² at its block's price against the average's: 40,000 m² of offices and 2,500 of
        // shops, 356.7 thousand 2025 dollars a year, within the hundredth the shops' dearer block
        // moves it.
        let d = DevelopmentDefaults::load(&root).unwrap();
        let values = d.values(g.city()).unwrap();
        let price = |c: usize, r: usize| values.iter().find(|b| (b.column, b.row) == (c, r)).and_then(|b| b.commercial_price).unwrap();
        let weighted =
            (20_000.0 * price(2, 2) + 2_500.0 * price(2, 2) + 10_000.0 * price(3, 2) + 10_000.0 * price(2, 3)) / d.founded.work_price;
        assert!((weighted / 42_500.0 - 1.0).abs() < 1e-9, "{weighted}");
        let tax = g.work_floor_tax(&t, &values, &d.founded);
        let roll = 0.006725 * (40_000.0 * 115.88 + 2_500.0 * 117.2) / ft2;
        assert!((tax / roll - 1.0).abs() < 1e-3 && tax != roll, "{tax} against {roll}");
        assert!((tax / 1e3 - 356.7).abs() < 0.05, "{tax}");
        // 1.21 times the workers raise it as they raise the dwellings' tax.
        let grown = StarterCity { demand: Demand { workers: 1.21, ..g.city().demand.clone() }, ..g.city().clone() };
        let up = g.work_floor_tax(&t, &d.values(&grown).unwrap(), &d.founded);
        assert!((up / tax - 1.21f64.powf(d.arsw.price_in_workers())).abs() < 1e-9, "{}", up / tax);
    }

    #[test]
    fn a_dwelling_s_taxable_value_moves_with_its_price() {
        let root = pack::repo_root().unwrap();
        let (t, d) = (PropertyTaxDefaults::load(&root).unwrap(), DevelopmentDefaults::load(&root).unwrap());
        let mut g = Game::load(&root).unwrap();
        let founded = g.property_tax(&t, &d.values(g.city()).unwrap(), &d.founded);
        // The mixed block's dwellings, dearest, pay more than the flats beside the offices'.
        let values = d.values(g.city()).unwrap();
        let price = |c: usize, r: usize| values.iter().find(|b| (b.column, b.row) == (c, r)).and_then(|b| b.floor_price).unwrap();
        assert!(price(2, 3) > d.founded.dwelling_price && price(1, 1) < price(2, 3));
        // On the same floor, 1.21 times the workers raise every dwelling's tax by 1.21 to the
        // lambda plus alpha.
        let grown = StarterCity { demand: Demand { workers: 1.21, ..g.city().demand.clone() }, ..g.city().clone() };
        let tax = g.property_tax(&t, &d.values(&grown).unwrap(), &d.founded);
        assert!((tax / founded - 1.21f64.powf(d.arsw.price_in_workers())).abs() < 1e-9, "{}", tax / founded);
        // A round of development grows the tax by more than its new dwellings alone would.
        let dwellings = |g: &Game| g.city().demand.blocks.iter().filter_map(|b| b.dwellings).sum::<f64>();
        let before = dwellings(&g);
        let macro_ = MacroDefaults::load(&root).unwrap();
        let (demand, _) = d.develop(g.city()).unwrap();
        g.set_demand(demand, &macro_, None).unwrap();
        let tax = g.property_tax(&t, &d.values(g.city()).unwrap(), &d.founded);
        assert!(tax / founded > dwellings(&g) / before, "{} {}", tax / founded, dwellings(&g) / before);
    }

    #[test]
    fn a_quarterly_series_s_year_is_the_mean_of_the_quarters_it_prints_and_an_annual_one_s_its_value() {
        let root = pack::repo_root().expect("repo root");
        let rule = index_year_rule(&root).expect("rule");
        assert_eq!(rule, binding::QuarterlyYear::Mean);
        let ci = pack::load(&root.join("packs/civic-infrastructure.json")).expect("pack");
        let series = |part: &str| ci.price_indices.iter().find(|s| s.node.contains(part)).expect(part);
        let (cpi, enr, nhcci) = (series("bls-cpi-u"), series("enr-"), series("fhwa-"));
        assert_eq!(index_year(cpi, 2025, rule), Some((321.943, 1)));
        assert_eq!(index_year(enr, 2022, rule), Some((13006.84, 1)));
        assert_eq!(index_year(enr, 2023, rule), None, "ENR's series ends at 2022 and no year is filled in");
        let (y2003, of) = index_year(nhcci, 2003, rule).unwrap();
        assert_eq!(of, 4);
        assert!((y2003 - (1.0 + 1.009624 + 1.02399 + 1.021636) / 4.0).abs() < 1e-12);
        assert_eq!(index_year(nhcci, 2025, rule).map(|(_, of)| of), Some(2), "2025 has two quarters, a part of the year");
        assert_eq!(index_year(nhcci, 2002, rule), None, "nothing before 2003 Q1");
        let (carried, of_from, of_to) = carry_by(nhcci, rule, 1000.0, 2003, 2025).unwrap();
        assert_eq!((of_from, of_to), (4, 2));
        assert!((carried - 1000.0 * (3.161756444 + 3.208245619) / 2.0 / y2003).abs() < 1e-9);
        assert_eq!(carry_by(enr, rule, 1000.0, 2021, 2025), None);
        let c = PriceCarry::load(&root).expect("carry");
        assert_eq!(
            carry_by(cpi, rule, 1000.0, 2002, 2025).map(|(v, _, _)| v),
            c.carry(1000.0, 2002),
            "the game's carry is the same read of an annual series"
        );
    }

    #[test]
    fn cpi_u_carries_every_price_year_into_2025_dollars_and_fills_in_no_year() {
        let root = pack::repo_root().expect("repo root");
        let c = PriceCarry::load(&root).expect("carry");
        assert_eq!((c.series.publisher.as_str(), c.to), ("U.S. Bureau of Labor Statistics", 2025));
        assert!(c.note().is_some_and(|n| n.contains("eleven months")));
        assert!((c.carry(1000.0, 2002).unwrap() - 1000.0 * 321.943 / 179.9).abs() < 1e-9);
        assert!((c.carry(1000.0, 1990).unwrap() - 1000.0 * 321.943 / 130.7).abs() < 1e-9);
        assert_eq!(c.carry(1000.0, 2025), Some(1000.0));
        assert_eq!(c.carry(1000.0, 1989), None);
        let b = BudgetDefaults::load(&root).expect("budget");
        let lines = game().budget(&b, 100.0).unwrap();
        let (spends, takes) = carried(&lines, &c).unwrap();
        let each = |side| lines.iter().filter(|l| l.side == side).map(|l| c.carry(l.a_year, l.year).unwrap()).sum::<f64>();
        assert!((spends - each(Side::Spends)).abs() < 1e-6 && (takes - each(Side::Takes)).abs() < 1e-6);
        let mut odd = lines.clone();
        odd[0].year = 1989;
        assert_eq!(carried(&odd, &c), None);
        let d = LedgerDefaults::load(&root).unwrap();
        let mut ledger = Ledger::new(lines.clone(), &StreetBuildingDefaults::load(&root).unwrap(), &d);
        ledger.accrue(86400.0);
        let whole: f64 = ledger.accounts().iter().map(|&(y, v)| c.carry(v, y).unwrap()).sum();
        assert!((ledger.carried(&c).unwrap() - whole).abs() < 1e-6);
        assert!((ledger.carried(&c).unwrap() - (takes - spends)).abs() < 1e-6, "a year booked is a year's balance");
        // That year closed with the balances it booked, and a half year more closes none.
        assert_eq!(ledger.closes(), [ledger.accounts().to_vec()]);
        ledger.accrue(43200.0);
        assert_eq!(ledger.closes().len(), 1);
        ledger.accrue(43200.0);
        assert_eq!(ledger.closes().len(), 2);
        // A saved map holds the closes, and a ledger carrying on from it has them.
        let map = toml::to_string(&ledger.booked()).unwrap();
        assert!(map.contains("[[close]]") && map.contains("[[close.account]]"), "{map}");
        let mut again = Ledger::new(lines.clone(), &StreetBuildingDefaults::load(&root).unwrap(), &d);
        again.carry_on(&toml::from_str(&map).unwrap());
        assert_eq!(again.closes(), ledger.closes());
    }

    #[test]
    fn the_ledger_borrows_its_carried_shortfall_at_interest_and_refuses_a_build_past_its_limit() {
        let root = pack::repo_root().expect("repo root");
        let budget = BudgetDefaults::load(&root).unwrap();
        let b = StreetBuildingDefaults::load(&root).unwrap();
        let d = LedgerDefaults::load(&root).unwrap();
        let borrowing = BorrowingDefaults::load(&root).expect("borrowing");
        assert_eq!((borrowing.rate, borrowing.limit, borrowing.carry.to), (0.04, 6.0, 2025));
        let open = |limit: f64| {
            let mut g = game();
            let mut l = Ledger::new(g.budget(&budget, 100.0).unwrap(), &b, &d);
            l.borrow(BorrowingDefaults { limit, ..borrowing.clone() });
            g.open_ledger(l);
            g
        };
        let mut g = open(6.0);
        let l = g.ledger().unwrap();
        let takes = carried(l.lines(), &borrowing.carry).unwrap().1;
        assert_eq!((l.owed(), l.debt_limit()), (Some(0.0), Some(6.0 * takes)));
        assert!(l.owed().unwrap().is_sign_positive(), "nothing owed reads 0, not -0");
        let ring = g.city().ring();
        g.build(&ring, &StreetBuildingDefaults { construction: 0.0, ..b }).expect("the ring is within the limit");
        let l = g.ledger().unwrap();
        let cost = borrowing.carry.carry(-l.entries()[0].amount, l.entries()[0].year).unwrap();
        assert!((l.owed().unwrap() - cost).abs() < 1e-6, "owes the ring's carried cost");
        assert!(l.build_refusal(1e9).is_some_and(|e| e.contains("past its limit")));
        // A tenth of a budget year: the interest on what is owed is booked to the 2025 account.
        let mut after = l.clone();
        let (owed, net) = (after.owed().unwrap(), carried(l.lines(), &borrowing.carry).map(|(s, t)| t - s).unwrap());
        after.accrue(0.1 * 86400.0 / d.years_per_day);
        let interest = sim_core::debt::interest(owed - 0.1 * net, 0.04, 0.1);
        assert!((after.interest_paid() - interest).abs() < 1e-6 && interest > 0.0, "{} {interest}", after.interest_paid());
        assert!((after.owed().unwrap() - (owed - 0.1 * net + interest)).abs() < 1e-6);
        // What it owed fell by the net takings less the interest: that is principal paid down, and
        // no budget year has closed, so no debt service reads yet.
        assert!((after.principal_paid() - (0.1 * net - interest)).abs() < 1e-6, "{}", after.principal_paid());
        assert_eq!(after.debt_service(), None);
        // A whole budget year closes: the interest and principal of that year are read together.
        let mut year = l.clone();
        year.accrue(86400.0 / d.years_per_day);
        let (i, p) = year.debt_service().expect("one budget year closed");
        assert!((i - year.interest_paid()).abs() < 1e-9 && (p - year.principal_paid()).abs() < 1e-9 && i > 0.0 && p > 0.0);
        assert!((owed - year.owed().unwrap() - p).abs() < 1e-6, "the principal is what the debt fell by");
        year.accrue(86400.0 / d.years_per_day);
        let (i2, p2) = year.debt_service().unwrap();
        assert!(i2 < i && p2 > p, "the second year pays less interest and more principal: {i2} {i} {p2} {p}");
        assert!((i + i2 - year.interest_paid()).abs() < 1e-9 && (p + p2 - year.principal_paid()).abs() < 1e-9);
        // A saved ledger carries both.
        let map = toml::to_string(&year.booked()).unwrap();
        assert!(map.contains("principal = "), "{map}");
        let mut back = Ledger::new(year.lines().to_vec(), &b, &d);
        back.borrow(borrowing.clone());
        back.carry_on(&toml::from_str(&map).unwrap());
        assert_eq!(back.debt_service(), year.debt_service());
        assert_eq!(back.principal_paid(), year.principal_paid());
        // With a limit of one budget year's takings the ring is refused and nothing is charged.
        let mut tight = open(1.0);
        let ring = tight.city().ring();
        assert!(tight.build(&ring, &b).is_err_and(|e| e.contains("past its limit")));
        assert!(tight.ledger().unwrap().entries().is_empty() && tight.works().is_empty());
        // A ledger that does not borrow owes nothing and refuses nothing.
        let plain = Ledger::new(game().budget(&budget, 100.0).unwrap(), &b, &d);
        assert_eq!((plain.owed(), plain.build_refusal(1e9), plain.interest_paid()), (None, None, 0.0));
    }

    #[test]
    fn fort_worth_s_rate_split_and_cap_are_read_around_the_pack_and_the_ledger_s_debt_service_is_read_beside_them() {
        let root = pack::repo_root().expect("repo root");
        let debt = DebtServiceDefaults::load(&root).expect("debt service");
        let r = &debt.rates;
        assert!((r.levy - 0.006725).abs() < 1e-12 && (r.operating - 0.00525).abs() < 1e-12 && (r.debt_service - 0.001475).abs() < 1e-12);
        assert!((r.cap - 0.019).abs() < 1e-12 && r.tier == pack::Tier::Verified);
        assert!((r.debt_service_share() - 0.1475 / 0.6725).abs() < 1e-12);
        assert_eq!(r.rate_node, binding::PROPERTY_TAX_RATE_NODE);
        assert_eq!(r.nodes, [binding::PROPERTY_TAX_RATE_NODE.to_owned(), binding::PROPERTY_TAX_INSTRUMENT_NODE.to_owned()]);
        // From 6024615 the rate line carries the split and the cap as design points, the cap read
        // from the instrument's node; a default standing beside them is refused.
        let civic = pack::load(&root.join("packs/civic-infrastructure.json")).unwrap();
        let (_, defaults) = traffic_design(&root).unwrap();
        let e = binding::game_debt_service_rates(&civic, &standing(&defaults, "property-tax-rate-split")).unwrap_err();
        assert!(e.contains("general_operating") && e.contains("delete property-tax-rate-split"), "{e}");
        let e = binding::game_debt_service_rates(&civic, &standing(&defaults, "property-tax-rate-cap")).unwrap_err();
        assert!(e.contains("charter_cap") && e.contains("delete property-tax-rate-cap"), "{e}");
        // A cap read from another node than the instrument's is refused.
        let mut moved = civic.clone();
        let line = moved.revenues.iter_mut().find(|r| r.node == binding::PROPERTY_TAX_RATE_NODE).unwrap();
        line.design_points.as_mut().unwrap().iter_mut().find(|p| p.key == "charter_cap").unwrap().source.node =
            binding::PROPERTY_TAX_RATE_NODE.to_owned();
        let e = binding::game_debt_service_rates(&moved, &defaults).unwrap_err();
        assert!(e.contains("charter_cap is read from") && e.contains(binding::PROPERTY_TAX_INSTRUMENT_NODE), "{e}");
        // A pack carrying two ad-valorem rates is refused.
        let mut civic = civic;
        let extra = civic.revenues.iter().find(|r| r.component == pack::Component::AdValorem).cloned().expect("an ad-valorem rate");
        civic.revenues.push(extra);
        let e = binding::game_debt_service_rates(&civic, &defaults).unwrap_err();
        assert!(e.contains("2 ad-valorem rates") && e.contains("the split and the cap"), "{e}");
        // The starter city's ledger reads nothing until a budget year closes, then its latest year.
        let budget = BudgetDefaults::load(&root).unwrap();
        let b = StreetBuildingDefaults::load(&root).unwrap();
        let d = LedgerDefaults::load(&root).unwrap();
        let mut g = game();
        let mut l = Ledger::new(g.budget(&budget, 100.0).unwrap(), &b, &d);
        l.borrow(BorrowingDefaults::load(&root).unwrap());
        g.open_ledger(l);
        let ring = g.city().ring();
        g.build(&ring, &StreetBuildingDefaults { construction: 0.0, ..b }).unwrap();
        let mut l = g.ledger().unwrap().clone();
        assert!(debt.read(&l).is_none());
        l.accrue(86400.0 / d.years_per_day);
        let y = debt.read(&l).expect("one budget year closed");
        let (i, p) = l.debt_service().unwrap();
        assert_eq!((y.year, y.interest, y.principal), (1, i, p));
        let levy: f64 =
            l.lines().iter().filter(|x| TAX_LABELS.contains(&x.label)).map(|x| debt.carry.carry(x.a_year, x.year).unwrap()).sum();
        assert!((y.levy - levy).abs() < 1e-9 && y.levy > 0.0);
        assert!((y.spends - carried(l.lines(), &debt.carry).unwrap().0).abs() < 1e-9);
        assert!((y.service() - (i + p)).abs() < 1e-9 && (y.share_of_levy() - (i + p) / levy).abs() < 1e-12);
        assert!((y.as_rate(r.levy) - y.share_of_levy() * r.levy).abs() < 1e-15);
        assert!((y.covering_rate(r.levy) - (y.spends + i + p) / levy * r.levy).abs() < 1e-15);
        // A ledger that does not borrow reads nothing.
        let plain = Ledger::new(game().budget(&budget, 100.0).unwrap(), &b, &d);
        assert!(debt.read(&plain).is_none());
    }

    #[test]
    fn fort_worth_s_paygo_portion_and_its_ceiling_a_lane_mile_are_read_around_the_pack_and_the_street_line_is_read_beside_them() {
        let root = pack::repo_root().unwrap();
        let s = StreetRevenueDefaults::load(&root).unwrap();
        let r = &s.rates;
        assert!((r.levy - 0.006725).abs() < 1e-12 && (r.paygo - 0.000725).abs() < 1e-12, "{r:?}");
        assert!((r.paygo_share() - 0.0725 / 0.6725).abs() < 1e-12);
        assert_eq!(r.per_lane_mile, 10_000.0);
        assert!((r.per_lane_metre() * 1609.344 - 10_000.0).abs() < 1e-9);
        assert_eq!((r.tier, r.node.as_str()), (pack::Tier::Inference, binding::PROPERTY_TAX_RATE_NODE));
        // From 6024615 the rate line carries the portion as a design point, and a default standing
        // beside it is refused; the ceiling stands, the pack carrying the lane-miles but not the
        // taxable value it is reckoned on, and is refused the day the line carries it as money a
        // lane-mile.
        let civic = pack::load(&root.join("packs/civic-infrastructure.json")).unwrap();
        let (_, defaults) = traffic_design(&root).unwrap();
        let e = binding::game_street_revenue(&civic, &standing(&defaults, "street-paygo-rate")).unwrap_err();
        assert!(e.contains("carries paygo") && e.contains("delete street-paygo-rate"), "{e}");
        let mut ceiling = civic.clone();
        let line = ceiling.revenues.iter_mut().find(|r| r.node == binding::PROPERTY_TAX_RATE_NODE).unwrap();
        let mut point = line.point("lane_miles_maintained").expect("the lane-miles").clone();
        (point.key, point.value) = ("paygo_per_lane_mile".to_owned(), 10_000.0);
        point.unit = pack::PointUnit::parse("USD2025/lane-mi").unwrap();
        line.design_points.as_mut().unwrap().push(point);
        let e = binding::game_street_revenue(&ceiling, &defaults).unwrap_err();
        assert!(e.contains("[\"paygo_per_lane_mile\"]") && e.contains("delete street-paygo-per-lane-mile"), "{e}");
        // A pack carrying two ad-valorem rates is refused.
        let mut civic = civic;
        let rate = civic.revenues.iter().find(|r| r.component == pack::Component::AdValorem).unwrap().clone();
        civic.revenues.push(rate);
        let e = binding::game_street_revenue(&civic, &defaults).unwrap_err();
        assert!(e.contains("2 ad-valorem rates") && e.contains("the portion and its ceiling"), "{e}");
        // The starter city's street line beside its levy.
        let mut game = Game::load(&root).unwrap();
        let budget = BudgetDefaults::load(&root).unwrap();
        let lines = game.budget(&budget, 100.0).unwrap();
        let lane_metres: f64 = game.lane_metres().iter().sum();
        let y = s.read(&lines, lane_metres).unwrap();
        let street = lines.iter().find(|l| l.label == STREET_LINE).unwrap();
        assert_eq!(y.streets, s.carry.carry(street.a_year, street.year).unwrap());
        let levy: f64 = lines.iter().filter(|l| TAX_LABELS.contains(&l.label)).map(|l| s.carry.carry(l.a_year, l.year).unwrap()).sum();
        assert_eq!((y.levy, y.lane_metres), (levy, lane_metres));
        assert!(y.streets > 0.0 && y.levy > y.streets, "{y:?}");
        assert!((y.as_rate(r.levy) / r.levy - y.share_of_levy()).abs() < 1e-12);
        assert!((y.portion_raises(r.paygo_share()) - 0.0725 / 0.6725 * levy).abs() < 1e-6);
        assert!((y.per_lane_metre() * lane_metres - y.streets).abs() < 1e-6);
        // Without a street line, or a tax line, it reads nothing.
        let no_street: Vec<_> = lines.iter().filter(|l| l.label != STREET_LINE).cloned().collect();
        assert_eq!(s.read(&no_street, lane_metres), None);
        let no_tax: Vec<_> = lines.iter().filter(|l| !TAX_LABELS.contains(&l.label)).cloned().collect();
        assert_eq!(s.read(&no_tax, lane_metres).map(|y| y.levy), Some(0.0));
        // The ring adds lanes and spending, and leaves the levy where it was.
        let b = StreetBuildingDefaults::load(&root).unwrap();
        game.open_ledger(Ledger::new(lines, &b, &LedgerDefaults::load(&root).unwrap()));
        let ring = game.city().ring();
        game.build(&ring, &StreetBuildingDefaults { construction: 0.0, ..b }).unwrap();
        // Before the works open each street they meet keeps a lane fewer each way and the ring is
        // not laid, so there are fewer lane-metres, not more.
        let lines = game.budget(&budget, 100.0).unwrap();
        let w = s.read(&lines, game.lane_metres().iter().sum()).unwrap();
        assert!(w.lane_metres < y.lane_metres && w.streets < y.streets, "{w:?}");
        game.run_works();
        // Open, the ring adds its lanes and draws load off the grid's arterials, so the streets
        // spend less a lane-metre than they did; the levy follows the prices the ring moves.
        let lines = game.budget(&budget, 100.0).unwrap();
        let z = s.read(&lines, game.lane_metres().iter().sum()).unwrap();
        assert!(z.lane_metres > y.lane_metres && z.streets > 0.0 && z.per_lane_metre() < y.per_lane_metre(), "{z:?} {y:?}");
        assert!((z.levy / y.levy - 1.0).abs() < 1e-3, "{} {}", z.levy, y.levy);
    }

    #[test]
    fn the_budget_keeps_each_line_in_its_year_and_sums_only_within_one() {
        let root = pack::repo_root().expect("repo root");
        let g = Game::load(&root).expect("starter city");
        let b = BudgetDefaults::load(&root).expect("budget");
        let lines = g.budget(&b, 100.0).unwrap();
        let years: Vec<u16> = lines.iter().map(|l| l.year).collect();
        assert_eq!(years, [2002, 2023, 2025, 2025, 1990, 2025]);
        assert_eq!(lines[4].a_year, 0.0, "no cordon is charged as the game loads");
        assert!((lines[2].a_year - g.water_charges(&b.charges)).abs() < 1e-9);
        let values = b.development.values(g.city()).unwrap();
        assert!((lines[3].a_year - g.property_tax(&b.tax, &values, &b.development.founded)).abs() < 1e-9);
        assert!((lines[5].a_year - g.work_floor_tax(&b.tax, &values, &b.development.founded)).abs() < 1e-9);
        let mains: f64 = g.main_replacement_costs(&b.water, &b.renewal, 100.0).iter().flatten().map(|&(_, d)| d).sum();
        assert!((lines[1].a_year - mains / 100.0).abs() < 1e-9);
        let totals = by_price_year(&lines);
        assert_eq!(totals.iter().map(|t| t.0).collect::<Vec<_>>(), [1990, 2002, 2023, 2025]);
        assert!(
            (totals[3].2 - lines[2].a_year - lines[3].a_year - lines[5].a_year).abs() < 1e-9,
            "2025 takes the water charges, the property tax and the tax on floor for work"
        );
        let mut same = lines.clone();
        same[1].year = 2002;
        assert_eq!(by_price_year(&same)[1], (2002, lines[0].a_year + lines[1].a_year, 0.0));
    }

    #[test]
    fn the_lden_and_its_ihd_threshold_come_from_the_pack_and_a_default_beside_them_is_refused() {
        let root = pack::repo_root().unwrap();
        let (_, mut defaults) = traffic_design(&root).unwrap();
        let mut ueh = pack::load(&root.join("packs/urban-environment-health.json")).unwrap();
        // From urban-environment-health's 3443843a the pack carries both, and the defaults are gone.
        let l = binding::game_lden(&ueh, &defaults).unwrap();
        assert_eq!((l.day_from, l.evening_from, l.night_from, l.evening_penalty, l.night_penalty), (7, 19, 23, 5.0, 10.0));
        assert_eq!(binding::game_road_noise_ihd(&ueh, &defaults).unwrap().1.threshold, 54.0);
        for id in ["lden-hours", "road-noise-ihd-threshold"] {
            let mut stale = defaults.entries[0].clone();
            stale.id = id.into();
            defaults.entries.push(stale);
        }
        assert!(binding::game_lden(&ueh, &defaults).unwrap_err().contains("delete the gameplay default lden-hours"));
        assert!(binding::game_road_noise_ihd(&ueh, &defaults)
            .unwrap_err()
            .contains("delete the gameplay default road-noise-ihd-threshold"));
        defaults.entries.retain(|c| !["lden-hours", "road-noise-ihd-threshold"].contains(&c.id.as_str()));
        ueh.exposures.clear();
        assert!(binding::game_lden(&ueh, &defaults).is_err(), "neither the pack nor a default gives the hours");
    }

    #[test]
    fn streets_are_laid_dark_and_brighten_until_each_is_resurfaced() {
        let root = pack::repo_root().expect("repo root");
        let g = Game::load(&root).expect("starter city");
        let p = PavementDefaults::load(&root).expect("pavement defaults");
        let (set, a) = EnvironmentDefaults::load(&root).expect("environment defaults").albedo;
        assert_eq!(set, "roesler-sen-2016");
        assert_eq!((a.alpha_0, a.a, a.b), (0.1214, 0.1056, 0.0152));
        let done = g.improvements(&p, 60.0);
        let new = g.street_albedo(&a, &done, 0.0);
        let (area, mean) = mean_albedo(&new);
        let lanes: f64 = g.lane_metres().iter().sum();
        assert!((area - lanes * g.city().grid.lane_width).abs() < 1e-6);
        assert!(new.iter().all(|&(_, albedo)| albedo == 0.1214) && (mean - 0.1214).abs() < 1e-12);
        let first = done.iter().filter_map(|d| d.first().map(|&(y, _)| y)).fold(f64::INFINITY, f64::min);
        let before = g.street_albedo(&a, &done, first - 0.5);
        let aged = a.at(first - 0.5);
        assert!(before.iter().all(|&(_, albedo)| albedo == aged), "every street is aged before the first resurfacing at {first}");
        let after = g.street_albedo(&a, &done, first);
        assert!(after.iter().any(|&(_, albedo)| albedo == 0.1214) && mean_albedo(&after).1 < aged);
        assert_eq!(mean_albedo(&[]), (0.0, 0.0));
    }

    #[test]
    fn the_busiest_streets_are_classed_arterials() {
        let p = PavementDefaults::load(&pack::repo_root().expect("repo root")).expect("pavement defaults");
        let a = p.arterials(&[5.0, 1.0, 9.0, 3.0, 9.0, 0.0]);
        assert_eq!(a, [false, false, true, false, true, false]);
        assert!(p.rule(true).1.deficiency > p.rule(false).1.deficiency);
    }

    #[test]
    fn a_main_lies_under_each_block_and_draws_its_own_a_from_the_packs_range() {
        let w = WaterDefaults::load(&pack::repo_root().expect("repo root")).expect("water defaults");
        let g = game();
        let mains = g.mains(&w);
        let links = g.network.graph().link_count();
        assert_eq!(2 * mains.len(), links);
        let mut seen: Vec<LinkId> = mains.iter().flat_map(|m| m.links).collect();
        seen.sort_by_key(|l| l.0);
        assert!(seen.iter().enumerate().all(|(i, l)| l.0 == i), "a link under two mains or none");
        assert!(mains.iter().all(|m| (w.a.0..=w.a.1).contains(&m.rate.a) && m.km > 0.0));
        assert!(mains.windows(2).any(|p| p[0].rate.a != p[1].rate.a));
        assert_eq!(mains, g.mains(&w));
        let m = &mains[0];
        assert!(m.rate_in(30.0) > m.rate_in(0.0) && (m.breaks(0.0, 10.0) - m.km * m.rate.between(w.age, w.age + 10.0)).abs() < 1e-12);
    }

    #[test]
    fn a_transformer_serves_each_block_under_its_main_and_draws_its_own_loss_ratio() {
        let root = pack::repo_root().expect("repo root");
        let (p, w) = (PowerDefaults::load(&root).expect("power defaults"), WaterDefaults::load(&root).expect("water defaults"));
        let g = game();
        let ts = g.transformers(&p);
        assert_eq!(ts.iter().map(|t| t.links).collect::<Vec<_>>(), g.mains(&w).iter().map(|m| m.links).collect::<Vec<_>>());
        assert!(ts.iter().all(|t| (p.r.0..=p.r.1).contains(&t.r)));
        assert!(ts.windows(2).any(|q| q[0].r != q[1].r));
        assert_eq!(ts, g.transformers(&p));
        // As founded, a unit serving any trip ends is rated to carry p's load, and one serving
        // none, as a street meeting a gate, carries nothing.
        let ends = g.trip_ends();
        assert!(g.city().gates().iter().all(|gate| ends[gate.entry.0] == 0.0 && ends[gate.exit.0] == 0.0));
        for t in &ts {
            let served = ends[t.links[0].0] + ends[t.links[1].0] > 0.0;
            assert!(if served { (t.load - p.load).abs() < 1e-12 } else { t.load == 0.0 });
        }
        assert!(ts.iter().any(|t| t.load == 0.0) && ts.iter().any(|t| t.load > 0.0));
        // Below rated load a unit runs cooler than the reference and outlives its normal life.
        let t = ts.iter().find(|t| t.load == p.load).expect("a unit serving trip ends");
        assert!(p.load < 1.0 && t.hot_spot() < p.aging.reference && t.life_years() > p.aging.life / YEAR);
        assert!((t.life_used(t.life_years()) - 1.0).abs() < 1e-12);
        // Steady by default, the day never enters: no shape, no day, and the oil and winding
        // time constants are the pack's, each unit's oil constant drawn over the pack's range.
        assert!(ts.iter().all(|t| t.shape.is_none() && t.day().is_none() && t.hours() == [t.load; 24]));
        assert!(ts.iter().all(|t| (p.tau_oil.0..=p.tau_oil.1).contains(&t.tau_oil) && t.tau_winding == p.tau_winding));
        assert!(ts.windows(2).any(|q| q[0].tau_oil != q[1].tau_oil));
        assert_eq!((p.cycle, p.peak_draw), (LoadCycle::Steady, PeakDraw::Median));
    }

    #[test]
    fn a_transformer_s_day_follows_its_block_s_trip_ends_by_hour_and_its_peak_may_be_drawn_from_doe_s_triangle() {
        let root = pack::repo_root().expect("repo root");
        let p = PowerDefaults::load(&root).expect("power defaults");
        let g = game();
        let steady = g.transformers(&p);
        let cycled = g.transformers(&PowerDefaults { cycle: LoadCycle::TripEndsByHour, ..p.clone() });
        let by_hour = g.trip_ends_by_hour();
        // The day's sum by hour is the day's trip ends, and the draws do not move with the cycle.
        let ends = g.trip_ends();
        assert!(by_hour.iter().zip(&ends).all(|(h, e)| (h.iter().sum::<f64>() - e).abs() < 1e-9 * (1.0 + e)));
        assert_eq!(
            steady.iter().map(|t| (t.r, t.tau_oil)).collect::<Vec<_>>(),
            cycled.iter().map(|t| (t.r, t.tau_oil)).collect::<Vec<_>>()
        );
        for (s, c) in steady.iter().zip(&cycled) {
            assert_eq!(s.links, c.links);
            if s.load == 0.0 {
                assert!(c.load == 0.0 && c.shape.is_none());
                continue;
            }
            // As founded, the busiest hour carries p's load and every other its share of it, so
            // the day peaks between the mean hour's steady hottest spot and the steady one, and
            // ages less than the steady unit at the same peak.
            let shape = c.shape.expect("a served unit's day is shaped");
            assert!((c.load - p.load).abs() < 1e-12 && shape.iter().copied().fold(0.0, f64::max) == 1.0);
            assert!(shape.iter().all(|h| (0.0..=1.0).contains(h)) && shape.iter().sum::<f64>() < 24.0);
            let day = c.day().expect("a day");
            assert_eq!(day.len(), 1440);
            let mean = c.hours().iter().sum::<f64>() / 24.0;
            assert!(c.hot_spot() < s.hot_spot() && c.hot_spot() > p.thermal.hot_spot(mean, c.r));
            assert!(c.aging_factor() < s.aging_factor() && c.life_years() > s.life_years());
            // A longer oil time constant damps the day further.
            let slow = Transformer { tau_oil: p.tau_oil.1, ..c.clone() };
            let quick = Transformer { tau_oil: p.tau_oil.0, ..c.clone() };
            assert!(slow.hot_spot() <= quick.hot_spot() && slow.aging_factor() <= quick.aging_factor());
        }
        // Under doe-triangle each served unit's peak is its own, within the triangle, and the
        // other draws still do not move.
        let drawn = g.transformers(&PowerDefaults { peak_draw: PeakDraw::DoeTriangle, ..p.clone() });
        let [lo, apex, hi] = p.triangle;
        assert!(lo < apex && apex < hi);
        let served: Vec<&Transformer> = drawn.iter().filter(|t| t.load > 0.0).collect();
        assert!(served.iter().all(|t| (lo..=hi).contains(&t.load)) && served.windows(2).any(|q| q[0].load != q[1].load));
        assert_eq!(steady.iter().map(|t| t.r).collect::<Vec<_>>(), drawn.iter().map(|t| t.r).collect::<Vec<_>>());
        assert_eq!(triangle(0.0, p.triangle), lo);
        assert!((triangle((apex - lo) / (hi - lo), p.triangle) - apex).abs() < 1e-12);
        assert!((triangle(1.0 - 1e-15, p.triangle) - hi).abs() < 1e-6);
        let n = 100_000;
        let mean = (0..n).map(|i| triangle((i as f64 + 0.5) / n as f64, p.triangle)).sum::<f64>() / n as f64;
        assert!((mean - (lo + apex + hi) / 3.0).abs() < 1e-6);
    }

    #[test]
    fn ttc_walkers_take_the_laws_values_the_driving_sets_relaxation_and_a_cap_at_its_drive() {
        let root = pack::repo_root().expect("repo root");
        let d = TtcDefaults::load(&root).expect("ttc defaults");
        assert_eq!(d.sets, ["data-analysis".to_owned(), "2000-body-force".to_owned()]);
        let t = d.ttc;
        assert_eq!((t.k, t.tau0, t.radius, t.relaxation), (1.5, 3.0, 0.1, 0.5));
        assert_eq!((d.speed.mean, d.speed.sd), (1.3, 0.3));
        assert!((t.cap - d.speed.mean / t.relaxation).abs() < 1e-12);
    }

    #[test]
    fn internal_capture_reads_both_peaks_the_proximity_lines_and_the_picked_pm_rates() {
        let root = pack::repo_root().expect("repo root");
        let d = CaptureDefaults::load(&root).expect("capture defaults");
        let c = &d.0;
        assert_eq!(c.set, "nchrp-684-2011");
        assert_eq!(c.pm.exit(Use::Office, Use::Retail), 0.2);
        assert_eq!(c.pm.enter(Use::Office, Use::Residential), 0.57);
        assert_eq!(c.pm.capped().enter[Use::Office as usize].iter().sum::<f64>(), 1.0);
        assert_eq!(c.am.exit(Use::Cinema, Use::Retail), 0.0, "the AM has no cinema");
        assert_eq!(c.screen.min_uses, 3);
        let ft = 0.3048;
        assert!((c.proximity.factor(Use::Office, Use::Retail, 1000.0 * ft) - 0.76).abs() < 1e-9);
        let codes: Vec<(&str, f64)> = c.pm_rates.iter().map(|r| (r.code.as_str(), r.entering)).collect();
        assert_eq!(codes, [("710", 0.17), ("820", 0.48), ("221", 0.61)]);
        let picks: Vec<&str> = c.pm_rates.iter().map(|r| r.entering_pick.as_str()).collect();
        assert_eq!(
            picks,
            ["montgomery-2024/e_710_weekday_pm_peak", "palm-beach-county-2022/e_820_weekday_pm_peak", "spokane-2025/e_221_weekday_pm_peak"]
        );
        // 600 flats make 234 trip ends in the PM peak hour, 61% of them entering.
        let t = d.pm_trips(&[(Use::Residential, 600.0)]).unwrap();
        assert!((t.enter[Use::Residential as usize] - 234.0 * 0.61).abs() < 1e-9);
        assert!(d.pm_trips(&[(Use::Hotel, 100.0)]).is_err());
    }

    #[test]
    fn density_production_reads_gamma_and_theta_and_sums_by_gamma() {
        let root = pack::repo_root().expect("repo root");
        let d = DensityDefaults::load(&root).expect("density defaults").0;
        assert_eq!(d.set, "nonlinear-iv-1988-1989");
        assert_eq!((d.gamma, d.theta), (1.036, (1.052, 0.01)));
        assert_eq!(d.production.elasticity, d.gamma);
    }

    #[test]
    fn the_quantitative_city_reads_berlins_pooled_estimates_per_second_and_the_papers_shares() {
        let root = pack::repo_root().expect("repo root");
        let m = ArswDefaults::load(&root).expect("arsw defaults").0;
        assert_eq!((m.epsilon, m.lambda, m.eta), (7.7143, 0.0657, 0.1444));
        assert!((m.nu * 60.0 - 0.0987).abs() < 1e-15 && (m.delta * 60.0 - 0.3594).abs() < 1e-15 && (m.rho * 60.0 - 0.7376).abs() < 1e-15);
        assert!((m.alpha - 0.8).abs() < 1e-15 && (m.beta - 0.75).abs() < 1e-15 && (m.mu - 0.75).abs() < 1e-15);
    }

    #[test]
    fn a_walker_crossing_between_junctions_waits_longer_on_a_busier_block() {
        let root = pack::repo_root().expect("repo root");
        let city = StarterCity::parse(&std::fs::read_to_string(root.join("starter-city.toml")).unwrap()).unwrap();
        let (meso, macro_) = (MesoDefaults::load(&root).unwrap(), MacroDefaults::load(&root).unwrap());
        let p = PedestrianGapDefaults::load(&root).expect("pedestrian gap defaults");
        let mut ws = midblock_waits(&city, &meso, &macro_, &p, busiest_hour(&city, &macro_));
        // Every link lies in one block, crossed at the street's width and the set's walking speed.
        let mut links: Vec<usize> = ws.iter().flat_map(|w| w.links.map(|l| l.0)).collect();
        links.sort();
        assert!(links.iter().enumerate().all(|(i, &l)| i == l), "{links:?}");
        let tc = city.grid.street_width() / p.speed + p.gap.start_up;
        assert!(ws.iter().all(|w| w.length == city.grid.street_width() && (w.critical_gap - tc).abs() < 1e-12 && w.flow > 0.0));
        ws.sort_by(|a, b| a.flow.total_cmp(&b.flow));
        // Equal flows summed in another order differ in their last bits, and so may their waits.
        assert!(ws.windows(2).all(|w| w[0].wait <= w[1].wait * (1.0 + 1e-12)));
        assert!(ws[0].wait > 0.0);
    }

    #[test]
    fn a_webster_plan_takes_its_rules_cycle_and_shares_it_by_flow_ratio() {
        let root = pack::repo_root().expect("repo root");
        let city = StarterCity::parse(&std::fs::read_to_string(root.join("starter-city.toml")).unwrap()).unwrap();
        let (meso, macro_) = (MesoDefaults::load(&root).unwrap(), MacroDefaults::load(&root).unwrap());
        let w = SignalDefaults::load(&root).expect("signal defaults").webster;
        let hour = busiest_hour(&city, &macro_);
        let p = webster_plan(&city, &meso, &macro_, &w, hour).expect("an undersaturated plan");
        let (s, c) = (&p.signals, city.signals.amber + city.signals.all_red);
        let y: f64 = p.flow_ratios.iter().sum();
        assert!(y > 0.0 && y < 1.0 && p.lost > 0.0 && p.lost < c, "{y} {}", p.lost);
        assert!((s.cycle - w.cycle(4.0 * p.lost, y).unwrap()).abs() < 1e-9);
        assert_eq!(p.flow_ratios[0], p.flow_ratios[2]);
        // Each phase's effective green, its green and change interval less its lost time, is
        // the same share of its flow ratio; north–south takes what the cycle leaves.
        let north_south = s.cycle - 2.0 * s.left_arrow - s.east_west_green - 4.0 * c;
        let effective = [s.left_arrow, s.east_west_green, s.left_arrow, north_south].map(|g| g + c - p.lost);
        let per = effective.iter().zip(&p.flow_ratios).map(|(e, y)| e / y).collect::<Vec<_>>();
        assert!(per.iter().all(|x| (x - (s.cycle - 4.0 * p.lost) / y).abs() < 1e-9), "{per:?}");
        // The level's amber and all-red follow each phase, and a saturating hour is refused.
        assert_eq!((s.amber, s.all_red), (city.signals.amber, city.signals.all_red));
        assert!(w.cycle(4.0 * p.lost, 1.0).is_none());
    }

    #[test]
    fn a_home_sends_the_qrfm_trucks_at_its_own_land_uses_rate() {
        let root = pack::repo_root().expect("repo root");
        let macro_ = MacroDefaults::load(&root).unwrap();
        let fleet = FleetDefaults::load(&root, &MicroDefaults::load(&root).unwrap()).unwrap();
        // Single-unit and combination destinations a household a day, each truck leaving again.
        assert!((fleet.ends.per_dwelling - 2.0 * (0.099 + 0.038)).abs() < 1e-12);
        let share = |code: &str| fleet.ends.per_dwelling / macro_.rate(code).unwrap().daily;
        assert!(share("221") > share("220") && share("220") > share("210") && share("210") > 0.02);
        assert!(share("221") < fleet.ends.share_130);
    }

    #[test]
    fn heavy_vehicles_drive_from_the_industrial_parks_and_the_homes_on_both_tiers() {
        let mut g = game();
        let shares = g.heavy_shares().to_vec();
        assert!(shares.iter().all(|s| (0.0..=1.0).contains(s)));
        // The park's trips and the homes' trucks reach every block, so every link carries some,
        // but most on the way to and from the park, whose share is several times a home's.
        let (least, most) = shares.iter().fold((f64::INFINITY, 0.0f64), |(a, b), &s| (a.min(s), b.max(s)));
        assert!(least > 0.0 && most > 0.1 && most > 2.0 * least, "heavy shares from {least:.3} to {most:.3}");
        g.set_speed(LENS_MAX_SPEED);
        g.set_view(middle(&g));
        run(&mut g, 600.0);
        let (heavy, metres) = (g.heavy_link_metres(), g.link_metres());
        assert!(heavy.iter().zip(&metres).all(|(&h, &m)| h >= 0.0 && h <= m + 1e-9));
        let (h, m): (f64, f64) = (heavy.iter().sum(), metres.iter().sum());
        assert!(h > 0.0 && h < 0.5 * m, "{h:.0} of {m:.0} m heavy");
        assert!(g.lens().micro().log().heavy_link_metres.iter().sum::<f64>() > 0.0, "no heavy vehicle drove on micro");
        let heavy_set = g.fleet.as_ref().unwrap().0;
        assert!(g.lens().micro().vehicles().iter().all(|v| v.heavy() == (*v.driver() == heavy_set)));
    }

    /// A view of the middle of the city: the junctions one block either side of its centre.
    fn middle(g: &Game) -> View {
        let all = View::all(g.lens().micro().graph());
        let c = [(all.min[0] + all.max[0]) / 2.0, (all.min[1] + all.max[1]) / 2.0];
        let r = g.city().grid.block + 1.0;
        View { min: [c[0] - r, c[1] - r], max: [c[0] + r, c[1] + r] }
    }

    #[test]
    fn a_lens_on_the_middle_of_the_city_keeps_every_vehicle() {
        let mut g = game();
        g.set_view(middle(&g));
        let inside = (0..g.city().grid.columns * g.city().grid.rows).count();
        let held = (0..g.lens().micro().graph().link_count()).filter(|&l| g.lens().is_inside(LinkId(l))).count();
        // The streets around the middle block, both ways, between the four junctions at its
        // corners.
        assert_eq!((inside, held), (16, 8));
        g.set_speed(LENS_MAX_SPEED);
        run(&mut g, 400.0);
        let micro = g.lens().micro().log();
        assert!(micro.inserted > 50 && micro.handed_off > 50, "{micro:?}");
        assert!(g.lens().exited() > 100.0, "{:.1} left", g.lens().exited());
        assert!(micro.min_gap > 0.0 && !micro.crossings.iter().any(|c| c.on_red));
    }

    #[test]
    fn moving_the_camera_keeps_every_vehicle() {
        let mut g = game();
        g.set_speed(LENS_MAX_SPEED);
        let (all, mid) = (View::all(g.lens().micro().graph()), middle(&g));
        let corner = View { min: all.min, max: [mid.min[0] + 1.0, mid.min[1] + 1.0] };
        for (n, view) in [mid, corner, all, mid, corner].into_iter().enumerate() {
            g.set_view(view);
            conserved(&g);
            run(&mut g, 60.0 * (n + 1) as f64);
        }
        assert!(g.lens().micro().log().min_gap > 0.0);
        assert!(g.lens().exited() > 100.0);
    }

    #[test]
    fn a_gate_sends_in_half_its_sites_trip_ends_at_their_land_use_s_share_of_the_hour() {
        let macro_ = MacroDefaults::load(&pack::repo_root().unwrap()).unwrap();
        let city = game().city().clone();
        let rate = |hour, side, street| {
            gate_rates(&city, &macro_, hour)[city.gates().iter().position(|g| g.side == side && g.street == street).unwrap()]
        };
        // West 1 is 600 dwellings of LU 210 at 9.43 trip ends each; ITE puts 6.5% of LU 210's
        // day at 7:00 and 8.9% at 16:00. South 1 is 1,125 of LU 221 at 4.54, 8.6% at 7:00.
        assert!((rate(7, city::Side::West, 1) - 600.0 * 9.43 / 2.0 * 0.065 / 3600.0).abs() < 1e-12);
        assert!((rate(16, city::Side::West, 1) - 600.0 * 9.43 / 2.0 * 0.089 / 3600.0).abs() < 1e-12);
        assert!((rate(7, city::Side::South, 1) - 1125.0 * 4.54 / 2.0 * 0.086 / 3600.0).abs() < 1e-12);
        // North 1 is 150,000 m² of LU 130 at 3.37 per 1,000 sq ft, which has no ITE shares and
        // takes NTS's all-purposes 12.9% at 08:00, and none at 02:00.
        let per_m2 = 3.37 / (1000.0 * 0.3048 * 0.3048);
        assert!((rate(8, city::Side::North, 1) - 150_000.0 * per_m2 / 2.0 * 0.129 / 3600.0).abs() < 1e-12);
        assert_eq!(rate(2, city::Side::North, 1), 0.0);
        let rates = gate_rates(&city, &macro_, 8);
        assert_eq!(rates.len(), 16);
        assert!(rates.iter().all(|&r| r > 0.0));
        // Housing peaks in the afternoon by ITE, so the city does too.
        assert_eq!(busiest_hour(&city, &macro_), 17);
    }

    #[test]
    fn a_block_sends_half_its_uses_trip_ends_from_its_four_kerbs_to_the_other_ends() {
        let macro_ = MacroDefaults::load(&pack::repo_root().unwrap()).unwrap();
        let city = game().city().clone();
        let ends = city.ends();
        let gates = city.gates();
        assert!(ends.iter().zip(&gates).all(|(e, g)| e.place == Place::Gate(*g)));
        let blocks = &ends[gates.len()..];
        let cells: Vec<Place> = (1..=3).flat_map(|r| (1..=3).map(move |c| Place::Block(c, r, Part::Whole))).collect();
        assert_eq!(blocks.iter().map(|e| e.place).collect::<Vec<_>>(), cells);
        // Each block's kerbs are four links of its own, none a gate's.
        let mut kerbs: Vec<LinkId> = blocks.iter().flat_map(|e| e.on.clone()).collect();
        assert!(blocks.iter().all(|e| e.on.len() == 4 && e.on == e.off && e.share == [0.25; 4]));
        kerbs.sort_by_key(|l| l.0);
        kerbs.dedup();
        assert_eq!(kerbs.len(), 36);
        assert!(!gates.iter().any(|g| kerbs.contains(&g.entry) || kerbs.contains(&g.exit)));
        // The middle block is 20,000 m² of LU 710 at 10.84 trip ends per 1,000 sq ft and
        // 2,500 m² GLA of LU 820 at 37.01, each at its ITE share at 08:00, 8.9% and 2.3%.
        let per_m2 = 1.0 / (1000.0 * 0.3048 * 0.3048);
        let want = (20_000.0 * 10.84 * 0.089 + 2_500.0 * 37.01 * 0.023) * per_m2 / 2.0 / 3600.0;
        let at = blocks.iter().position(|e| e.place == Place::Block(2, 2, Part::Whole)).unwrap() + gates.len();
        assert!((end_rates(&city, &macro_, 8)[at] - want).abs() < 1e-12);
        // No trip starts and ends at the same end, and the blocks' trips reach the gates.
        let trips = city_trips(&city, &macro_, 8);
        let end_of = |l: LinkId| ends.iter().position(|e| e.on.contains(&l) || e.off.contains(&l)).unwrap();
        assert!(trips.iter().all(|t| end_of(t.origin) != end_of(t.destination)));
        assert!(trips.iter().any(|t| end_of(t.origin) >= gates.len() && end_of(t.destination) < gates.len()));
    }

    #[test]
    fn a_block_lies_between_four_junctions_with_one_size_and_a_rated_land_use() {
        let root = pack::repo_root().unwrap();
        let text = std::fs::read_to_string(root.join("starter-city.toml")).unwrap();
        let swap = |old: &str, new: &str| StarterCity::parse(&text.replacen(old, new, 1));
        assert!(swap("column = 1\nrow = 1", "column = 0\nrow = 1").is_err());
        assert!(swap("column = 1\nrow = 1", "column = 4\nrow = 1").is_err());
        assert!(swap("column = 1\nrow = 1", "column = 1\nrow = 4").is_err());
        assert!(swap("floor_area = 20000.0", "floor_area = 20000.0\ndwellings = 1.0").is_err());
        assert!(swap("leasable_area = 2500.0", "leasable_area = -1.0").is_err());
        let macro_ = MacroDefaults::load(&root).unwrap();
        assert!(macro_.check(&swap("leasable_area = 2500.0", "floor_area = 2500.0").unwrap()).is_err());
    }

    #[test]
    fn the_quantitative_city_prices_every_block_and_the_offices_land_the_dearest() {
        let root = pack::repo_root().unwrap();
        let m = ArswDefaults::load(&root).unwrap().0;
        let city = game().city().clone();
        let v = block_values(&city, &m, &BlockTimes::load(&root).unwrap().times(&city).unwrap()).unwrap();
        let cells: Vec<(usize, usize)> = (1..=3).flat_map(|r| (1..=3).map(move |c| (c, r))).collect();
        assert_eq!(v.iter().map(|b| (b.column, b.row)).collect::<Vec<_>>(), cells);
        assert!((v.iter().map(|b| b.residents).sum::<f64>() - 1.0).abs() < 1e-9);
        assert!((v.iter().map(|b| b.workers).sum::<f64>() - 1.0).abs() < 1e-9);
        // The middle block has offices and a shopping centre and no dwellings; the one north of
        // it both.
        let at = |c, r| v.iter().find(|b| (b.column, b.row) == (c, r)).unwrap();
        assert!(at(2, 2).floor_price.is_none() && at(2, 2).commercial_price.is_some());
        assert!(at(2, 3).floor_price.is_some() && at(2, 3).commercial_price.is_some());
        assert!(at(1, 1).commercial_price.is_none() && at(1, 1).workers == 0.0);
        let mean = |x: Vec<f64>| x.iter().sum::<f64>() / x.len() as f64;
        assert!((mean(v.iter().map(|b| b.land_rent).collect()) - 1.0).abs() < 1e-9);
        assert!((mean(v.iter().filter_map(|b| b.floor_price).collect()) - 1.0).abs() < 1e-9);
        let dearest = v.iter().max_by(|a, b| a.land_rent.total_cmp(&b.land_rent)).unwrap();
        assert_eq!((dearest.column, dearest.row), (2, 2));
    }

    #[test]
    fn the_blocks_are_apart_by_the_busiest_hour_s_drive_as_every_trip_drives() {
        let root = pack::repo_root().unwrap();
        let t = BlockTimes::load(&root).unwrap();
        // Berlin's median 0.916 minutes from a block to itself.
        assert!(t.driving == Some(1.0) && (t.own - 0.916 * 60.0).abs() < 1e-12, "{}", t.own);
        let city = game().city().clone();
        let (times, walking) = (t.times(&city).unwrap(), BlockTimes { driving: None, ..t.clone() }.times(&city).unwrap());
        let cells = block_cells(&city);
        for (i, a) in cells.iter().enumerate() {
            assert_eq!((times[i][i], walking[i][i]), (t.own, t.own));
            for (j, b) in cells.iter().enumerate().filter(|&(j, _)| j != i) {
                let blocks = a.0.abs_diff(b.0) + a.1.abs_diff(b.1);
                assert!((walking[i][j] - blocks as f64 * city.grid.block / t.walk).abs() < 1e-9);
                assert!(times[i][j].is_finite() && times[i][j] > 0.0, "{a:?} to {b:?}");
            }
        }
        // The drive is the busiest hour's route at its arcs' costs: a route between the
        // farthest blocks costs more than one between neighbours.
        let far = |i: usize, j: usize| cells[i].0.abs_diff(cells[j].0) + cells[i].1.abs_diff(cells[j].1);
        let mean_at = |k: usize| {
            let x: Vec<f64> = (0..cells.len())
                .flat_map(|i| (0..cells.len()).map(move |j| (i, j)))
                .filter(|&(i, j)| far(i, j) == k)
                .map(|(i, j)| times[i][j])
                .collect();
            x.iter().sum::<f64>() / x.len() as f64
        };
        assert!(mean_at(4) > mean_at(1), "{} against {}", mean_at(4), mean_at(1));
        // walking is offered for a trial, and any other value refused.
        let (_, mut defaults) = traffic_design(&root).unwrap();
        let c = defaults.entries.iter_mut().find(|c| c.id == "arsw-travel-time").unwrap();
        c.value = toml::Value::String("walking".into());
        assert!(!binding::game_block_by_mode_share(&defaults).unwrap());
        let c = defaults.entries.iter_mut().find(|c| c.id == "arsw-travel-time").unwrap();
        c.value = toml::Value::String("cycling".into());
        assert!(binding::game_block_by_mode_share(&defaults).is_err());
    }

    #[test]
    fn new_floor_pays_for_its_land_only_on_the_blocks_priced_over_break_even() {
        let root = pack::repo_root().unwrap();
        let p = ProFormaDefaults::load(&root).expect("pro forma defaults").0;
        let year = 365.25 * 86400.0;
        assert_eq!((p.value_over_cost, p.profit, p.fees, p.cost_timing), (1.34, 0.2, 0.12, 0.4));
        assert!((p.finance_rate * year - 0.0809).abs() < 1e-15 && (p.build_period / year - 21.7 / 12.0).abs() < 1e-12);
        // The finance rate, the build period and the cost timing are picks within the bands the
        // pack exports, and a pick outside one is refused.
        let (_, mut defaults) = traffic_design(&root).unwrap();
        let ulm = pack::load(&root.join("packs/urban-land-markets.json")).unwrap();
        let rate = defaults.entries.iter_mut().find(|c| c.id == "pro-forma-finance-rate").unwrap();
        rate.value = toml::Value::Float(9.0);
        let refused = binding::game_pro_forma(&ulm, &defaults).unwrap_err();
        assert!(refused.contains("outside"), "{refused}");
        // The stages around the build period are read from the pack, and play prices neither.
        let st = binding::game_pro_forma_stages(&ulm).unwrap();
        let month = year / 12.0;
        assert!((st.approval.0 / month - 3.7).abs() < 1e-12 && (st.approval.1 / month - 8.4).abs() < 1e-12);
        assert!((st.lease_up_to_half / month - 3.0).abs() < 1e-12 && (st.lease_up_to_nine_tenths / month - 12.0).abs() < 1e-12);
        assert_eq!(st.sources.len(), 3);
        let m = ArswDefaults::load(&root).unwrap().0;
        let times = BlockTimes::load(&root).unwrap().times(game().city()).unwrap();
        for b in block_values(game().city(), &m, &times).unwrap() {
            let (homes, work) = b.residuals(&p);
            assert_eq!(homes.is_some(), b.floor_price.is_some());
            assert_eq!(work.is_some(), b.commercial_price.is_some());
            for (r, x) in [(homes, b.floor_price), (work, b.commercial_price)] {
                if let (Some(r), Some(x)) = (r, x) {
                    assert_eq!(r > 0.0, x > p.break_even(), "({}, {})", b.column, b.row);
                }
            }
        }
    }

    #[test]
    fn development_grows_each_quarter_of_a_block_cut_both_ways_alike() {
        let root = pack::repo_root().unwrap();
        let d = DevelopmentDefaults::load(&root).expect("development defaults");
        let mut city = game().city().clone();
        let cross: Vec<Segment> = [([4, 5], [4, 6]), ([4, 6], [4, 7]), ([3, 6], [4, 6]), ([4, 6], [5, 6])]
            .into_iter()
            .map(|(p, q)| Segment::new(p, q).unwrap())
            .collect();
        assert_eq!(city.build_refusal(&cross), None);
        city.open(&cross);
        let homes = |demand: &Demand| {
            demand
                .blocks
                .iter()
                .filter(|b| (b.column, b.row) == (2, 3))
                .filter_map(|b| b.dwellings.map(|x| (b.part, x)))
                .collect::<Vec<_>>()
        };
        let before = homes(&city.demand);
        assert_eq!(before.len(), 4);
        let (demand, grown) = d.develop(&city).unwrap();
        assert!(grown.iter().any(|g| (g.column, g.row, g.living) == (2, 3, true)), "{grown:?}");
        let workers = StarterCity { demand: Demand { workers: demand.workers, ..city.demand.clone() }, ..city.clone() };
        let share = d.growths(d.values(&workers).unwrap().iter().find(|b| (b.column, b.row) == (2, 3)).unwrap()).0;
        assert!(share > 0.0);
        let after = homes(&demand);
        assert!(after.iter().zip(&before).all(|(a, b)| a.0 == b.0 && a.1 == (b.1 * (1.0 + share)).ceil()), "{before:?} {after:?}");
    }

    #[test]
    fn development_grows_the_mixed_blocks_homes_until_new_floor_no_longer_pays() {
        let root = pack::repo_root().unwrap();
        let d = DevelopmentDefaults::load(&root).expect("development defaults");
        let year = 365.25 * 86400.0;
        assert!(d.round == year && (d.elasticity - 0.042).abs() < 1e-15, "{}", d.elasticity);
        let mut city = game().city().clone();
        let (demand, grown) = d.develop(&city).unwrap();
        assert_eq!(grown, vec![Growth { column: 2, row: 3, living: true, work: false }]);
        let homes = |demand: &Demand| demand.blocks.iter().filter(|b| (b.column, b.row) == (2, 3)).find_map(|b| b.dwellings);
        assert_eq!((homes(&city.demand), homes(&demand)), (Some(120.0), Some(121.0)));
        // With no workers from outside, a block's share falls round by round as its price comes
        // down to break-even; at a decade's elasticity a round, the rounds stop.
        let held = DevelopmentDefaults { elasticity: 0.42, growth: 0.0, ..d.clone() };
        let mixed = |d: &DevelopmentDefaults, c: &StarterCity| {
            d.growths(d.values(c).unwrap().iter().find(|b| (b.column, b.row) == (2, 3)).unwrap()).0
        };
        let first = mixed(&held, &city);
        assert!(first > 0.0 && mixed(&held, &StarterCity { demand: held.develop(&city).unwrap().0, ..city.clone() }) < first);
        let d = held;
        let mut rounds = 0;
        loop {
            let (demand, grown) = d.develop(&city).unwrap();
            if grown.is_empty() {
                break;
            }
            city.demand = demand;
            rounds += 1;
            assert!(rounds < 20, "development did not stop");
        }
        assert!(d.values(&city).unwrap().iter().all(|b| {
            let (homes, work) = b.residuals(&d.pro_forma);
            homes.into_iter().chain(work).all(|r| r <= 0.0)
        }));
    }

    #[test]
    fn workers_grown_from_outside_raise_every_price_and_bring_back_the_rounds_new_floor_paid_nowhere() {
        let root = pack::repo_root().unwrap();
        let d = DevelopmentDefaults::load(&root).unwrap();
        assert!((d.growth - 0.0097).abs() < 1e-15 && !d.open, "{}", d.growth);
        let mut city = game().city().clone();
        assert_eq!(city.demand.workers, 1.0);
        // As founded, the city is priced against its own means, as block_values prices it.
        let founded = d.values(&city).unwrap();
        assert_eq!(founded, block_values(&city, &d.arsw, &d.times.times(&city).unwrap()).unwrap());
        // On the same floor, more workers leave every share and raise every price alike.
        let grown = StarterCity { demand: Demand { workers: 1.21, ..city.demand.clone() }, ..city.clone() };
        let level = 1.21f64.powf(d.arsw.price_in_workers());
        for (a, b) in founded.iter().zip(&d.values(&grown).unwrap()) {
            assert_eq!((a.residents, a.workers), (b.residents, b.workers));
            assert!((a.land_rent * level - b.land_rent).abs() < 1e-9);
            assert!((a.floor_price.unwrap_or(0.0) * level - b.floor_price.unwrap_or(0.0)).abs() < 1e-9);
        }
        // Each round grows the workers, and floor for work, which pays nowhere as founded, comes
        // to pay as they grow, and new homes spread past the mixed block.
        let (mut quiet, mut work, mut spread) = (false, false, false);
        for round in 1..=20 {
            let (demand, grown) = d.develop(&city).unwrap();
            assert!((demand.workers - 1.0097f64.powi(round)).abs() < 1e-9);
            quiet |= round == 1 && !grown.iter().any(|g| g.work);
            work |= quiet && grown.iter().any(|g| g.work);
            spread |= grown.iter().any(|g| g.living && (g.column, g.row) != (2, 3));
            city.demand = demand;
        }
        assert!(quiet && work && spread);
        let text = std::fs::read_to_string(root.join("starter-city.toml")).unwrap();
        assert!(StarterCity::parse(&text.replacen("[demand]", "[demand]\nworkers = 0.0", 1)).is_err());
    }

    #[test]
    fn the_open_city_prices_its_founding_as_the_closed_one_and_draws_workers_to_new_floor() {
        let root = pack::repo_root().unwrap();
        let mut city = game().city().clone();
        let closed = DevelopmentDefaults::load(&root).unwrap();
        let open = closed.clone().open(&city).unwrap();
        let ((was, held), (now, drawn)) = (closed.priced(&city).unwrap(), open.priced(&city).unwrap());
        assert_eq!(held, 1.0);
        assert!((drawn - 1.0).abs() < 1e-9, "{drawn}");
        for (a, b) in was.iter().zip(&now) {
            for (x, y) in [(a.floor_price, b.floor_price), (a.commercial_price, b.commercial_price), (Some(a.land_rent), Some(b.land_rent))]
            {
                assert_eq!(x.is_some(), y.is_some());
                assert!((x.unwrap_or(0.0) - y.unwrap_or(0.0)).abs() < 1e-9, "({}, {})", a.column, a.row);
            }
        }
        // The new floor draws workers from the wider economy, and once floor for work is built
        // they raise the mixed block's price of a dwelling's floor above the closed city's on
        // the same floor holding the workers it was founded with; the rounds' regional growth,
        // which the open city does not take, is set aside.
        let mut rounds = 0;
        loop {
            let (demand, grown) = closed.develop(&city).unwrap();
            city.demand = demand;
            rounds += 1;
            assert!(rounds < 20, "floor for work never paid");
            if grown.iter().any(|g| g.work) {
                break;
            }
        }
        let price = |v: &[BlockValue]| v.iter().find(|b| (b.column, b.row) == (2, 3)).and_then(|b| b.floor_price).unwrap();
        let (opened, drawn) = open.priced(&city).unwrap();
        let founded = StarterCity { demand: Demand { workers: 1.0, ..city.demand.clone() }, ..city.clone() };
        let (kept, _) = closed.priced(&founded).unwrap();
        assert!(drawn > 1.0, "{drawn}");
        assert!(price(&opened) > price(&kept), "{} {}", price(&opened), price(&kept));
    }

    #[test]
    fn heat_takes_the_day_s_mean_walk_and_ride_per_person_trip_for_each_commute() {
        let root = pack::repo_root().unwrap();
        let h = HeatDefaults::load(&root).unwrap();
        let g = Game::load(&root).unwrap();
        let a = g.active_health(&h).expect("the game splits its trips");
        let (mut persons, mut walked, mut cycled) = (0.0, 0.0, 0.0);
        for hour in 0..24 {
            let t = g.travel(hour);
            (persons, walked, cycled) = (persons + t.persons * 3600.0, walked + t.walking * 3600.0, cycled + t.cycling * 3600.0);
        }
        let week = 7.0 * 86_400.0;
        assert!((a.persons - persons).abs() < 1e-6);
        assert!((a.walking - walked / persons * 5.7 / week).abs() < 1e-12 && (a.cycling - cycled / persons * 5.7 / week).abs() < 1e-12);
        assert_eq!((a.walking_off, a.cycling_off), (h.walking.risk_reduction(a.walking), h.cycling.risk_reduction(a.cycling)));
        assert!(a.walking_off > 0.0 && a.cycling_off > 0.0);
    }

    #[test]
    fn nobody_walks_or_cycles_to_work_in_play_so_heat_finds_no_benefit_in_the_commute() {
        let root = pack::repo_root().unwrap();
        let h = HeatDefaults::load(&root).unwrap();
        assert_eq!((h.set.as_str(), h.commutes), ("kahlmeier-2017", 5.7));
        let (d, city) = (DevelopmentDefaults::load(&root).unwrap(), game().city().clone());
        let times = d.times.times(&city).unwrap();
        let commutes = block_commutes(&city, &d.arsw, &times).unwrap();
        assert!((commutes.iter().flatten().sum::<f64>() - 1.0).abs() < 1e-9);
        let n = commutes.len();
        // In play every trip drives: the person trip baseline gives walking and biking none.
        let walk_bike = PersonTripDefaults::load(&root).unwrap().baseline.walk_bike;
        assert_eq!(walk_bike, 0.0);
        let walked = h.commute_activity(&commutes, &vec![vec![walk_bike; n]; n], &times);
        assert!(walked.iter().all(|&w| w == 0.0));
        assert!(walked.iter().all(|&w| h.walking.risk_reduction(w) == 0.0 && h.cycling.risk_reduction(w) == 0.0));
        // Were every commute walked, 168 min a week, HEAT's reference volume, would take 0.11
        // off the risk: 5.7 walks of 168/5.7 min.
        let walk = vec![vec![168.0 / 5.7 * 60.0; n]; n];
        let walked = h.commute_activity(&commutes, &vec![vec![1.0; n]; n], &walk);
        for (i, &w) in walked.iter().enumerate() {
            match commutes[i].iter().sum::<f64>() > 0.0 {
                true => assert!((h.walking.risk_reduction(w) - 0.11).abs() < 1e-9, "{i}: {w}"),
                false => assert_eq!(w, 0.0),
            }
        }
        // Were every commute cycled, 100 min a week, HEAT's cycling reference volume, would take
        // 0.10 off the risk: 5.7 rides of 100/5.7 min.
        let ride = vec![vec![100.0 / 5.7 * 60.0; n]; n];
        let cycled = h.commute_activity(&commutes, &vec![vec![1.0; n]; n], &ride);
        for (i, &c) in cycled.iter().enumerate().filter(|&(i, _)| commutes[i].iter().sum::<f64>() > 0.0) {
            assert!((h.cycling.risk_reduction(c) - 0.10).abs() < 1e-9, "{i}: {c}");
        }
    }

    #[test]
    fn a_permit_stops_development_at_the_floor_it_lets_a_block_hold() {
        let root = pack::repo_root().unwrap();
        let d = DevelopmentDefaults::load(&root).unwrap();
        let text = std::fs::read_to_string(root.join("starter-city.toml")).unwrap();
        assert!(StarterCity::parse(&text).unwrap().demand.permit.is_none(), "the level sets no permit");
        let with = |permit: &str| StarterCity::parse(&format!("{text}\n[demand.permit]\n{permit}\n"));
        assert!(with("dwellings = -1.0").is_err());
        assert!(with("floor_area = 1.0\nheight = 1.0").is_err());
        // At a decade's elasticity a round, the mixed block's 120 flats grow round by round,
        // then by less than their share to the permit's 150, and no further, though new floor
        // there still pays; the rounds go on while offices still pay.
        let d = DevelopmentDefaults { elasticity: 0.42, growth: 0.0, ..d };
        let mut city = with("dwellings = 150.0").unwrap();
        let homes = |demand: &Demand| demand.blocks.iter().filter(|b| (b.column, b.row) == (2, 3)).find_map(|b| b.dwellings);
        let mut held = vec![homes(&city.demand).unwrap()];
        loop {
            let (demand, grown) = d.develop(&city).unwrap();
            if grown.is_empty() {
                break;
            }
            city.demand = demand;
            held.push(homes(&city.demand).unwrap());
            assert!(held.len() < 20, "development did not stop");
        }
        held.dedup();
        assert!(held.len() > 2 && held[0] == 120.0 && *held.last().unwrap() == 150.0, "{held:?}");
        assert!(held.windows(2).all(|w| w[1] > w[0]), "{held:?}");
        let mixed = d.values(&city).unwrap().into_iter().find(|b| (b.column, b.row) == (2, 3)).unwrap();
        assert!(mixed.residuals(&d.pro_forma).0.unwrap() > 0.0);
        // The flats blocks already hold more than the permit, and keep it.
        assert!(city.demand.blocks.iter().filter(|b| b.dwellings == Some(240.0)).count() == 6);
    }

    #[test]
    fn lines_are_charged_the_hcm_control_delay_and_refused_if_the_pack_s_differs() {
        let root = pack::repo_root().unwrap();
        let (mut td, defaults) = traffic_design(&root).unwrap();
        let (id, delay) = binding::game_control_delay(&td, &defaults).unwrap().expect("the game charges the HCM control delay");
        assert_eq!((id.as_str(), delay), ("arrival-type-3", ControlDelay { k: 0.5, filtering: 1.0, period: 900.0 }));
        let hcm = td.models.iter_mut().find(|m| m.node == binding::HCM_CONTROL_DELAY_NODE).unwrap();
        let set = hcm.parameter_sets.iter_mut().find(|s| s.id == "arrival-type-3").unwrap();
        set.parameters.iter_mut().find(|p| p.name == "f_pa_at_3").unwrap().value = Some(0.93);
        let refused = binding::game_control_delay(&td, &defaults).unwrap_err();
        assert!(refused.contains("progression factor"), "{refused}");
    }

    #[test]
    fn movements_turning_across_a_walked_crossing_lose_capacity_and_through_movements_keep_it() {
        let root = pack::repo_root().unwrap();
        let (meso_d, macro_) = (MesoDefaults::load(&root).unwrap(), MacroDefaults::load(&root).unwrap());
        let city = StarterCity::parse(&std::fs::read_to_string(root.join("starter-city.toml")).unwrap()).unwrap();
        let (id, _) = macro_.pedestrian_turns.as_ref().expect("the game prices pedestrians at turns");
        assert_eq!(id, "hcm-2000");
        let walked = meso_city(&city, &meso_d, &macro_, 8);
        let bare = meso_city(&city, &meso_d, &MacroDefaults { pedestrian_turns: None, ..macro_.clone() }, 8);
        let (a, _) = route(&walked, &city_trips(&city, &macro_, 8), macro_.bpr.1);
        let g = walked.graph();
        let heading = |l: LinkId| {
            let (p, q) = (g.junction(g.link(l).from).position, g.junction(g.link(l).to).position);
            (q[1] - p[1]).atan2(q[0] - p[0])
        };
        // Through movements, open only while the crossing ahead is not walked, keep their
        // capacity; every right and left turn across a walked crossing loses some, a left that
        // gives way less for the vehicles screening it.
        let (mut rights, mut lefts) = (Vec::new(), Vec::new());
        for (x, y) in assign::arcs_at(&walked, &a.flows).iter().zip(assign::arcs_at(&bare, &a.flows)) {
            let Some(to) = x.to else { continue };
            let (f, turn) = (x.capacity / y.capacity, (heading(to) - heading(x.link)).sin());
            let gives_way = walked.movements(x.link).iter().find(|m| m.to == to).unwrap().yields.is_some();
            if turn.abs() < 0.5 {
                assert_eq!(f, 1.0, "the through movement from {:?} to {to:?}", x.link);
            } else if turn < 0.0 {
                assert!(!gives_way);
                rights.push(f);
            } else {
                assert!(gives_way);
                lefts.push(f);
            }
        }
        let range = |v: &[f64]| (v.iter().copied().fold(f64::INFINITY, f64::min), v.iter().copied().fold(0.0, f64::max));
        let ((r0, r1), (l0, l1)) = (range(&rights), range(&lefts));
        assert!(r0 > 0.75 && r1 < 0.95 && l0 > 0.85 && l1 < 1.0, "rights {r0:.3} to {r1:.3}, lefts {l0:.3} to {l1:.3}");
        // Every crossing carries walkers, over the start of a link out of a junction.
        let crosswalks = crosswalks(&city, &macro_.walkers);
        assert!(crosswalks
            .iter()
            .all(|(_, c)| c.pedestrians > 0.0 && c.walked == macro_.walkers.walk + 18.0 / macro_.walkers.clearance_speed));
    }

    #[test]
    fn play_splits_the_trips_by_mode_and_a_cordon_charge_cuts_those_driving_in() {
        let root = pack::repo_root().unwrap();
        let mut g = Game::load(&root).unwrap();
        let sum = |t: &[Trips]| t.iter().map(|t| t.rate).sum::<f64>();
        let (split, ite) = g.trips_in(g.hour);
        let ratio = sum(split) / sum(ite);
        assert!(ratio > 0.5 && ratio < 1.0, "{ratio}");
        assert!((g.end_rates().iter().sum::<f64>() - sum(split)).abs() < 1e-9);
        let (a, at) = g.assignment();
        assert_eq!(at, 0.0);
        let arcs = assign::arcs_at(g.lens().meso(), &a.flows);
        let out: f64 = arcs.iter().zip(&a.flows).filter(|(arc, _)| arc.to.is_none()).map(|(_, f)| f).sum();
        assert!((out - sum(split)).abs() < 1e-9, "the routes in effect are the split trips'");
        assert_eq!(g.split_at(g.hour, &g.settled_flows()).unwrap(), g.trips_in(g.hour).0, "at the settled flows, the split in play");
        let (congested, empty) = (sum(&g.split_at(g.hour, &a.flows).unwrap()), sum(&g.split_at(g.hour, &[]).unwrap()));
        assert!(congested <= empty + 1e-9, "slower streets drive no more: {congested} against {empty}");
        let core = vec![(2, 2)];
        let kerbs = g.city().kerbs(2, 2);
        let inward = |g: &Game| g.trips_in(g.hour).0.iter().filter(|t| kerbs.contains(&t.destination)).map(|t| t.rate).sum::<f64>();
        let free = inward(&g);
        let walked = |g: &Game| (0..24).map(|h| g.travel(h).walking).sum::<f64>();
        let driven = |g: &Game| (0..24).map(|h| g.travel(h).driving).sum::<f64>();
        let (before, persons, drove) = (walked(&g), g.travel(g.hour).persons, driven(&g));
        assert!(before > 0.0 && persons > 0.0 && drove > 0.0);
        g.set_cordon(Cordon { blocks: core.clone(), charge: 4.0 }).unwrap();
        assert!(inward(&g) < free, "{} against {free}", inward(&g));
        assert!(walked(&g) > before && g.travel(g.hour).persons == persons, "a charge walks more of the same people");
        assert!(driven(&g) < drove, "a charge drives less: {} against {drove}", driven(&g));
        let c = CordonDefaults::load(&root).unwrap();
        assert_eq!((c.days, c.year), (250.0, 1990));
        let crossing: f64 = (0..24).map(|h| g.crossing_in(h) * 3600.0).sum();
        assert!(crossing > 0.0 && g.crossing_in(g.hour) <= inward(&g) + 1e-12);
        assert!((g.cordon_takings(&c) - 4.0 * crossing * 250.0).abs() < 1e-6);
        assert_eq!(g.cordon(), Some(&Cordon { blocks: core.clone(), charge: 4.0 }));
        assert!(g.set_cordon(Cordon { blocks: vec![(9, 9)], charge: 1.0 }).is_err());
        assert!(g.set_cordon(Cordon { blocks: core.clone(), charge: -1.0 }).is_err());
        let city = g.city().clone();
        let mut unsplit = Game::new(
            &city,
            MicroDefaults::load(&root).unwrap(),
            &MesoDefaults::load(&root).unwrap(),
            &MacroDefaults::load(&root).unwrap(),
        );
        assert_eq!(unsplit.trips_in(3).0, unsplit.trips_in(3).1);
        assert!(unsplit.set_cordon(Cordon { blocks: core, charge: 1.0 }).is_err());
        assert!(unsplit.split_at(3, &[]).is_err());
        assert_eq!(unsplit.cordon_takings(&c), 0.0);
        assert_eq!(unsplit.travel(3), Travel::default());
    }

    #[test]
    fn a_grown_demand_sends_more_in_and_reassigns_at_once() {
        let root = pack::repo_root().unwrap();
        let macro_ = MacroDefaults::load(&root).unwrap();
        let fleet = FleetDefaults::load(&root, &MicroDefaults::load(&root).unwrap()).unwrap();
        let mut g = Game::load(&root).unwrap();
        let mut demand = g.city().demand.clone();
        for b in demand.blocks.iter_mut() {
            b.dwellings = b.dwellings.map(|x| 2.0 * x);
        }
        let before: f64 = g.end_rates().iter().sum();
        g.set_demand(demand.clone(), &macro_, Some(&fleet)).unwrap();
        assert!(g.end_rates().iter().sum::<f64>() > before);
        // The old assignments are dropped, and this hour's trips, now the new, are routed at once.
        assert!(g.pending.iter().any(|p| p.hour == g.hour) && g.pending.len() <= 2, "{}", g.pending.len());
        demand.blocks[0].land_use = "999".into();
        assert!(g.set_demand(demand, &macro_, None).is_err());
    }

    #[test]
    fn a_site_needs_one_size_a_street_on_its_side_a_distance_and_a_rated_land_use() {
        let root = pack::repo_root().unwrap();
        let text = std::fs::read_to_string(root.join("starter-city.toml")).unwrap();
        let swap = |old: &str, new: &str| StarterCity::parse(&text.replacen(old, new, 1));
        assert!(swap("dwellings = 600.0", "dwellings = 600.0\nfloor_area = 1.0").is_err());
        assert!(swap("dwellings = 600.0", "dwellings = 0.0").is_err());
        assert!(swap("street = 1", "street = 5").is_err());
        assert!(swap("distance = 1500.0", "distance = -1.0").is_err());
        assert!(swap("distance = 1500.0\n", "").is_err());
        let macro_ = MacroDefaults::load(&root).unwrap();
        assert!(macro_.check(&swap("land_use = \"210\"", "land_use = \"710\"").unwrap()).is_err());
        assert!(macro_.check(&swap("dwellings = 600.0", "floor_area = 600.0").unwrap()).is_err());
        assert!(macro_.check(&swap("", "").unwrap()).is_ok());
    }

    #[test]
    fn the_city_s_trips_are_routed_to_equilibrium_and_all_reach_their_ends() {
        let g = game();
        let (a, at) = g.assignment();
        assert_eq!(at, 0.0);
        assert!(a.relative_gap < ASSIGNMENT_CONVERGENCE.relative_gap, "gap {} after {}", a.relative_gap, a.iterations);
        let arcs = assign::arcs_at(g.lens().meso(), &a.flows);
        let out: f64 = arcs.iter().zip(&a.flows).filter(|(arc, _)| arc.to.is_none()).map(|(_, f)| f).sum();
        let demand: f64 = g.end_rates().iter().sum();
        assert!((out - demand).abs() < 1e-9, "{out} leaving against {demand} entering");
        assert!(g.end_rates().len() > g.gate_rates().len(), "the blocks send and take trips too");
        let worst = arcs.iter().zip(&a.flows).map(|(arc, f)| f / arc.capacity).fold(0.0, f64::max);
        // The level's demand fits its capacity: no movement is asked to carry more than it can.
        assert!(worst > 0.0 && worst < 1.0, "busiest movement at v/c {worst:.3}");
    }

    /// The starter city with its game starting `minutes` before `hour`.
    fn game_before(hour: f64, minutes: f64) -> Game {
        game_before_seeded(hour, minutes, LENS_SEED)
    }

    /// As [`game_before`], the lens drawing its routes from `seed`.
    fn game_before_seeded(hour: f64, minutes: f64, seed: u64) -> Game {
        let root = pack::repo_root().unwrap();
        let mut city = StarterCity::parse(&std::fs::read_to_string(root.join("starter-city.toml")).unwrap()).unwrap();
        city.demand.starts_at = hour - minutes / 60.0;
        let (micro, meso, macro_) =
            (MicroDefaults::load(&root).unwrap(), MesoDefaults::load(&root).unwrap(), MacroDefaults::load(&root).unwrap());
        Game::with_seed(&city, micro, &meso, &macro_, seed)
    }

    #[test]
    fn demand_follows_the_hour_of_day_and_is_assigned_again_as_it_turns() {
        let mut g = game_before(17.0, 2.0);
        let macro_ = MacroDefaults::load(&pack::repo_root().unwrap()).unwrap();
        assert_eq!(g.gate_rates(), gate_rates(g.city(), &macro_, 16));
        assert!(g.demand() < 1.0);
        g.set_speed(10.0);
        run(&mut g, 119.0);
        assert_eq!(g.assignment().1, 0.0);
        run(&mut g, 121.0);
        // 17:00 is the city's busiest hour: each gate sends its sites' trips in it.
        assert_eq!(g.demand(), 1.0);
        assert_eq!(g.gate_rates(), gate_rates(g.city(), &macro_, 17));
        // Within a step: two minutes before 17:00 is not a whole number of steps in floating point.
        assert!((g.assignment().1 - 120.0).abs() <= MICRO_STEP + 1e-6, "assigned at {}", g.assignment().1);
        let out: f64 = assign::arcs_at(g.lens().meso(), &g.assignment().0.flows)
            .iter()
            .zip(&g.assignment().0.flows)
            .filter(|(arc, _)| arc.to.is_none())
            .map(|(_, f)| f)
            .sum();
        let busiest: f64 = city_trips(g.city(), &macro_, 17).iter().map(|t| t.rate).sum();
        assert!((out - busiest).abs() < 1e-9, "{out} leaving against {busiest} at the busiest hour");
    }

    #[test]
    fn the_game_clock_counts_from_the_level_s_start_and_wraps_at_midnight() {
        let mut g = game_before(24.0, 1.0);
        assert!((g.time_of_day() - (24.0 * 3600.0 - 60.0)).abs() < 1e-6);
        g.set_speed(10.0);
        run(&mut g, 61.0);
        let macro_ = MacroDefaults::load(&pack::repo_root().unwrap()).unwrap();
        assert_eq!(g.gate_rates(), gate_rates(g.city(), &macro_, 0));
    }

    #[test]
    fn one_assignment_runs_at_a_time_for_each_hour_and_the_next_hour_s_starts_as_the_hour_begins() {
        let mut g = game_before(8.0, 60.0);
        g.set_speed(LENS_MAX_SPEED);
        let mut started: Vec<(usize, f64)> = Vec::new();
        let mut note = |g: &Game| {
            let hours: Vec<usize> = g.pending.iter().map(|p| p.hour).collect();
            assert!(hours.len() <= 2 && (hours.len() < 2 || hours[0] != hours[1]), "{hours:?} running at {}", g.lens().time());
            for p in &g.pending {
                if !started.contains(&(p.hour, p.due)) {
                    started.push((p.hour, p.due));
                }
            }
        };
        note(&g);
        while g.lens().time() + 1e-9 < 3600.0 + 1.0 {
            g.frame(1.0 / 60.0);
            note(&g);
        }
        // The next hour's as the game starts; ten from the five-minute clock, at 5 to 50
        // minutes past; and as the hour turns, the hour after's.
        assert_eq!(started.len(), 12, "{started:?}");
        assert_eq!(started[0].0, 8);
        assert!((started[0].1 - 3600.0).abs() < 1e-6);
        assert!(started[1..11].iter().all(|&(h, _)| h == 7));
        assert_eq!(started[11].0, 9);
        assert!((started[11].1 - 7200.0).abs() < 1e-6);
        assert!((g.assignment().1 - 3600.0).abs() <= MICRO_STEP + 1e-6, "took effect at {}", g.assignment().1);
    }

    #[test]
    fn the_assignment_runs_every_five_game_minutes() {
        let mut g = game();
        g.set_speed(10.0);
        run(&mut g, ASSIGNMENT_INTERVAL + 1.0);
        // The one started at five minutes has not yet taken effect.
        assert_eq!(g.assignment().1, 0.0);
        let before = g.assignment().0.clone();
        run(&mut g, ASSIGNMENT_INTERVAL + ASSIGNMENT_LAG + 1.0);
        assert!((g.assignment().1 - ASSIGNMENT_INTERVAL - ASSIGNMENT_LAG).abs() < 1e-6);
        // Nothing the assignment reads has changed, and it starts from the routes in effect. It
        // prices them at their own flows, not the settled mean they were found at, whose
        // capacities lie within 1% of these, so a gap that had only just met the tolerance may
        // take one more step, and the routes barely move.
        let after = g.assignment().0;
        assert!(after.iterations <= 1, "{} steps, gap {:e} from {:e}", after.iterations, after.relative_gap, before.relative_gap);
        let largest = before.flows.iter().cloned().fold(0.0, f64::max);
        for (a, b) in after.flows.iter().zip(&before.flows) {
            assert!((a - b).abs() <= 0.02 * largest, "{a} from {b}");
        }
    }

    #[test]
    fn above_its_speed_the_lens_drops_to_meso_and_comes_back() {
        let mut g = game();
        g.set_speed(LENS_MAX_SPEED);
        run(&mut g, 120.0);
        let links = g.lens().micro().graph().link_count();
        let held = |g: &Game| (0..links).filter(|&l| g.lens().is_inside(LinkId(l))).count();
        assert_eq!(held(&g), links);
        g.set_speed(2.0 * LENS_MAX_SPEED);
        assert_eq!(held(&g), 0);
        assert!(g.lens().micro().vehicles().is_empty());
        run(&mut g, 240.0);
        assert!(g.lens().micro().vehicles().is_empty());
        g.set_speed(LENS_MAX_SPEED);
        assert_eq!(held(&g), links);
        assert!(!g.lens().micro().vehicles().is_empty());
        run(&mut g, 300.0);
        assert!(g.lens().micro().log().min_gap > 0.0);
    }

    fn meso() -> MesoSim {
        let root = pack::repo_root().unwrap();
        let macro_ = MacroDefaults::load(&root).unwrap();
        meso_city(game().city(), &MesoDefaults::load(&root).unwrap(), &macro_, busiest_hour(game().city(), &macro_))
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
    fn over_twelve_seeds_meso_carries_the_starter_city_a_little_faster_than_micro_over_the_same_distance() {
        // Time in the city is vehicle-seconds over vehicles entered, by Little's law, over ten
        // minutes from empty at the busiest hour: the lens with the whole city in view, so every
        // vehicle drives on micro, against meso alone. A check of the engine on itself, not of
        // either tier against a city. A left-turn lane is a lane group of its own on meso, so a
        // left turn held for its arrow holds back nobody until its lane is full, as on micro, and
        // meso uses the amber as micro's vehicles do, by the same stop decision. The lens draws
        // routes by meso's turning shares, and a micro vehicle changes lane toward the turn its
        // route takes, so the tiers carry the same turns. Meso charges a vehicle leaving a queue
        // the time micro's IDM set loses reaching speed, and the tiers now agree within 2%;
        // without that charge meso ran about 2% faster, its cells moving a queue off at the
        // curve's speed at once. Before micro's vehicles changed lane for their routes, a
        // vehicle that had just turned onto a block never reached its left-turn lane, and meso
        // ran 4.5% slower for carrying more of the short left arrows.
        // Each seed draws the lens's routes anew, and one seed is one sample: at 08:00, when every
        // site's trips followed NTS's shares and the city sent in 1.56 vehicles a second, the
        // game's own agreed within 2% while most others ran micro about 4% slower. At 17:00, the
        // city's busiest hour once each site followed its own land use's shares, sending in 1.07,
        // micro ran from 98.0 to 108.1 s over the seeds, the game's own 3% faster than meso, and
        // 103.2 on the mean against meso's 101.4. So the test takes micro's mean over seeds 1 to
        // 12. Micro was the slower by what its drawn routes added on the 8 s protected arrows, a
        // varying number a cycle against an arrow that serves five whole vehicles, where meso's
        // fixed shares send each arrow the same flow every cycle. Since left turns go on after
        // their arrows, giving way, both tiers run faster, micro 82.2 to 90.5 s and 86.8 on the
        // mean against meso's 84.8, and micro is still the slower, by 2.4% rather than 1.7%;
        // below capacity meso's giving-way movement sends what arrives with no delay, where micro's
        // drivers wait for gaps, and with micro's critical gap at 0 the gap falls to 1.3%, so
        // giving way is about 1.1 points of it (the left-probe example). Once micro's queue heads
        // moved off with the set's free-start a, micro took 88.6 s on the mean and meso, still
        // charging starts at the set's a, ran 4.2% faster; reckoned at the free-start a, as micro's
        // heads move off on an empty road, meso takes 86.5 s, 2.3% faster. The heads also cost
        // micro about one vehicle a cycle at a line, which meso's start-up, taken off its cells,
        // does not (the green-probe example). Holding meso's queues back for their slower heads
        // as well takes meso from 86.51 to 86.54 s and micro, routed by macro's lower prices
        // for a signal, from 88.57 to 88.60, so the gap stays 2.3%: at the busiest hour few of
        // the city's queues still stand once the lag has grown. Charging a vehicle giving way
        // below capacity Adams' delay, a lone driver's wait for its gap, takes meso to 86.6 s
        // and leaves micro at 88.5, so the gap falls from 2.4% to 2.2%: most of the city's
        // permissive turns cross with a queue ahead, held at Drew's capacity, and are not
        // charged. Charging the same wait in the assignment that routes both tiers moves about a
        // fifth of the busiest hour's flow off the permissive turns, fewer vehicles turn left at
        // all, and both run faster, meso at 78.9 s and micro at 83.3, so the gap widens to 5.6%:
        // fewer left turners wait at red, and that saves meso more than micro, while a turn in
        // its permissive green costs each tier much what it did (the left-probe example). Charging
        // every movement with a line a lone driver's mean wait at its red in the assignment, about
        // 21 s for a through movement and 13 s for a left open on its arrow and its permissive
        // green, sends more of the busiest hour onto the left turns, whose one-lane pockets back up
        // at red as the wait does not see, and both run slower, micro at 95.4 s and meso at 94.2,
        // so the gap falls to 1.3%. Putting flats, offices and a shopping centre on the city's
        // blocks, whose trips start and end at their kerbs, takes micro to 95.7 s and meso to
        // 91.2, a gap of 4.7%: meso takes a vehicle bound for a block off as it enters the kerb
        // and micro at the kerb's end, so meso's vehicles leave sooner. The bound below holds
        // meso to within 6% faster and no slower. What the tiers drive, summed over links, is what
        // the city's emissions are charged on: over the same seeds micro's mean was within 1% of
        // meso's, though it takes longer, and with the blocks meso drives less, a kerb's length
        // less for each vehicle bound for a block: 0.8% less on routes plain Frank–Wolfe settles,
        // 2.0% on the conjugate descent's, which meets the same gap at another split of the
        // trips across routes and sends micro, at 113.7 s and meso at 107.9, 1.3% further.
        let micro: Vec<(f64, f64)> = std::thread::scope(|s| {
            let runs: Vec<_> = (1..=12)
                .map(|seed| {
                    s.spawn(move || {
                        let mut g = game_before_seeded(17.0, 0.0, seed);
                        assert_eq!(g.demand(), 1.0);
                        g.set_speed(10.0);
                        let mut vehicle_seconds = 0.0;
                        while g.lens().time() + 1e-9 < 600.0 {
                            let before = g.lens().time();
                            g.frame(1.0 / 60.0);
                            vehicle_seconds += g.lens().in_city() * (g.lens().time() - before);
                        }
                        (vehicle_seconds / g.lens().entered(), g.link_metres().iter().sum::<f64>())
                    })
                })
                .collect();
            runs.into_iter().map(|r| r.join().unwrap()).collect()
        });
        let mean = micro.iter().map(|r| r.0).sum::<f64>() / micro.len() as f64;
        let driven = micro.iter().map(|r| r.1).sum::<f64>() / micro.len() as f64;
        let mut m = meso();
        m.run_until(600.0);
        let meso_driven: f64 = m.log().link_metres.iter().sum();
        let meso = m.log().vehicle_seconds / m.log().entered;
        let seeds: Vec<String> = micro.iter().map(|x| format!("{:.1}", x.0)).collect();
        assert!((0.94..1.0).contains(&(meso / mean)), "micro {mean:.1} s over seeds ({}), meso {meso:.1} s", seeds.join(", "));
        assert!((0.975..1.01).contains(&(meso_driven / driven)), "micro {driven:.0} m over seeds, meso {meso_driven:.0} m");
    }

    #[test]
    fn no_two_phases_are_green_at_once_and_each_has_its_change_interval_after_it() {
        use city::Phase::*;
        let g = game();
        // A permissive left keeps going after its arrow until its through phase ends; the
        // arrows and the through phases follow one another as when left turns are protected.
        let s = &g.city().signals;
        assert!(s.permissive_left);
        assert_eq!(s.green(EastWestLeft).1, s.green(EastWest).1);
        assert_eq!(s.green(NorthSouthLeft).1, s.green(NorthSouth).1);
        let s = &city::Signals { permissive_left: false, ..s.clone() };
        let phases = [EastWestLeft, EastWest, NorthSouthLeft, NorthSouth];
        for (n, &p) in phases.iter().enumerate() {
            let (_, end) = s.green(p);
            let (next, _) = s.green(phases[(n + 1) % 4]);
            let gap = (next - end).rem_euclid(s.cycle);
            assert!((gap - s.amber - s.all_red).abs() < 1e-9, "{p:?} ends {gap} s before the next phase");
        }
    }

    #[test]
    fn with_the_arrow_amber_trial_a_permissive_left_holds_until_its_through_green() {
        use city::Phase::*;
        let g = game();
        let s = &g.city().signals;
        assert!(!s.arrow_amber);
        assert!([EastWestLeft, EastWest, NorthSouthLeft, NorthSouth].iter().all(|&p| s.hold(p).is_none()));
        let s = &city::Signals { arrow_amber: true, ..s.clone() };
        for (left, through) in [(EastWestLeft, EastWest), (NorthSouthLeft, NorthSouth)] {
            let (start, end) = s.hold(left).unwrap();
            assert_eq!(start, s.green(left).0 + s.left_arrow);
            assert_eq!(end, s.green(through).0);
            assert!(end - start >= s.amber);
        }
        assert!(city::Signals { permissive_left: false, ..s.clone() }.hold(EastWestLeft).is_none());
    }

    #[test]
    fn with_the_any_lane_turns_trial_a_turn_may_enter_any_through_lane_and_meso_sees_the_same_movements() {
        use sim_core::network::LaneId;
        let g = game();
        assert!(!g.city().grid.any_lane_turns);
        let lanes = g.city().grid.lanes;
        let mut any = g.city().clone();
        any.grid.any_lane_turns = true;
        let root = pack::repo_root().unwrap();
        let (meso_d, macro_d) = (MesoDefaults::load(&root).unwrap(), MacroDefaults::load(&root).unwrap());
        let (before, after) = (meso_city(g.city(), &meso_d, &macro_d, 8), meso_city(&any, &meso_d, &macro_d, 8));
        let (gb, ga) = (before.graph(), after.graph());
        // The lanes of `to` a vehicle on `lane` may enter.
        let into = |gr: &LaneGraph, lane: LaneId, to: LinkId| gr.successors(lane).iter().filter(|&&n| gr.lane(n).link == to).count();
        let (mut lefts, mut rights) = (0, 0);
        for l in 0..gb.link_count() {
            let (mb, ma) = (before.movements(LinkId(l)), after.movements(LinkId(l)));
            assert_eq!(mb.iter().map(|m| (m.to, m.lanes)).collect::<Vec<_>>(), ma.iter().map(|m| (m.to, m.lanes)).collect::<Vec<_>>());
            for &lane in &gb.link(LinkId(l)).lanes {
                for m in mb {
                    let (b, a) = (into(gb, lane, m.to), into(ga, lane, m.to));
                    if a == b {
                        continue;
                    }
                    let index = gb.lane(lane).index;
                    assert!(index == lanes || index == 0, "lane {index} gained a way into a link");
                    assert_eq!((b, a), (1, lanes));
                    if index == lanes {
                        lefts += 1;
                    } else {
                        rights += 1;
                    }
                }
            }
        }
        assert!(lefts > 0 && rights > 0, "{lefts} left turns, {rights} right turns");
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
            let v: Vec<(u64, f64, f64)> = g.lens().micro().vehicles().iter().map(|v| (v.id, v.s, v.v)).collect();
            let (w, _) = g.walkers().unwrap();
            let walkers: Vec<[f64; 2]> = (0..w.crowd().len()).map(|i| w.crowd().position(i)).collect();
            (g.lens().time(), v, walkers)
        };
        let (a, b) = (run(30.0), run(60.0));
        assert!((a.0 - 120.0).abs() < 1e-6, "game time {}", a.0);
        assert!(!a.2.is_empty());
        assert_eq!(a, b);
    }

    /// Whether the segments from `a` to `b` and from `c` to `d` cross, each passing strictly
    /// between the other's ends.
    fn cross(a: [f64; 2], b: [f64; 2], c: [f64; 2], d: [f64; 2]) -> bool {
        let side = |p: [f64; 2], q: [f64; 2], r: [f64; 2]| (q[0] - p[0]) * (r[1] - p[1]) - (q[1] - p[1]) * (r[0] - p[0]);
        side(a, b, c) * side(a, b, d) < 0.0 && side(c, d, a) * side(c, d, b) < 0.0
    }

    #[test]
    fn the_starter_city_s_walkway_crosses_every_leg_of_every_junction_and_no_wall() {
        let city = game().city().clone();
        let (way, crossings) = city.walkway();
        let junctions = city.grid.columns * city.grid.rows;
        assert_eq!(crossings.len(), 4 * junctions);
        assert_eq!(way.ends().len(), 4 * (city.grid.columns + city.grid.rows));
        assert!(crossings.iter().all(|c| (c.length - 18.0).abs() < 1e-9), "five lanes of 3.6 m");
        for phase in [city::Phase::EastWest, city::Phase::NorthSouth] {
            assert_eq!(crossings.iter().filter(|c| c.phase == phase).count(), 2 * junctions);
        }
        for n in 0..way.node_count() {
            for w in way.ways(n) {
                for &(c, d) in way.walls() {
                    assert!(
                        !cross(way.node(n), way.node(w.to), c, d),
                        "the way from {:?} to {:?} crosses a wall",
                        way.node(n),
                        way.node(w.to)
                    );
                }
            }
        }
    }

    #[test]
    fn each_crossing_lies_over_the_end_of_its_leg_s_link_in_and_the_start_of_its_link_out() {
        let game = game();
        let (city, g) = (game.city(), game.lens().micro().graph());
        let (way, crossings) = city.walkway();
        let o = city.grid.street_width() / 2.0 + city.grid.sidewalk / 2.0;
        let mut seen = std::collections::HashSet::new();
        for n in 0..way.node_count() {
            for w in way.ways(n).iter().filter(|w| w.crossing.is_some()) {
                let c = crossings[w.crossing.unwrap()];
                let (a, b) = (way.node(n), way.node(w.to));
                let mid = [(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0];
                let (into, out) = (g.link(c.into), g.link(c.out));
                assert_eq!(into.to, out.from);
                let j = g.junction(out.from).position;
                let to = g.junction(out.to).position;
                // A unit step along the leg, out of the junction.
                let d = [(to[0] - j[0]) / out.length, (to[1] - j[1]) / out.length];
                assert_eq!(
                    g.junction(into.from).position,
                    [j[0] + d[0] * out.length, j[1] + d[1] * out.length],
                    "the links run along one leg"
                );
                assert!(
                    (mid[0] - j[0] - d[0] * o).abs() < 1e-9 && (mid[1] - j[1] - d[1] * o).abs() < 1e-9,
                    "crossing {a:?} to {b:?} is not on the leg {d:?} out of {j:?}"
                );
                assert_eq!((c.junction, c.leg), (j, d));
                // Its halves lie over each link's lanes, with traffic keeping right: the through
                // lanes out, and the through lanes in with the left-turn lane beside them.
                let w = city.grid.lane_width;
                assert!((c.length / 2.0 - c.median - city.grid.lanes as f64 * w).abs() < 1e-9);
                assert!((c.length / 2.0 + c.median - into.lanes.len() as f64 * w).abs() < 1e-9);
                let right = [d[1], -d[0]];
                let at = |u: f64| [mid[0] + right[0] * u, mid[1] + right[1] * u];
                assert_eq!([c.half(at(c.median + 0.01)), c.half(at(c.median - 0.01))], [c.out, c.into]);
                assert_eq!([c.half(b), c.half(a)].iter().filter(|&&l| l == c.out).count(), 1, "one corner beside each link");
                seen.insert((c.into, c.out));
            }
        }
        assert_eq!(seen.len(), crossings.len(), "each crossing over its own leg");
    }

    #[test]
    fn walkers_come_in_step_off_only_on_walk_and_leave() {
        let mut g = game();
        g.set_speed(LENS_MAX_SPEED);
        while g.lens().time() < 600.0 {
            g.frame(1.0);
        }
        let walk = PedestrianDefaults::load(&pack::repo_root().unwrap()).unwrap().walk;
        let s = g.city().signals.clone();
        let (w, crossings) = g.walkers().unwrap();
        assert!(
            w.entered() > 100 && w.left() > 0 && w.log().len() > 100,
            "{} in, {} out, {} crossed",
            w.entered(),
            w.left(),
            w.log().len()
        );
        for c in w.log() {
            let (start, _) = s.green(crossings[c.crossing].phase);
            let at = c.start.rem_euclid(s.cycle);
            assert!(at > start - 1e-6 && at < start + walk + 1e-6, "{c:?} stepped off {at:.2} s into the cycle");
        }
    }

    #[test]
    fn vehicles_give_way_to_walkers_and_only_walkers_change_what_they_do() {
        let root = pack::repo_root().unwrap();
        let city = game().city().clone();
        let (micro, meso, macro_) =
            (MicroDefaults::load(&root).unwrap(), MesoDefaults::load(&root).unwrap(), MacroDefaults::load(&root).unwrap());
        let mut alone = Game::new(&city, micro.clone(), &meso, &macro_);
        let mut twin = Game::new(&city, micro, &meso, &macro_);
        let mut with = game();
        for g in [&mut alone, &mut twin, &mut with] {
            g.set_speed(LENS_MAX_SPEED);
            while g.lens().time() < 300.0 {
                g.frame(1.0);
            }
        }
        assert!(alone.walkers().is_none() && !with.walkers().unwrap().0.crowd().is_empty());
        let state = |g: &Game| -> Vec<(u64, f64, f64)> { g.lens().micro().vehicles().iter().map(|v| (v.id, v.s, v.v)).collect() };
        assert_eq!(state(&alone), state(&twin), "with no walkers, nothing holds a vehicle");
        assert_eq!(alone.lens().micro().log().over_walkers, 0);
        assert_ne!(state(&alone), state(&with), "vehicles hold for walkers");
    }

    #[test]
    fn walkers_leave_above_the_lens_s_speed_and_come_back_below_it() {
        let mut g = game();
        g.set_speed(LENS_MAX_SPEED);
        g.frame(10.0);
        assert!(!g.walkers().unwrap().0.crowd().is_empty());
        g.set_speed(2.0 * LENS_MAX_SPEED);
        assert_eq!(g.walkers().unwrap().0.crowd().len(), 0);
        g.frame(1.0);
        assert_eq!(g.walkers().unwrap().0.crowd().len(), 0);
        g.set_speed(LENS_MAX_SPEED);
        g.frame(10.0);
        let w = g.walkers().unwrap().0;
        assert!(!w.crowd().is_empty());
        assert!((w.time() - g.lens().time()).abs() < 1e-6, "walkers at {}, the lens at {}", w.time(), g.lens().time());
    }

    #[test]
    fn a_green_too_short_to_cross_in_is_refused() {
        let root = pack::repo_root().unwrap();
        let p = PedestrianDefaults::load(&root).unwrap();
        let mut city = game().city().clone();
        assert!(p.check(&city).is_ok());
        // 7 s of WALK and 18 m at 1.07 m/s need 23.8 s; a 15 s green, its amber and all-red give 21.
        city.signals.east_west_green = 15.0;
        let e = p.check(&city).unwrap_err();
        assert!(e.contains("EastWest"), "{e}");
    }

    #[test]
    fn a_trial_set_holds_when_the_city_is_laid_again() {
        let mut g = game();
        assert!(Trial::ALL.iter().all(|&t| g.trial(t) == t.default_on(&g.defaults)));
        assert!(g.trial(Trial::LetIn) && !g.trial(Trial::KeepClear));
        g.set_trial(Trial::KeepClear, true);
        g.set_let_in(false);
        assert!(g.lens.micro().keep_clear() && !g.lens.micro().let_in());
        let n = g.network.graph().link_count();
        let kerb = g.city.kerbs(2, 2)[1];
        let gr = g.network.graph();
        let back = (0..n).map(LinkId).find(|&l| gr.link(l).from == gr.link(kerb).to && gr.link(l).to == gr.link(kerb).from).unwrap();
        g.set_closed(&[kerb, back], true).unwrap();
        assert!(g.trial(Trial::KeepClear) && !g.trial(Trial::LetIn));
        assert!(g.lens.micro().keep_clear() && !g.lens.micro().let_in());
    }

    #[test]
    fn each_crossing_shows_walk_for_its_walk_time_from_its_phase_s_green_once_a_cycle() {
        let g = game();
        let (_, crossings) = g.walkers().expect("walkers");
        let walk = g.pedestrians.as_ref().expect("pedestrians").walk;
        let shown = g.walk_shown();
        assert_eq!(shown.len(), crossings.len());
        let s = &g.city.signals;
        let steps = (s.cycle / MICRO_STEP).round() as usize;
        for c in crossings {
            let on = (0..steps).filter(|&i| shows_walk(s, c.phase, walk, i as f64 * MICRO_STEP)).count();
            assert!((on as f64 * MICRO_STEP - walk).abs() <= MICRO_STEP, "{on} steps for {walk} s");
            assert!(shows_walk(s, c.phase, walk, s.green(c.phase).0 + s.cycle));
        }
    }

    #[test]
    fn the_lens_keeps_the_last_minute_s_missed_turns_for_a_front_end_to_show() {
        let mut g = game();
        g.set_speed(10.0);
        let (mut seen, mut before) = (0, 0);
        while g.lens.time() < 1200.0 {
            g.frame(1.0 / 60.0);
            let now = g.lens.time();
            let kept: Vec<_> = g.lens.misses().collect();
            assert!(kept.iter().all(|m| m.t >= now - sim_core::lens::MISSES_KEPT - MICRO_STEP && m.t <= now + 1e-9));
            assert!(kept.windows(2).all(|w| w[0].t <= w[1].t));
            let missed = g.lens.micro().log().missed;
            seen = seen.max(kept.len());
            assert!(kept.len() <= missed);
            assert!(missed >= before);
            before = missed;
        }
        assert!(seen > 0, "no turn missed in twenty minutes");
    }
}
