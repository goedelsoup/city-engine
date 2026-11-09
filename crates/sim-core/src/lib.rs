//! city-engine's simulation core: deterministic, fixed-step and headless. It holds model
//! implementations over plain SI parameters and knows nothing of corpora, packs or rendering;
//! the binding from pack values to these parameters lives with the caller.
//!
//! Fidelity tiers (docs/decisions.md): `idm` and `micro` serve micro, on the lane graph in
//! `network`, and `discharge` measures queues at its stop lines; `meso` loads the same graph as
//! a cell transmission model; `lens` runs micro inside a cordon and meso beyond it, with
//! `handover` carrying vehicles across; `pedestrian` serves macro and meso, and `social_force` micro, with `walkway` routing its walkers, and `ttc` probes an anticipatory alternative; `assign`, `trips`,
//! `mode_choice`, `health`, `pavement`, `water`, `transformer` and `webster` serve macro, `capture` probes internal trip capture there, `density` agglomeration's output per worker `arsw` where workers live and work and what floor costs, and `proforma` whether new floor pays for its land, and `tariff` what a utility bills an account; `emission` serves every tier that drives vehicles, and `yielding`
//! every tier whose movements give way.

pub mod arsw;
pub mod assign;
pub mod capture;
pub mod debt;
pub mod density;
pub mod discharge;
pub mod emission;
pub mod handover;
pub mod health;
pub mod idm;
pub mod lens;
pub mod meso;
pub mod micro;
pub mod mode_choice;
pub mod network;
pub mod onramp;
pub mod pavement;
pub mod pedestrian;
pub mod proforma;
pub mod rng;
pub mod social_force;
pub mod tariff;
pub mod transformer;
pub mod trips;
pub mod ttc;
pub mod walkway;
pub mod water;
pub mod webster;
pub mod yielding;
