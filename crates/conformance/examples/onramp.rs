//! The on-ramp run the MOBIL fixtures name, swept over its inflows on the engine, with probes
//! the harness does not run.
//!
//!     cargo run --release -p conformance --example onramp -- [flags] [politeness [step-veh/h [seed]]]
//!
//! The road, vehicles, IDM values, step and measure are the pack's `mobil-onramp-p0`
//! scenario's, as the harness reads them; p 1's scenario differs only in p, which the argument
//! gives. MOBIL's b_safe and Δa_th are the pack's `kesting-treiber-helbing-2007` set. Every
//! value the source leaves unstated is the harness rule of the same name in
//! conformance/harness.toml. It prints each inflow's cells and the pooled intervals. Output
//! is evidence about the engine, never about cities, and the fixtures' bands are not tuned to.
//!
//! The source's run is under MOBIL's symmetric rules. `--keep-right` runs the asymmetric ones
//! instead, as a probe of how far the rules move the engine's peak, not as the source's run:
//! Δa_bias and v_crit, 60 km/h, the source's own example in its Eq. 5, are the set's.
//!
//! Two more flags replace a harness rule's reading with another, each as a probe:
//! `--merge-when-safe` has ramp vehicles leave the merge lane whenever it is safe, whatever
//! MOBIL's incentive, in place of `onramp-ramp-merge`; `--random-arrivals` has vehicles arrive
//! as a Poisson stream at each entry's inflow, in place of `onramp-arrivals`.
//!
//! Three more replace a value the source leaves unstated, each as a probe and none from a
//! source: `--no-gap-floor` runs the IDM's desired gap unfloored, as the 2000 paper writes it,
//! in place of the engine's floored form; `--delta=<δ>` and `--s1=<m>` replace the scenario's
//! δ 4 and s1 0, which the source states and implies.
//!
//! Two more probe the update. The source's is "explicit" at ∆t = 0.25 s and does not say
//! which: `--euler` runs forward Euler in place of the engine's ballistic update, and
//! `--dt=<s>` replaces the step, which the source reports moving its rates only marginally.
//!
//! Two more probe the measure. The fixtures' notes leave the width of the density intervals
//! unstated, the harness's 2 a km and lane being inferred from the plot's markers, and the least
//! number of cells an interval needs is a harness rule from no source: `--interval=<per km and
//! lane>` and `--min-cells=<n>` replace `onramp-density-interval` and `onramp-min-cells`.
//!
//! `--section=<km>` moves the 1 km measuring section to start there, in place of the scenario's
//! 5 km, as a probe of where along the road the rate sits; it must end before the ramp.
//!
//! `--changes` is a diagnostic, not a probe: under each inflow it also prints who changed
//! lane on the main road before the ramp, and how soon a vehicle changed back.

use pack::defaults::{corpora_names, load_choices, ChoicesFile};
use sim_core::idm::IdmParams;
use sim_core::micro::Update;
use std::collections::HashMap;

use sim_core::onramp::{intervals, peak, run, Arrivals, Change, Class, Merge, OnRamp};

fn rule(rules: &ChoicesFile, id: &str) -> Result<f64, String> {
    let c = rules.get(id).ok_or_else(|| format!("conformance/harness.toml has no {id}"))?;
    let v = c.as_f64().ok_or_else(|| format!("harness rule {id} is not a number"))?;
    Ok(c.unit.map_or(v, |u| u.to_si(v)))
}

fn name<'a>(rules: &'a ChoicesFile, id: &str) -> Result<&'a str, String> {
    rules.get(id).and_then(|c| c.as_str()).ok_or_else(|| format!("conformance/harness.toml has no name {id}"))
}

fn merge_rule(rules: &ChoicesFile) -> Result<Merge, String> {
    match name(rules, "onramp-ramp-merge")? {
        "change-when-safe" => Ok(Merge::WhenSafe),
        "by-incentive-at-p0" => Ok(Merge::ByIncentive(0.0)),
        other => Err(format!("onramp-ramp-merge names {other}, which the run has not built")),
    }
}

fn arrivals_rule(rules: &ChoicesFile) -> Result<Arrivals, String> {
    match name(rules, "onramp-arrivals")? {
        "regular" => Ok(Arrivals::Regular),
        "random" => Ok(Arrivals::Random),
        other => Err(format!("onramp-arrivals names {other}, which the run has not built")),
    }
}

