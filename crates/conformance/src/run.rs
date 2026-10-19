//! Running a scenario on one parameter set, giving named measures in SI.

use std::collections::BTreeMap;

use pack::defaults::ChoicesFile;
use pack::{Model, ParameterSet, Scenario};
use sim_core::idm::{run_ring, RingConfig};
use sim_core::pedestrian::bottleneck_capacity;
use sim_core::trips::{log_linear_ratio, person_trip_conversion_ratio, ModeShares};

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

/// A site's value where the scenario gives one, else the parameter set's: a model may state a
/// value to use when the site has no data of its own (NCHRP 758's zero baseline shares).
fn site_or_set(s: &Scenario, set: &ParameterSet, name: &str) -> Result<f64, String> {
    match s.get(name) {
        Some(_) => param(s, name),
        None => binding::si(set, name).map_err(|e| format!("scenario {} has no {name}, and {e}", s.id)),
    }
}

fn rule(rules: &ChoicesFile, id: &'static str) -> Result<f64, String> {
    let c = rules.get(id).ok_or_else(|| format!("conformance/harness.toml has no {id}"))?;
    let v = c.as_f64().ok_or_else(|| format!("harness rule {id} is not a number"))?;
    Ok(c.unit.map_or(v, |u| u.to_si(v)))
}

/// The scenario kinds the harness can run, and the model nodes each runs on. What each kind
/// reads from its scenario is in docs/scenario-kinds.md.
const KINDS: &[(&str, &[&str])] = &[
    ("idm-ring", &[binding::IDM_NODE]),
    ("speed-density-curve", &[binding::WEIDMANN_NODE]),
    ("speed-density-point", &[binding::WEIDMANN_NODE]),
    ("level-bottleneck", &[binding::WEIDMANN_NODE]),
    ("level-bottleneck-widths", &[binding::WEIDMANN_NODE]),
    ("smart-growth-site", &[binding::HANDY_NODE, binding::HANDY_REESTIMATED_NODE]),
    ("infill-site", &[binding::NCHRP_758_NODE]),
    ("active-travel-volume", &[binding::WHO_HEAT_NODE]),
];

/// Why the engine cannot run this scenario on this model yet, if it cannot. A pack may name
/// kinds and models the engine has not built; those fixtures are recorded, not run.
pub fn not_runnable(model: &Model, s: &Scenario) -> Option<String> {
    match KINDS.iter().find(|(k, _)| *k == s.kind) {
        None => Some(format!("no scenario kind `{}` in the engine", s.kind)),
        Some((_, nodes)) if !nodes.contains(&model.node.as_str()) => {
            Some(format!("kind `{}` runs only on {}", s.kind, nodes.join(", ")))
        }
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
        "smart-growth-site" => {
            expect_any(model, &[binding::HANDY_NODE, binding::HANDY_REESTIMATED_NODE], s)?;
            // PM peak: the period every fixture of this kind names. An AM kind can follow when
            // a fixture needs one.
            // The SGF is required even at the calibration mean: a site that states nothing
            // would otherwise run as the reference category at the mean, and pass or fail by
            // accident.
            param(s, "sgf")?;
            let site: Vec<(&str, f64)> = s.parameters.iter().map(|p| Ok((p.name.as_str(), param(s, &p.name)?))).collect::<Result<_, String>>()?;
            let (b0, terms) = binding::smart_growth_pm(set, &site)?;
            m.insert("ratio_to_ite_vehicle_trips", log_linear_ratio(b0, &terms));
        }
        "infill-site" => {
            expect(model, binding::NCHRP_758_NODE, s)?;
            let shares = |prefix: &str| -> Result<ModeShares, String> {
                Ok(ModeShares {
                    occupancy: site_or_set(s, set, &format!("occ_{prefix}"))?,
                    transit: site_or_set(s, set, &format!("transit_{prefix}"))?,
                    walk_bike: site_or_set(s, set, &format!("walkbike_{prefix}"))?,
                })
            };
            // The infill shares are tabled by ITE land use and transit context, per table:
            // occ_infill_710_rail_table_5_1 and so on.
            let land_use = param(s, "ite_land_use")?;
            let context = if param(s, "near_rail")? != 0.0 { "rail" } else { "bus" };
            let table = set.id.replace('-', "_");
            let infill = shares(&format!("infill_{land_use}_{context}_{table}"))?;
            m.insert("ratio_to_ite_vehicle_trips", person_trip_conversion_ratio(shares("base")?, infill));
        }
        "active-travel-volume" => {
            expect(model, binding::WHO_HEAT_NODE, s)?;
            let walking = binding::active_travel_walking(set)?;
            m.insert("risk_reduction", walking.risk_reduction(param(s, "walking_volume")?));
        }
        k => return Err(format!("scenario {}: the harness cannot run kind {k}", s.id)),
    }
    Ok(Run { measures: m, rules: used })
}

