//! Pack values → sim-core parameters. This is the only place that knows both sides: the
//! pack's parameter names and units, and the SI structs sim-core runs on.

use pack::defaults::ChoicesFile;
use pack::{Pack, ParameterSet, Tier};
use sim_core::health::ActiveTravelBenefit;
use sim_core::idm::IdmParams;
use sim_core::pedestrian::WeidmannParams;

pub const IDM_NODE: &str = "model/intelligent-driver-model.yml";
pub const WEIDMANN_NODE: &str = "model/weidmann-speed-density-function.yml";
pub const HANDY_NODE: &str = "model/handy-2013-smart-growth-adjustment.yml";
pub const HANDY_REESTIMATED_NODE: &str = "model/handy-2013-re-estimated-pm-adjustment.yml";
pub const NCHRP_758_NODE: &str = "model/nchrp-758-person-trip-conversion-adjustment.yml";
pub const WHO_HEAT_NODE: &str = "model/who-heat.yml";

pub fn si(set: &ParameterSet, name: &str) -> Result<f64, String> {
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
    Ok(WeidmannParams { free_speed: si(set, "free_speed")?, gamma: si(set, "shape_constant")?, jam_density: si(set, "jam_density")? })
}

/// Handy et al.'s PM-peak adjustment at a site: the intercept, and for each scenario value
/// its coefficient `b_<name>_pm`. The smart-growth factor is `sgf`, with coefficient `b1_pm`
/// (Handy's b₁); at the calibration mean (SGF = 0) its term is zero and the coefficient is not
/// needed. A land use the model has no coefficient for is its reference category and is left
/// out of the scenario, not given as 1.
pub fn smart_growth_pm(set: &ParameterSet, site: &[(&str, f64)]) -> Result<(f64, Vec<(f64, f64)>), String> {
    let mut terms = Vec::new();
    for &(name, x) in site {
        if x == 0.0 {
            continue;
        }
        let coefficient = if name == "sgf" { "b1_pm".to_owned() } else { format!("b_{name}_pm") };
        terms.push((si(set, &coefficient)?, x));
    }
    Ok((si(set, "b0_pm")?, terms))
}

pub fn active_travel_walking(set: &ParameterSet) -> Result<ActiveTravelBenefit, String> {
    Ok(ActiveTravelBenefit {
        relative_risk: si(set, "rr_walking")?,
        reference_volume: si(set, "reference_volume_walking")?,
        cap: si(set, "benefit_cap_walking")?,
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

/// The deceleration at which a micro vehicle decides to stop when a line stops being green. It
/// is a gameplay default (`micro-stop-decision-deceleration`), not a corpus claim.
pub fn game_stop_decision_deceleration(defaults: &ChoicesFile) -> Result<f64, String> {
    let id = "micro-stop-decision-deceleration";
    let choice = defaults.get(id).ok_or_else(|| format!("gameplay-defaults.toml has no {id}"))?;
    if choice.unit != Some(pack::units::Unit::MetrePerSecondSquared) {
        return Err(format!("{id} must be in m/s^2"));
    }
    choice.as_f64().filter(|a| *a > 0.0).ok_or_else(|| format!("{id} must be a positive number"))
}