/// Who changed lane and how soon each changed again, as one line.
fn describe(changes: &[Change]) -> String {
    let n = changes.len();
    if n == 0 {
        return "no changes".into();
    }
    let pc = |k: usize| 100.0 * k as f64 / n as f64;
    let mut last: HashMap<u64, f64> = HashMap::new();
    let mut per: HashMap<u64, usize> = HashMap::new();
    // Time since the same vehicle's last change: under 3 s, 3–10, 10–30, 30 or more, none.
    let mut since = [0usize; 5];
    for c in changes {
        *per.entry(c.vehicle).or_default() += 1;
        let k = match last.insert(c.vehicle, c.t).map(|t| c.t - t) {
            Some(d) if d < 3.0 => 0,
            Some(d) if d < 10.0 => 1,
            Some(d) if d < 30.0 => 2,
            Some(_) => 3,
            None => 4,
        };
        since[k] += 1;
    }
    // The share of changes made by the tenth of changers that changed most.
    let mut counts: Vec<usize> = per.values().copied().collect();
    counts.sort_unstable_by(|a, b| b.cmp(a));
    let busiest = pc(counts.iter().take(counts.len().div_ceil(10)).sum());
    let mut ratio: Vec<f64> = changes.iter().map(|c| c.v / c.v0).collect();
    ratio.sort_by(f64::total_cmp);
    format!(
        "{n} changes by {} vehicles, the busiest tenth {:.0}%; trucks {:.0}%, to the kerb {:.0}%; since its last <3 s {:.0}%, 3–10 s {:.0}%, 10–30 s {:.0}%, ≥30 s {:.0}%, first {:.0}%; v/v0 median {:.2}, ≥0.95 {:.0}%",
        per.len(),
        busiest,
        pc(changes.iter().filter(|c| c.class == 1).count()),
        pc(changes.iter().filter(|c| c.lane == 0).count()),
        pc(since[0]),
        pc(since[1]),
        pc(since[2]),
        pc(since[3]),
        pc(since[4]),
        ratio[n / 2],
        pc(ratio.iter().filter(|&&r| r >= 0.95).count()),
    )
}

