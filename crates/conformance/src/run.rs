//! Running a scenario on one parameter set, giving named measures in SI.

use std::collections::BTreeMap;

use pack::defaults::ChoicesFile;
use pack::{Model, Pack, ParameterSet, Scenario};
use sim_core::discharge::{DischargeObserver, DischargeRules};
use sim_core::idm::{run_ring, IdmParams, RingConfig};
use sim_core::micro::{MicroSim, Route, Source, StopLine, Update};
use sim_core::network::LaneGraph;
use sim_core::onramp::{self, Arrivals, Class, Merge, OnRamp};
use sim_core::pedestrian::bottleneck_capacity;
use sim_core::trips::{log_linear_ratio, person_trip_conversion_ratio, ModeShares};

pub type Measures = BTreeMap<&'static str, f64>;

/// The harness rules a run read, by id, so the report can name them beside the verdict.
pub struct Run {
    pub measures: Measures,
    pub rules: Vec<&'static str>,
}

fn param(s: &Scenario, name: &str) -> Result<f64, String> {
    s.get(name).and_then(|p| p.si()).ok_or_else(|| format!("scenario {} has no value for {name}", s.id))
}

/// A site's value where the scenario gives one, else the parameter set's: a model may state a
/// value to use when the site has no data of its own (NCHRP 758's zero baseline shares).
fn site_or_set(s: &Scenario, set: &ParameterSet, name: &str) -> Result<f64, String> {
    match s.get(name) {
        Some(_) => param(s, name),
        None => binding::si(set, name).map_err(|e| format!("scenario {} has no {name}, and {e}", s.id)),
    }
}

fn rule_str<'a>(rules: &'a ChoicesFile, id: &'static str) -> Result<&'a str, String> {
    let c = rules.get(id).ok_or_else(|| format!("conformance/harness.toml has no {id}"))?;
    c.as_str().ok_or_else(|| format!("harness rule {id} is not a name"))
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
    ("onramp", &[binding::MOBIL_NODE]),
    ("signal-queue-discharge", &[binding::IDM_NODE]),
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
        Some((_, nodes)) if !nodes.contains(&model.node.as_str()) => Some(format!("kind `{}` runs only on {}", s.kind, nodes.join(", "))),
        Some(_) => None,
    }
}

