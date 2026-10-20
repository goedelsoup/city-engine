//! city-engine's simulation core: deterministic, fixed-step and headless. It holds model
//! implementations over plain SI parameters and knows nothing of corpora, packs or rendering;
//! the binding from pack values to these parameters lives with the caller.
//!
//! Fidelity tiers (docs/decisions.md): `idm` and `micro` serve micro, on the lane graph in
//! `network`, and `discharge` measures queues at its stop lines; `meso` loads the same graph as
//! a cell transmission model; `pedestrian` serves macro and meso;
//! `handover` carries agents across the lens cordon; `trips` and `health` serve macro.

pub mod discharge;
pub mod handover;
pub mod health;
pub mod idm;
pub mod meso;
pub mod micro;
pub mod network;
pub mod pedestrian;
pub mod rng;
pub mod trips;