fn main() -> Result<(), String> {
    const FLAGS: [&str; 6] = ["--keep-right", "--merge-when-safe", "--random-arrivals", "--changes", "--no-gap-floor", "--euler"];
    let flag = |f: &str| std::env::args().any(|a| a == f);
    let (keep_right, when_safe, random, diagnose) = (flag(FLAGS[0]), flag(FLAGS[1]), flag(FLAGS[2]), flag(FLAGS[3]));
    let (unfloored, euler) = (flag(FLAGS[4]), flag(FLAGS[5]));
    let valued = |f: &str| -> Result<Option<f64>, String> {
        std::env::args()
            .find_map(|a| a.strip_prefix(f).map(str::to_owned))
            .map(|v| v.parse().map_err(|_| format!("not a number: {f}{v}")))
            .transpose()
    };
    let (delta, s1, dt) = (valued("--delta=")?, valued("--s1=")?, valued("--dt=")?);
    const VALUED: [&str; 6] = ["--delta=", "--s1=", "--dt=", "--interval=", "--min-cells=", "--section="];
    let args: Vec<f64> = std::env::args()
        .skip(1)
        .filter(|a| !FLAGS.contains(&a.as_str()) && !VALUED.iter().any(|v| a.starts_with(v)))
        .map(|a| a.parse().map_err(|_| format!("not a number: {a}")))
        .collect::<Result<_, _>>()?;
    let root = pack::repo_root()?;
    let corpora = corpora_names(&root.join("corpora.toml"))?;
    let known: Vec<&str> = corpora.iter().map(String::as_str).collect();
    let rules = load_choices(&root.join("conformance/harness.toml"), &known)?;
    let width = valued("--interval=")?.map_or(rule(&rules, "onramp-density-interval"), |w| Ok(w / 1000.0))?;
    let min_cells = valued("--min-cells=")?.map_or(rule(&rules, "onramp-min-cells"), Ok)? as usize;
    let td = pack::load(&root.join("packs/traffic-design.json")).map_err(|e| e.to_string())?;
    let model = td.models.iter().find(|m| m.node == binding::MOBIL_NODE).ok_or("pack has no MOBIL model")?;
    let set = model.parameter_set("kesting-treiber-helbing-2007").ok_or("MOBIL has no kesting-treiber-helbing-2007 set")?;
    let politeness = args.first().copied().unwrap_or(0.0);
    let mobil = if keep_right { binding::mobil_keep_right(set, politeness)? } else { binding::mobil(set, politeness)? };
    let step = args.get(1).map_or(rule(&rules, "onramp-inflow-step"), |s| Ok(s / 3600.0))?;

    // The source's run, as the pack's scenario states it; p 0 and p 1 differ only in p.
    let scenario = td.scenarios.iter().find(|s| s.id == "mobil-onramp-p0").ok_or("pack has no mobil-onramp-p0 scenario")?;
    let q = |name: &str| scenario.get(name).and_then(|p| p.si()).ok_or_else(|| format!("mobil-onramp-p0 has no {name}"));
    let car = IdmParams {
        v0: q("car_v0")?,
        t: q("time_headway")?,
        a: q("max_acceleration")?,
        b: q("comfortable_deceleration")?,
        delta: delta.map_or_else(|| q("acceleration_exponent"), Ok)?,
        s0: q("jam_distance")?,
        s1: s1.map_or_else(|| q("jam_distance_sqrt_term"), Ok)?,
        length: q("car_length")?,
    };
    let truck = IdmParams { v0: q("truck_v0")?, length: q("truck_length")?, ..car };
    let share = q("truck_share")?;
    let (lo, hi) = (q("inflow_min")?, q("inflow_max")?);
    let base = OnRamp {
        ramp_position: q("ramp_position")?,
        merge_length: q("merge_length")?,
        road_length: q("road_length")?,
        ramp_length: rule(&rules, "onramp-ramp-length")?,
        classes: vec![Class { driver: car, share: 1.0 - share }, Class { driver: truck, share }],
        v0_spread: q("v0_spread")?,
        mobil,
        desired_gap_floor: !unfloored,
        merge: if when_safe { Merge::WhenSafe } else { merge_rule(&rules)? },
        arrivals: if random { Arrivals::Random } else { arrivals_rule(&rules)? },
        inflow: lo,
        ramp_inflow: q("ramp_inflow")?,
        dt: dt.map_or_else(|| q("time_step"), Ok)?,
        update: if euler { Update::Euler } else { Update::Ballistic },
        warm_up: rule(&rules, "onramp-warm-up")?,
        duration: rule(&rules, "onramp-duration")?,
        section: match valued("--section=")? {
            Some(km) => (km * 1000.0, km * 1000.0 + q("cell_length")?),
            None => (q("section_start")?, q("section_end")?),
        },
        cell: (q("cell_length")?, q("cell_duration")?),
        seed: args.get(2).map_or(rule(&rules, "onramp-seed"), |s| Ok(*s))? as u64,
    };

    println!("{} rules", if keep_right { "keep-right, a probe:" } else { "symmetric, the source's" });
    println!(
        "ramp vehicles merge {}; arrivals {}",
        if when_safe { "whenever safe, a probe" } else { "by the harness rule" },
        if random { "random, a probe" } else { "by the harness rule" }
    );
    println!(
        "IDM desired gap {}; δ {}; s1 {} m",
        if unfloored { "unfloored, a probe" } else { "floored, the engine's" },
        car.delta,
        car.s1
    );
    println!("update {}; step {} s", if euler { "forward Euler, a probe" } else { "ballistic, the engine's" }, base.dt);
    println!(
        "measured {:.0}–{:.0} m{}; p = {politeness}; per hour and km of both lanes, density per km and lane",
        base.section.0,
        base.section.1,
        if valued("--section=")?.is_some() { ", a probe" } else { ", the scenario's" }
    );
    let mut cells = Vec::new();
    let mut k = 0;
    loop {
        let inflow = lo + k as f64 * step;
        if inflow > hi + 1e-9 {
            break;
        }
        let started = std::time::Instant::now();
        let out = run(&OnRamp { inflow, seed: base.seed + k, ..base.clone() });
        let n = out.cells.len() as f64;
        let rate = out.cells.iter().map(|c| c.rate).sum::<f64>() / n * 3.6e6;
        let density = out.cells.iter().map(|c| c.density).sum::<f64>() / n * 1000.0;
        println!(
            "inflow {:>5.0}/h/lane: mean density {density:5.1}, mean rate {rate:6.0}; entered {:?}, waiting {}, merged {}, on ramp {} ({:.1} s)",
            inflow * 3600.0,
            out.entered,
            out.waiting,
            out.merged,
            out.on_ramp,
            started.elapsed().as_secs_f64()
        );
        if diagnose {
            println!("    {}", describe(&out.changes));
        }
        cells.extend(out.cells);
        k += 1;
    }
    let pooled = intervals(&cells, width, min_cells);
    for i in &pooled {
        println!(
            "density {:>4.0}–{:<4.0} {:>4} cells  rate {:6.0}",
            i.density * 1000.0,
            (i.density + width) * 1000.0,
            i.cells,
            i.rate * 3.6e6
        );
    }
    let top = peak(&pooled).ok_or("no interval has enough cells")?;
    println!("peak: {:.0} per hour and km, at density {:.0} per km and lane", top.rate * 3.6e6, top.density * 1000.0);
    Ok(())
}