pub fn run(pack: &Pack, model: &Model, set: &ParameterSet, s: &Scenario, rules: &ChoicesFile) -> Result<Run, String> {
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
        "signal-queue-discharge" => {
            expect(model, binding::IDM_NODE, s)?;
            const RULES: [&str; 8] = [
                "signal-discharge-green",
                "signal-discharge-arrival-headway",
                "signal-discharge-approach-length",
                "signal-discharge-exit-length",
                "signal-discharge-duration",
                "signal-discharge-time-step",
                "signal-discharge-stop-decision-set",
                "signal-discharge-free-start-clear-distance",
            ];
            used.extend(RULES);
            let measured = DischargeRules {
                first_position: param(s, "first_position")? as usize,
                min_cars: param(s, "min_through_cars")? as usize,
                head_standing_time: param(s, "head_standing_time")?,
                head_distance: param(s, "head_distance")?,
                move_off_within: param(s, "move_off_within")?,
                held_past_line_window: param(s, "held_past_line_window")?,
                standing_speed: param(s, "standing_speed")?,
            };
            let stop = binding::stop_decision(binding::ghm_set(pack, rule_str(rules, "signal-discharge-stop-decision-set")?)?)?;
            let (approach_length, exit_length) =
                (rule(rules, "signal-discharge-approach-length")?, rule(rules, "signal-discharge-exit-length")?);
            // One through lane: an approach whose line is green at the start of each cycle,
            // then an exit with nothing on it but the discharging cars.
            let mut g = LaneGraph::new();
            let (a, b, c) =
                (g.add_junction([0.0, 0.0]), g.add_junction([approach_length, 0.0]), g.add_junction([approach_length + exit_length, 0.0]));
            let (approach, exit) = (g.add_link(a, b, approach_length, 1), g.add_link(b, c, exit_length, 1));
            let (inl, out) = (g.link(approach).lanes[0], g.link(exit).lanes[0]);
            g.connect(inl, out);
            let mut sim = MicroSim::new(g, binding::idm(set)?, rule(rules, "signal-discharge-time-step")?, stop);
            // The head of each queue moves off with the set's free-start a, where it has one,
            // until a vehicle comes within the rule's clear distance.
            if let Some(a) = binding::idm_free_start(set)? {
                sim.set_free_start(a, rule(rules, "signal-discharge-free-start-clear-distance")?);
            }
            let cycle = param(s, "cycle_length")?;
            sim.add_stop_line(StopLine {
                lane: inl,
                cycle,
                offset: 0.0,
                green_start: 0.0,
                green_end: rule(rules, "signal-discharge-green")?,
                amber: 0.0,
                hold: None,
            });
            let headway = rule(rules, "signal-discharge-arrival-headway")?;
            sim.add_source(Source { lane: inl, headway, start: 0.0, route: Route::Path(vec![inl, out]) });
            let mut obs = DischargeObserver::new(&sim, inl, out, measured);
            let duration = rule(rules, "signal-discharge-duration")?;
            while sim.time() + 0.5 * sim.dt() < duration {
                sim.step();
                obs.observe(&sim);
            }
            let (mean, n) = obs.mean_headway().ok_or_else(|| format!("scenario {}: no queue had a run long enough to count", s.id))?;
            m.insert("mean_discharge_headway", mean);
            m.insert("discharge_headways", n as f64);
            m.insert("discharge_queues", obs.headways().len() as f64);
            // Each position's mean headway, from 2 at the car behind the head.
            const POSITIONS: [&str; 7] = [
                "mean_headway_position_2",
                "mean_headway_position_3",
                "mean_headway_position_4",
                "mean_headway_position_5",
                "mean_headway_position_6",
                "mean_headway_position_7",
                "mean_headway_position_8",
            ];
            for (name, &(h, _)) in POSITIONS.iter().zip(&obs.headways_by_position()) {
                m.insert(name, h);
            }
            let mut speeds = obs.front_crossing_speeds();
            speeds.sort_by(f64::total_cmp);
            let k = speeds.len();
            m.insert("median_line_speed", if k % 2 == 1 { speeds[k / 2] } else { 0.5 * (speeds[k / 2 - 1] + speeds[k / 2]) });
        }
        "onramp" => {
            expect(model, binding::MOBIL_NODE, s)?;
            const RULES: [&str; 9] = [
                "onramp-ramp-length",
                "onramp-arrivals",
                "onramp-ramp-merge",
                "onramp-inflow-step",
                "onramp-warm-up",
                "onramp-duration",
                "onramp-seed",
                "onramp-density-interval",
                "onramp-min-cells",
            ];
            used.extend(RULES);
            // A rule naming a way the engine's on-ramp run has not built is one it cannot run.
            let unbuilt = |id: &str| format!("harness rule {id} names a way the engine's on-ramp run has not built");
            let arrivals = match rule_str(rules, "onramp-arrivals")? {
                "regular" => Arrivals::Regular,
                "random" => Arrivals::Random,
                _ => return Err(unbuilt("onramp-arrivals")),
            };
            let merge = match rule_str(rules, "onramp-ramp-merge")? {
                "change-when-safe" => Merge::WhenSafe,
                "by-incentive-at-p0" => Merge::ByIncentive(0.0),
                _ => return Err(unbuilt("onramp-ramp-merge")),
            };
            let car = IdmParams {
                v0: param(s, "car_v0")?,
                t: param(s, "time_headway")?,
                a: param(s, "max_acceleration")?,
                b: param(s, "comfortable_deceleration")?,
                delta: param(s, "acceleration_exponent")?,
                s0: param(s, "jam_distance")?,
                s1: param(s, "jam_distance_sqrt_term")?,
                length: param(s, "car_length")?,
            };
            let truck = IdmParams { v0: param(s, "truck_v0")?, length: param(s, "truck_length")?, ..car };
            let share = param(s, "truck_share")?;
            let base = OnRamp {
                ramp_position: param(s, "ramp_position")?,
                merge_length: param(s, "merge_length")?,
                road_length: param(s, "road_length")?,
                ramp_length: rule(rules, "onramp-ramp-length")?,
                classes: vec![Class { driver: car, share: 1.0 - share }, Class { driver: truck, share }],
                v0_spread: param(s, "v0_spread")?,
                mobil: binding::mobil(set, param(s, "politeness")?)?,
                // The engine's IDM, whose desired gap is floored everywhere it runs.
                desired_gap_floor: true,
                merge,
                arrivals,
                inflow: param(s, "inflow_min")?,
                ramp_inflow: param(s, "ramp_inflow")?,
                dt: param(s, "time_step")?,
                // The engine's update, the ballistic one every micro run uses.
                update: Update::Ballistic,
                warm_up: rule(rules, "onramp-warm-up")?,
                duration: rule(rules, "onramp-duration")?,
                section: (param(s, "section_start")?, param(s, "section_end")?),
                cell: (param(s, "cell_length")?, param(s, "cell_duration")?),
                seed: rule(rules, "onramp-seed")? as u64,
            };
            let (top, step) = (param(s, "inflow_max")?, rule(rules, "onramp-inflow-step")?);
            let (mut cells, mut waiting) = (Vec::new(), 0);
            for k in 0.. {
                let inflow = base.inflow + k as f64 * step;
                if inflow > top + 1e-9 {
                    break;
                }
                let out = onramp::run(&OnRamp { inflow, seed: base.seed + k, ..base.clone() });
                cells.extend(out.cells);
                waiting += out.waiting;
            }
            let pooled = onramp::intervals(&cells, rule(rules, "onramp-density-interval")?, rule(rules, "onramp-min-cells")? as usize);
            let peak = onramp::peak(&pooled).ok_or_else(|| format!("scenario {}: no density interval has enough cells", s.id))?;
            m.insert("peak_lane_change_rate", peak.rate);
            m.insert("density_at_peak", peak.density);
            m.insert("cells", cells.len() as f64);
            m.insert("vehicles_left_waiting", waiting as f64);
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
            let site: Vec<(&str, f64)> =
                s.parameters.iter().map(|p| Ok((p.name.as_str(), param(s, &p.name)?))).collect::<Result<_, String>>()?;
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

    /// A scenario id, and the (input, value, unit) triples to give it.
    type Inputs<'a> = (&'a str, Vec<(&'a str, f64, &'a str)>);

    fn pack_with(name: &str, inputs: &[Inputs]) -> pack::Pack {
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
        Ok(run(p, model, set, s, &rules)?.measures[f.measure.as_str()])
    }

    #[test]
    fn smart_growth_and_infill_sites_reproduce_land_use_activitys_figures() {
        let p = pack_with(
            "land-use-activity",
            &[
                ("smart-growth-residential-site-at-mean-sgf", vec![("sgf", 0.0, "index")]),
                ("smart-growth-office-site-at-mean-sgf", vec![("sgf", 0.0, "index"), ("office", 1.0, "1")]),
                ("los-angeles-office-site", vec![("sgf", 1.723, "index"), ("office", 1.0, "1")]),
            ],
        );
        let near = |x: f64, t: f64| (x - t).abs() <= 0.005;
        assert!(near(measure(&p, "handy-residential-at-mean-sgf").unwrap(), 0.61));
        assert!(near(measure(&p, "handy-office-at-mean-sgf").unwrap(), 0.36));
        assert!(near(measure(&p, "handy-re-estimated-office-at-mean-sgf").unwrap(), 0.44));
        // The D.C. infill scenarios carry their own occ_base, one at each end of 1.02–1.05.
        assert!(near(measure(&p, "nchrp-758-dc-office-near-rail-occ-base-low").unwrap(), 0.45));
        assert!(near(measure(&p, "nchrp-758-dc-office-near-rail-occ-base-high").unwrap(), 0.47));
        assert!(near(measure(&p, "handy-los-angeles-office").unwrap(), 0.28));
    }

    /// traffic-design's pack with an `onramp` scenario holding `inputs`, and a fixture on it
    /// for MOBIL's set, beside the pack's own mobil-onramp scenarios, so a test can drop an input.
    fn with_onramp(inputs: &[(&str, f64, &str)]) -> pack::Pack {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let mut v: Value = serde_json::from_str(&std::fs::read_to_string(root.join("packs/traffic-design.json")).unwrap()).unwrap();
        let parameters: Vec<Value> = inputs
            .iter()
            .map(|(n, x, u)| json!({"name": n, "value": x, "unit": u, "tier": "verified", "source": {"node": "test", "span": "test"}}))
            .collect();
        v["scenarios"].as_array_mut().unwrap().push(json!({"id": "onramp-test", "kind": "onramp", "parameters": parameters}));
        let mut f = v["fixtures"][0].clone();
        f["id"] = json!("onramp-test-peak");
        f["model"] = json!(binding::MOBIL_NODE);
        f["parameter_sets"] = json!(["kesting-treiber-helbing-2007"]);
        f["scenario"] = json!("onramp-test");
        f["measure"] = json!("peak_lane_change_rate");
        v["fixtures"].as_array_mut().unwrap().push(f);
        serde_json::from_value(v).unwrap()
    }

    /// The run traffic-design's decision engine-pack-mobil-fixture describes, at politeness `p`.
    fn source_onramp(p: f64) -> Vec<(&'static str, f64, &'static str)> {
        vec![
            ("road_length", 10_000.0, "m"),
            ("ramp_position", 7500.0, "m"),
            ("merge_length", 300.0, "m"),
            ("time_step", 0.25, "s"),
            ("inflow_min", 100.0, "veh/h"),
            ("inflow_max", 1800.0, "veh/h"),
            ("ramp_inflow", 500.0, "veh/h"),
            ("section_start", 5000.0, "m"),
            ("section_end", 6000.0, "m"),
            ("cell_length", 1000.0, "m"),
            ("cell_duration", 60.0, "s"),
            ("politeness", p, "1"),
            ("time_headway", 1.2, "s"),
            ("max_acceleration", 1.5, "m/s^2"),
            ("comfortable_deceleration", 2.0, "m/s^2"),
            ("jam_distance", 2.0, "m"),
            ("acceleration_exponent", 4.0, "1"),
            ("jam_distance_sqrt_term", 0.0, "m"),
            ("car_v0", 120.0, "km/h"),
            ("truck_v0", 80.0, "km/h"),
            ("v0_spread", 0.2, "1"),
            ("car_length", 4.0, "m"),
            ("truck_length", 12.0, "m"),
            ("truck_share", 0.2, "1"),
        ]
    }

    #[test]
    fn an_onramp_scenario_runs_on_mobil_and_names_an_input_it_lacks() {
        let mut inputs = source_onramp(0.0);
        inputs.retain(|(n, _, _)| *n != "truck_v0");
        let e = measure(&with_onramp(&inputs), "onramp-test-peak").unwrap_err();
        assert!(e.contains("truck_v0"), "{e}");
    }

    /// The full sweep, 18 inflows of 75 minutes: run it in release.
    ///
    ///     cargo test --release -p conformance -- --ignored onramp
    #[test]
    #[ignore]
    fn the_source_onramp_run_gives_a_peak_from_a_thousand_cells() {
        let p = with_onramp(&source_onramp(0.0));
        let f = p.fixtures.iter().find(|f| f.id == "onramp-test-peak").unwrap();
        let model = p.models.iter().find(|m| m.node == f.model).unwrap();
        let s = p.scenarios.iter().find(|s| s.id == f.scenario).unwrap();
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let names = pack::defaults::corpora_names(&root.join("corpora.toml")).unwrap();
        let names: Vec<&str> = names.iter().map(String::as_str).collect();
        let rules = pack::defaults::load_choices(&root.join("conformance/harness.toml"), &names).unwrap();
        let m = run(&p, model, model.parameter_set(&f.parameter_sets[0]).unwrap(), s, &rules).unwrap().measures;
        assert_eq!(m["cells"], 18.0 * 60.0);
        assert!(m["peak_lane_change_rate"] > 0.0 && m["density_at_peak"] > 0.0, "{m:?}");
    }

    #[test]
    fn active_travel_volume_reproduces_who_heats_cap() {
        let p =
            pack_with("urban-environment-health", &[("who-heat-walking-460-min-per-week", vec![("walking_volume", 460.0, "min/week")])]);
        assert!((measure(&p, "who-heat-walking-cap-volume").unwrap() - 0.30).abs() <= 0.005);
    }
}
