//! Running a scenario on one parameter set, giving named measures in SI.

use std::collections::BTreeMap;

use pack::defaults::ChoicesFile;
use pack::{Model, ParameterSet, Scenario};
use sim_core::idm::{run_ring, RingConfig};
use sim_core::pedestrian::bottleneck_capacity;

use crate::binding;

pub type Measures = BTreeMap<&'static str, f64>;

/// The harness rules a run read, by id, so the report can name them beside the verdict.
pub struct Run {
    pub measures: Measures,
    pub rules: Vec<&'static str>,
}

fn param(s: &Scenario, name: &str) -> Result<f64, String> {
    s.get(name)
        .and_then(|p| p.si())
        .ok_or_else(|| format!("scenario {} has no value for {name}", s.id))
}

fn rule(rules: &ChoicesFile, id: &'static str) -> Result<f64, String> {
    let c = rules.get(id).ok_or_else(|| format!("conformance/harness.toml has no {id}"))?;
    let v = c.as_f64().ok_or_else(|| format!("harness rule {id} is not a number"))?;
    Ok(c.unit.map_or(v, |u| u.to_si(v)))
}

/// The scenario kinds the harness can run, and the model node each runs on.
const KINDS: &[(&str, &str)] = &[
    ("idm-ring", binding::IDM_NODE),
    ("speed-density-curve", binding::WEIDMANN_NODE),
    ("speed-density-point", binding::WEIDMANN_NODE),
    ("level-bottleneck", binding::WEIDMANN_NODE),
    ("level-bottleneck-widths", binding::WEIDMANN_NODE),
];

/// Why the engine cannot run this scenario on this model yet, if it cannot. A pack may name
/// kinds and models the engine has not built; those fixtures are recorded, not run.
pub fn not_runnable(model: &Model, s: &Scenario) -> Option<String> {
    match KINDS.iter().find(|(k, _)| *k == s.kind) {
        None => Some(format!("no scenario kind `{}` in the engine", s.kind)),
        Some((_, node)) if *node != model.node => Some(format!("kind `{}` runs only on {node}", s.kind)),
        Some(_) => None,
    }
}

pub fn run(model: &Model, set: &ParameterSet, s: &Scenario, rules: &ChoicesFile) -> Result<Run, String> {
    let mut m = Measures::new();
    let mut used = Vec::new();
    match s.kind.as_str() {
        "idm-ring" => {
            expect(model, binding::IDM_NODE, s)?;
            used.extend(["ring-sample-interval", "stopped-threshold"]);
            let cfg = RingConfig {
                ring_length: param(s, "ring_length")?,
                cars: param(s, "cars")? as usize,
                perturbation: param(s, "perturbation")?,
                seed: param(s, "seed")? as u64,
                dt: param(s, "time_step")?,
                duration: param(s, "duration")?,
                window: param(s, "window")?,
                sample_interval: rule(rules, "ring-sample-interval")?,
                stopped_below: rule(rules, "stopped-threshold")?,
            };
            let r = run_ring(&binding::idm(set)?, &cfg);
            m.insert("equilibrium_speed", r.equilibrium_speed);
            m.insert("mean_speed", r.mean_speed);
            m.insert("speed_sd", r.speed_sd);
            m.insert("min_speed", r.min_speed);
            m.insert("max_speed", r.max_speed);
            m.insert("stopped_max", r.stopped_max as f64);
            m.insert("wave_speed", r.wave_speed);
        }
        "speed-density-curve" => {
            expect(model, binding::WEIDMANN_NODE, s)?;
            let (flow, density, speed) = binding::weidmann(set)?.peak();
            m.insert("peak_specific_flow", flow);
            m.insert("density_at_peak", density);
            m.insert("speed_at_peak", speed);
        }
        "speed-density-point" => {
            expect(model, binding::WEIDMANN_NODE, s)?;
            m.insert("speed", binding::weidmann(set)?.speed(param(s, "density")?));
        }
        "level-bottleneck" => {
            expect(model, binding::WEIDMANN_NODE, s)?;
            let w = param(s, "width")?;
            m.insert("bottleneck_specific_flow", bottleneck_capacity(&binding::weidmann(set)?, w) / w);
        }
        "level-bottleneck-widths" => {
            expect(model, binding::WEIDMANN_NODE, s)?;
            let p = binding::weidmann(set)?;
            let (lo, hi) = (param(s, "width_min")?, param(s, "width_max")?);
            // Least-squares slope of capacity against width at 0.1 m steps, as Seyfried's
            // slope is fitted across the widths run.
            let n = ((hi - lo) / 0.1).round() as usize + 1;
            let ws: Vec<f64> = (0..n).map(|i| lo + 0.1 * i as f64).collect();
            let qs: Vec<f64> = ws.iter().map(|&w| bottleneck_capacity(&p, w)).collect();
            m.insert("bottleneck_flow_per_width", slope(&ws, &qs));
        }
        k => return Err(format!("scenario {}: the harness cannot run kind {k}", s.id)),
    }
    Ok(Run { measures: m, rules: used })
}

fn expect(model: &Model, node: &str, s: &Scenario) -> Result<(), String> {
    if model.node == node {
        Ok(())
    } else {
        Err(format!("scenario {} ({}) cannot run on {}", s.id, s.kind, model.node))
    }
}

fn slope(x: &[f64], y: &[f64]) -> f64 {
    let n = x.len() as f64;
    let (mx, my) = (x.iter().sum::<f64>() / n, y.iter().sum::<f64>() / n);
    let num: f64 = x.iter().zip(y).map(|(a, b)| (a - mx) * (b - my)).sum();
    let den: f64 = x.iter().map(|a| (a - mx).powi(2)).sum();
    num / den
}
