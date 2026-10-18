//! Pack values → sim-core parameters. This is the only place that knows both sides: the
//! pack's parameter names and units, and the SI structs sim-core runs on.

use pack::defaults::ChoicesFile;
use pack::{Pack, ParameterSet, Tier};
use sim_core::idm::IdmParams;
use sim_core::pedestrian::WeidmannParams;

pub const IDM_NODE: &str = "model/intelligent-driver-model.yml";
pub const WEIDMANN_NODE: &str = "model/weidmann-speed-density-function.yml";

fn si(set: &ParameterSet, name: &str) -> Result<f64, String> {
    let p = set.get(name).ok_or_else(|| format!("parameter set {} has no {name}", set.id))?;
    p.si().ok_or_else(|| format!("{}/{name} is a distribution; the harness needs a value", set.id))
}

pub fn idm(set: &ParameterSet) -> Result<IdmParams, String> {
    Ok(IdmParams {
        v0: si(set, "v0")?,
        t: si(set, "time_headway")?,
        a: si(set, "max_acceleration")?,
        b: si(set, "comfortable_deceleration")?,
        delta: si(set, "acceleration_exponent")?,
        s0: si(set, "jam_distance")?,
        s1: si(set, "jam_distance_sqrt_term")?,
        length: si(set, "vehicle_length")?,
    })
}

pub fn weidmann(set: &ParameterSet) -> Result<WeidmannParams, String> {
    Ok(WeidmannParams {
        free_speed: si(set, "free_speed")?,
        gamma: si(set, "shape_constant")?,
        jam_density: si(set, "jam_density")?,
    })
}

/// Names of the parameters in a set that the corpus holds at `[inference]`.
pub fn inference_inputs(set: &ParameterSet) -> Vec<&str> {
    set.parameters.iter().filter(|p| p.tier == Tier::Inference).map(|p| p.name.as_str()).collect()
}

/// The IDM parameters the game's micro tier runs on. Which set to use is a gameplay default
/// (`micro-idm-parameter-set`), not a corpus claim; the values come from the pack.
pub fn game_micro_idm(pack: &Pack, defaults: &ChoicesFile) -> Result<(String, IdmParams), String> {
    let choice = defaults.get("micro-idm-parameter-set").ok_or("gameplay-defaults.toml has no micro-idm-parameter-set")?;
    let id = choice.as_str().ok_or("micro-idm-parameter-set must name a parameter set")?;
    let model = pack.models.iter().find(|m| m.node == IDM_NODE).ok_or("pack has no IDM model")?;
    let set = model.parameter_set(id).ok_or_else(|| format!("IDM has no parameter set {id}"))?;
    Ok((id.to_owned(), idm(set)?))
}
