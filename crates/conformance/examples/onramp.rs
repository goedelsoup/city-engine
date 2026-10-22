//! The on-ramp run the MOBIL fixtures name, swept over its inflows on the engine, before the
//! pack exports it.
//!
//!     cargo run --release -p conformance --example onramp -- [flags] [politeness [step-veh/h [seed]]]
//!
//! The road, vehicles and IDM values are those traffic-design's decision
//! engine-pack-mobil-fixture quotes from finding/mobil-onramp-lane-changing-rate at
//! `b06775a9`. The pack does not export them yet, so they are written out here for this probe
//! and nowhere else. MOBIL's b_safe and Δa_th are the pack's `kesting-treiber-helbing-2007`
//! set. Every value the source leaves unstated is the harness rule of the same name in
//! conformance/harness.toml. It prints each inflow's cells and the pooled intervals. Output
//! is evidence about the engine, never about cities, and the fixtures' bands are not tuned to.
//!
//! The source's run is under MOBIL's symmetric rules. `--keep-right` runs the asymmetric ones
//! instead, as a probe of how far the rules move the engine's peak, not as the source's run:
//! Δa_bias is the set's, and v_crit is 60 km/h, the source's own example in its Eq. 5.
//!
//! Two more flags replace a harness rule's reading with another, each as a probe:
//! `--merge-when-safe` has ramp vehicles leave the merge lane whenever it is safe, whatever
//! MOBIL's incentive, in place of `onramp-ramp-merge`; `--random-arrivals` has vehicles arrive
//! as a Poisson stream at each entry's inflow, in place of `onramp-arrivals`.

use pack::defaults::{corpora_names, load_choices, ChoicesFile};
use sim_core::idm::IdmParams;
use sim_core::onramp::{intervals, peak, run, Arrivals, Class, Merge, OnRamp};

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

fn main() -> Result<(), String> {
    const FLAGS: [&str; 3] = ["--keep-right", "--merge-when-safe", "--random-arrivals"];
    let flag = |f: &str| std::env::args().any(|a| a == f);
    let (keep_right, when_safe, random) = (flag(FLAGS[0]), flag(FLAGS[1]), flag(FLAGS[2]));
    let args: Vec<f64> = std::env::args()
        .skip(1)
        .filter(|a| !FLAGS.contains(&a.as_str()))
        .map(|a| a.parse().map_err(|_| format!("not a number: {a}")))
        .collect::<Result<_, _>>()?;
    let root = pack::repo_root()?;
    let corpora = corpora_names(&root.join("corpora.toml"))?;
    let known: Vec<&str> = corpora.iter().map(String::as_str).collect();
    let rules = load_choices(&root.join("conformance/harness.toml"), &known)?;
    let td = pack::load(&root.join("packs/traffic-design.json")).map_err(|e| e.to_string())?;
    let model = td.models.iter().find(|m| m.node == binding::MOBIL_NODE).ok_or("pack has no MOBIL model")?;
    let set = model.parameter_set("kesting-treiber-helbing-2007").ok_or("MOBIL has no kesting-treiber-helbing-2007 set")?;
    let politeness = args.first().copied().unwrap_or(0.0);
    let mobil = if keep_right { binding::mobil_keep_right(set, politeness, 60.0 / 3.6)? } else { binding::mobil(set, politeness)? };
    let step = args.get(1).map_or(rule(&rules, "onramp-inflow-step"), |s| Ok(s / 3600.0))?;

    // The finding's conditions, as the decision quotes them.
    let car = IdmParams {
        v0: 120.0 / 3.6,
        t: 1.2,
        a: 1.5,
        b: 2.0,
        delta: rule(&rules, "onramp-acceleration-exponent")?,
        s0: 2.0,
        s1: rule(&rules, "onramp-jam-distance-sqrt-term")?,
        length: 4.0,
    };
    let truck = IdmParams { v0: 80.0 / 3.6, length: 12.0, ..car };
    let (lo, hi) = (100.0 / 3600.0, 1800.0 / 3600.0);
    let base = OnRamp {
        ramp_position: 7500.0,
        merge_length: 300.0,
        road_length: 10_000.0,
        ramp_length: rule(&rules, "onramp-ramp-length")?,
        classes: vec![Class { driver: car, share: 0.8 }, Class { driver: truck, share: 0.2 }],
        v0_spread: 0.2,
        mobil,
        merge: if when_safe { Merge::WhenSafe } else { merge_rule(&rules)? },
        arrivals: if random { Arrivals::Random } else { arrivals_rule(&rules)? },
        inflow: lo,
        ramp_inflow: 500.0 / 3600.0,
        dt: 0.25,
        warm_up: rule(&rules, "onramp-warm-up")?,
        duration: rule(&rules, "onramp-duration")?,
        section: (5000.0, 6000.0),
        cell: (1000.0, 60.0),
        seed: args.get(2).map_or(rule(&rules, "onramp-seed"), |s| Ok(*s))? as u64,
    };

    println!("{} rules", if keep_right { "keep-right, a probe:" } else { "symmetric, the source's" });
    println!(
        "ramp vehicles merge {}; arrivals {}",
        if when_safe { "whenever safe, a probe" } else { "by the harness rule" },
        if random { "random, a probe" } else { "by the harness rule" }
    );
    println!("p = {politeness}; per hour and km of both lanes, density per km and lane");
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
        cells.extend(out.cells);
        k += 1;
    }
    let pooled = intervals(&cells, rule(&rules, "onramp-density-interval")?, rule(&rules, "onramp-min-cells")? as usize);
    for i in &pooled {
        println!(
            "density {:>4.0}–{:<4.0} {:>4} cells  rate {:6.0}",
            i.density * 1000.0,
            (i.density + rule(&rules, "onramp-density-interval")?) * 1000.0,
            i.cells,
            i.rate * 3.6e6
        );
    }
    let top = peak(&pooled).ok_or("no interval has enough cells")?;
    println!("peak: {:.0} per hour and km, at density {:.0} per km and lane", top.rate * 3.6e6, top.density * 1000.0);
    Ok(())
}