fn expect(model: &Model, node: &str, s: &Scenario) -> Result<(), String> {
    expect_any(model, &[node], s)
}

fn expect_any(model: &Model, nodes: &[&str], s: &Scenario) -> Result<(), String> {
    if nodes.contains(&model.node.as_str()) {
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

#[cfg(test)]
mod tests {
    //! The three macro kinds against the committed packs, with their scenarios filled in as a
    //! corpus would fill them. The inputs here are the ones the fixtures' notes state; the
    //! committed scenarios carry none yet.

    use super::*;
    use serde_json::{json, Value};

    fn pack_with(name: &str, inputs: &[(&str, Vec<(&str, f64, &str)>)]) -> pack::Pack {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let mut v: Value = serde_json::from_str(&std::fs::read_to_string(root.join(format!("packs/{name}.json"))).unwrap()).unwrap();
        for s in v["scenarios"].as_array_mut().unwrap() {
            if let Some((_, ps)) = inputs.iter().find(|(id, _)| s["id"] == *id) {
                s["parameters"] = ps
                    .iter()
                    .map(|(n, x, u)| json!({"name": n, "value": x, "unit": u, "tier": "verified", "source": {"node": "test", "span": "test"}}))
                    .collect();
            }
        }
        serde_json::from_value(v).unwrap()
    }

    fn measure(p: &pack::Pack, fixture: &str) -> Result<f64, String> {
        let f = p.fixtures.iter().find(|f| f.id == fixture).unwrap();
        let model = p.models.iter().find(|m| m.node == f.model).unwrap();
        let s = p.scenarios.iter().find(|s| s.id == f.scenario).unwrap();
        assert_eq!(not_runnable(model, s), None);
        let set = model.parameter_set(&f.parameter_sets[0]).unwrap();
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let names = pack::defaults::corpora_names(&root.join("corpora.toml")).unwrap();
        let names: Vec<&str> = names.iter().map(String::as_str).collect();
        let rules = pack::defaults::load_choices(&root.join("conformance/harness.toml"), &names).unwrap();
        Ok(run(model, set, s, &rules)?.measures[f.measure.as_str()])
    }

    #[test]
    fn smart_growth_and_infill_sites_reproduce_land_use_activitys_figures() {
        let p = pack_with(
            "land-use-activity",
            &[
                ("smart-growth-residential-site-at-mean-sgf", vec![("sgf", 0.0, "index")]),
                ("smart-growth-office-site-at-mean-sgf", vec![("sgf", 0.0, "index"), ("office", 1.0, "1")]),
                ("los-angeles-office-site", vec![("sgf", 1.723, "index"), ("office", 1.0, "1")]),
                (
                    "dc-office-near-rail-no-baseline-data",
                    vec![("ite_land_use", 710.0, "1"), ("near_rail", 1.0, "1"), ("occ_base", 1.03, "persons/veh")],
                ),
            ],
        );
        let near = |x: f64, t: f64| (x - t).abs() <= 0.005;
        assert!(near(measure(&p, "handy-residential-at-mean-sgf").unwrap(), 0.61));
        assert!(near(measure(&p, "handy-office-at-mean-sgf").unwrap(), 0.36));
        assert!(near(measure(&p, "handy-re-estimated-office-at-mean-sgf").unwrap(), 0.44));
        assert!(near(measure(&p, "nchrp-758-dc-office-near-rail").unwrap(), 0.46));
        // The SGF coefficient is not in the pack yet (its unit, ln ratio per unit SGF, was not).
        assert!(measure(&p, "handy-los-angeles-office").unwrap_err().contains("b_sgf_pm"));
    }

    #[test]
    fn active_travel_volume_reproduces_who_heats_cap() {
        let p = pack_with(
            "urban-environment-health",
            &[("who-heat-walking-460-min-per-week", vec![("walking_volume", 460.0, "min/week")])],
        );
        assert!((measure(&p, "who-heat-walking-cap-volume").unwrap() - 0.30).abs() <= 0.005);
    }
}
