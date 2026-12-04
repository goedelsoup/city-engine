//! The loader against the committed packs, and against packs broken on purpose.

use pack::defaults::{corpora_names, load_choices};
use pack::{inference_uses, load_str, CostComponent, LoadError, Tier, Unit};
use serde_json::{json, Value};

fn root() -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// traffic-design's generated pack, copied from its engine-pack capability.
fn traffic_design() -> Value {
    let text = std::fs::read_to_string(root().join("packs/traffic-design.json")).unwrap();
    serde_json::from_str(&text).unwrap()
}

fn load(v: &Value) -> Result<pack::Pack, LoadError> {
    load_str(&v.to_string())
}

#[test]
fn every_committed_pack_loads() {
    for path in pack::pack_paths(&root()).unwrap() {
        if let Err(e) = pack::load(&path) {
            panic!("{}: {e}", path.display());
        }
    }
}

#[test]
fn corpora_toml_pins_each_pack_at_its_corpus_commit() {
    let text = std::fs::read_to_string(root().join("corpora.toml")).unwrap();
    let table: toml::Table = toml::from_str(&text).unwrap();
    for (name, c) in table["corpus"].as_table().unwrap() {
        let Some(path) = c.get("pack").and_then(|p| p.as_str()) else { continue };
        let pack = pack::load(&root().join(path)).unwrap_or_else(|e| panic!("{name}: {e}"));
        assert_eq!(pack.corpus, *name);
        assert_eq!(c["pack_commit"].as_str(), Some(pack.corpus_commit.as_str()), "{name}: pack_commit");
    }
}

/// check-diff reads each corpus's classes from its tonpa dependency, so that dependency is
/// pinned at the commit the pack came from: a re-pin moves both or neither.
#[test]
fn tonpa_pins_each_corpus_at_its_pack_commit() {
    let read = |p: &str| -> toml::Table { toml::from_str(&std::fs::read_to_string(root().join(p)).unwrap()).unwrap() };
    let (corpora, tonpa) = (read("corpora.toml"), read(".yidam/tonpa.toml"));
    let deps = tonpa["dependencies"].as_table().unwrap();
    for (name, c) in corpora["corpus"].as_table().unwrap() {
        let Some(commit) = c.get("pack_commit").and_then(|p| p.as_str()) else { continue };
        let dep = deps.get(name).unwrap_or_else(|| panic!("{name}: no tonpa dependency"));
        assert_eq!(dep["path"].as_str(), c["path"].as_str(), "{name}: path");
        assert_eq!(dep["rev"].as_str(), Some(commit), "{name}: rev");
    }
}

#[test]
fn an_open_tier_is_refused_by_name() {
    let mut v = traffic_design();
    v["models"][0]["parameter_sets"][0]["parameters"][0]["tier"] = json!("open");
    match load(&v) {
        Err(LoadError::OpenClaim(at)) => assert_eq!(at[0].0, "/models/0/parameter_sets/0/parameters/0/tier"),
        other => panic!("expected OpenClaim, got {other:?}"),
    }
}

#[test]
fn a_span_carrying_open_is_refused() {
    let mut v = traffic_design();
    v["effects"][0]["source"]["span"] = json!("whether crowding slows walking is unsettled. [open]");
    assert!(matches!(load(&v), Err(LoadError::OpenClaim(_))));
}

#[test]
fn a_value_without_a_source_fails_the_schema() {
    let mut v = traffic_design();
    v["models"][0]["parameter_sets"][0]["parameters"][0].as_object_mut().unwrap().remove("source");
    assert!(matches!(load(&v), Err(LoadError::Schema(_))));
}

#[test]
fn a_fixture_naming_a_missing_parameter_set_is_inconsistent() {
    let mut v = traffic_design();
    v["fixtures"][0]["parameter_sets"] = json!(["no-such-set"]);
    assert!(matches!(load(&v), Err(LoadError::Invalid(_))));
}

#[test]
fn inference_values_are_surfaced() {
    let p = load(&traffic_design()).unwrap();
    let uses = inference_uses(&p);
    assert!(uses.iter().any(|u| u.location.ends_with("#sugiyama-ring-refit/time_headway")));
    assert!(!uses.iter().any(|u| u.location.contains("#table-i/")), "Table I is verified");
    assert!(p
        .models
        .iter()
        .flat_map(|m| &m.parameter_sets)
        .flat_map(|s| &s.parameters)
        .all(|x| x.tier != Tier::Inference || uses.iter().any(|u| u.location.ends_with(&format!("/{}", x.name)))));
}

#[test]
fn committed_choice_files_load() {
    let corpora = corpora_names(&root().join("corpora.toml")).unwrap();
    let known: Vec<&str> = corpora.iter().map(String::as_str).collect();
    for f in ["gameplay-defaults.toml", "conformance/harness.toml"] {
        if let Err(e) = load_choices(&root().join(f), &known) {
            panic!("{e}");
        }
    }
}

#[test]
fn a_default_claiming_to_be_a_corpus_claim_is_refused() {
    let dir = std::env::temp_dir().join(format!("city-engine-defaults-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("d.toml");
    std::fs::write(
        &path,
        r#"[[entry]]
id = "x"
not_a_corpus_claim = false
value = 1
corpus = "traffic-design"
gap_kind = "open"
gap = "g"
rationale = "r"
used_by = "u"
"#,
    )
    .unwrap();
    let err = load_choices(&path, &["traffic-design"]).unwrap_err();
    assert!(err.contains("not_a_corpus_claim must be true"), "{err}");
    assert!(err.contains("must name the open_node"), "{err}");
}

#[test]
fn an_unexported_default_must_quote_its_node_with_its_tag() {
    let dir = std::env::temp_dir().join(format!("city-engine-unexported-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("d.toml");
    let entry = |id: &str, rest: &str| {
        format!(
            "[[entry]]\nid = \"{id}\"\nnot_a_corpus_claim = true\nvalue = 2.1\ncorpus = \"traffic-design\"\ngap = \"g\"\nrationale = \"r\"\nused_by = \"u\"\n{rest}\n"
        )
    };
    let text = [
        entry(
            "ok",
            "gap_kind = \"unexported\"\nomitted_node = \"parameter/p.yml\"\nspan = \"set: 2.1 m²/s². [verified]\"\ntier = \"verified\"",
        ),
        entry("no-span", "gap_kind = \"unexported\"\nomitted_node = \"parameter/p.yml\"\ntier = \"verified\""),
        entry(
            "wrong-tag",
            "gap_kind = \"unexported\"\nomitted_node = \"parameter/p.yml\"\nspan = \"set: 2.1. [verified]\"\ntier = \"inference\"",
        ),
        entry("stray", "gap_kind = \"absent\"\nspan = \"set: 2.1. [verified]\""),
        entry(
            "drifted",
            "gap_kind = \"unexported\"\nomitted_node = \"parameter/p.yml\"\nspan = \"set: 2.4 m²/s². [verified]\"\ntier = \"verified\"",
        ),
    ]
    .concat();
    std::fs::write(&path, text).unwrap();
    let err = load_choices(&path, &["traffic-design"]).unwrap_err();
    assert!(!err.contains("ok:"), "{err}");
    assert!(err.contains("no-span: gap_kind = \"unexported\" must name"), "{err}");
    assert!(err.contains("wrong-tag: span must carry the tag of its tier"), "{err}");
    assert!(err.contains("stray: span and tier belong only"), "{err}");
    assert!(err.contains("drifted: the value 2.1 must appear in the span"), "{err}");
}

#[test]
fn an_unexported_default_reads_a_negative_value_with_either_minus() {
    let dir = std::env::temp_dir().join(format!("city-engine-unexported-sign-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("d.toml");
    let entry = |id: &str, value: &str, span: &str| {
        format!(
            "[[entry]]\nid = \"{id}\"\nnot_a_corpus_claim = true\nvalue = {value}\ncorpus = \"traffic-design\"\ngap = \"g\"\nrationale = \"r\"\nused_by = \"u\"\ngap_kind = \"unexported\"\nomitted_node = \"parameter/p.yml\"\nspan = \"{span}\"\ntier = \"inference\"\n"
        )
    };
    let text = [
        entry("typographic", "-0.0097", "−0.0097 is the likely value. [inference]"),
        entry("ascii", "-0.0097", "-0.0097 is the likely value. [inference]"),
        entry("unsigned", "-0.0097", "0.0097 is the likely value. [inference]"),
        entry("signed", "0.0097", "−0.0097 is the likely value. [inference]"),
        entry("longer", "0.009", "0.0097 is the likely value. [inference]"),
        entry("inside", "2.1", "12.1 is the likely value. [inference]"),
    ]
    .concat();
    std::fs::write(&path, text).unwrap();
    let err = load_choices(&path, &["traffic-design"]).unwrap_err();
    assert!(!err.contains("typographic:") && !err.contains("ascii:"), "{err}");
    for id in ["unsigned", "signed", "longer", "inside"] {
        assert!(err.contains(&format!("{id}: the value")), "{id}: {err}");
    }
}

/// A source term built from the IDM model's own sources, so every span is one the pack
/// already holds; only the shape is under test.
fn with_source_term(mut v: Value) -> Value {
    let m = v["models"][0].clone();
    let mut set = m["parameter_sets"][0].clone();
    set["parameters"][0]["tier"] = json!("inference");
    v["source_terms"] = json!([{
        "node": m["node"],
        "label": "a test term",
        "emitted_quantity": "sound power",
        "activity_unit": "vehicle",
        "formulation": m["formulation"],
        "parameter_sets": [set],
    }]);
    v
}

#[test]
fn a_source_term_loads_and_is_cited_and_surfaced() {
    let v = with_source_term(traffic_design());
    let pack = load(&v).unwrap();
    assert_eq!(pack.source_terms.len(), 1);
    let node = pack.source_terms[0].node.clone();
    let cited = pack::spans::cited(&pack);
    assert!(cited.iter().any(|c| c.location == format!("{node} formulation") && c.tier.is_none()));
    let n_models = pack.models.len();
    assert_eq!(pack.parameterised().count(), n_models + 1);
    let set = &pack.source_terms[0].parameter_sets[0];
    let loc = format!("{node}#{}/{}", set.id, set.parameters[0].name);
    assert!(inference_uses(&pack).iter().any(|u| u.location == loc), "{loc}");
}

#[test]
fn a_source_term_needs_what_it_emits_and_per_what() {
    let mut v = with_source_term(traffic_design());
    v["source_terms"][0].as_object_mut().unwrap().remove("activity_unit");
    assert!(matches!(load(&v), Err(LoadError::Schema(_))));
}

#[test]
fn an_observed_range_gives_bounds_and_is_not_sampled() {
    let mut v = traffic_design();
    let p = &mut v["models"][0]["parameter_sets"][0]["parameters"][0];
    p.as_object_mut().unwrap().remove("value");
    p["distribution"] = json!({"kind": "observed-range", "min": 1.0, "max": 2.0});
    let pack = load(&v).unwrap();
    let d = pack.models[0].parameter_sets[0].parameters[0].distribution.as_ref().unwrap();
    assert_eq!((d.min, d.max), (Some(1.0), Some(2.0)));
    assert!(!d.kind.can_sample());

    v["models"][0]["parameter_sets"][0]["parameters"][0]["distribution"] = json!({"kind": "observed-range", "min": 1.0});
    assert!(matches!(load(&v), Err(LoadError::Schema(_))));
}

/// A cost cited to the IDM model's own sources; only the shape is under test.
fn with_cost(mut v: Value) -> Value {
    let m = v["models"][0].clone();
    let source = m["parameter_sets"][0]["parameters"][0]["source"].clone();
    v["costs"] = json!([{
        "node": m["node"],
        "label": "a test cost",
        "by_key": [
            {"key": "small", "value": 10.0, "source": source},
            {"key": "large", "value": 20.0, "source": source},
        ],
        "unit": "1000 USD2008/lane-mi",
        "price_year_note": "a test note",
        "tier": "inference",
        "source": source,
        "scope": m["formulation"],
        "jurisdiction": "US",
    }]);
    v
}

#[test]
fn a_cost_keeps_its_price_year_and_is_cited_by_key_and_surfaced() {
    let pack = load(&with_cost(traffic_design())).unwrap();
    let c = &pack.costs[0];
    assert_eq!((c.unit.thousands, c.unit.year), (true, 2008));
    assert_eq!(c.get("large"), Some(20.0));
    let cited = pack::spans::cited(&pack);
    assert!(cited.iter().any(|x| x.location == format!("{} scope", c.node) && x.tier.is_none()));
    assert!(cited.iter().any(|x| x.location == format!("{} cost/small", c.node) && x.tier == Some(Tier::Inference)));
    let uses = inference_uses(&pack);
    assert!(uses.iter().any(|u| u.location == format!("cost/{}/large", c.node) && u.value == Some(20.0)));
}

#[test]
fn a_cost_needs_a_dated_money_unit_its_scope_and_two_keys() {
    let v = with_cost(traffic_design());
    for unit in ["USD/lane-mi", "1000 USD2008/km", "EUR2008/ft", "USD2008"] {
        let mut b = v.clone();
        b["costs"][0]["unit"] = json!(unit);
        assert!(matches!(load(&b), Err(LoadError::Schema(_))), "{unit}");
    }
    let mut b = v.clone();
    b["costs"][0].as_object_mut().unwrap().remove("scope");
    assert!(matches!(load(&b), Err(LoadError::Schema(_))));
    let mut b = v.clone();
    b["costs"][0]["by_key"].as_array_mut().unwrap().pop();
    assert!(matches!(load(&b), Err(LoadError::Schema(_))));
    let mut b = v.clone();
    b["costs"][0]["value"] = json!(5.0);
    assert!(matches!(load(&b), Err(LoadError::Schema(_))), "a value and values by key");
}

#[test]
fn a_cost_s_keys_are_distinct_and_its_values_not_negative() {
    let mut v = with_cost(traffic_design());
    v["costs"][0]["by_key"][1]["key"] = json!("small");
    assert!(matches!(load(&v), Err(LoadError::Invalid(_))));
    let mut v = with_cost(traffic_design());
    v["costs"][0]["by_key"][1]["value"] = json!(-1.0);
    assert!(matches!(load(&v), Err(LoadError::Invalid(_))));
}

#[test]
fn a_cost_may_carry_the_part_of_the_life_cycle_it_prices_and_only_one_the_schema_names() {
    let v = with_cost(traffic_design());
    let pack = load(&v).unwrap();
    assert_eq!(pack.costs[0].component, None, "optional until the corpus exports it");
    for (name, component) in [
        ("capital", CostComponent::Capital),
        ("operation", CostComponent::Operation),
        ("maintenance", CostComponent::Maintenance),
        ("renewal", CostComponent::Renewal),
        ("debt-service", CostComponent::DebtService),
    ] {
        let mut b = v.clone();
        b["costs"][0]["component"] = json!(name);
        let pack = load(&b).unwrap();
        assert_eq!(pack.costs[0].component, Some(component), "{name}");
        assert_eq!(component.to_string(), name);
    }
    for name in ["upkeep", "Renewal", "debt_service", ""] {
        let mut b = v.clone();
        b["costs"][0]["component"] = json!(name);
        assert!(matches!(load(&b), Err(LoadError::Schema(_))), "{name:?}");
    }
}

/// A water volume rate by blocks, cited to the IDM model's own sources; only the shape is under
/// test.
fn with_revenue(mut v: Value) -> Value {
    let m = v["models"][0].clone();
    let source = m["parameter_sets"][0]["parameters"][0]["source"].clone();
    v["revenues"] = json!([{
        "node": m["node"],
        "label": "a test rate",
        "instrument": m["node"],
        "component": "volumetric",
        "blocks": [
            {"from": 0.0, "to": 6.0, "value": 2.28, "source": source},
            {"from": 6.0, "value": 3.19, "source": source},
        ],
        "unit": "USD2025/CCF",
        "tier": "inference",
        "source": source,
        "scope": m["formulation"],
        "jurisdiction": "US",
    }]);
    v
}

#[test]
fn a_revenue_rate_keeps_its_year_and_is_cited_by_block_and_surfaced() {
    let pack = load(&with_revenue(traffic_design())).unwrap();
    let r = &pack.revenues[0];
    assert_eq!(r.unit.year, Some(2025));
    assert_eq!(r.blocks.as_ref().unwrap()[1].to, None);
    let cited = pack::spans::cited(&pack);
    assert!(cited.iter().any(|x| x.location == format!("{} scope", r.node) && x.tier.is_none()));
    assert!(cited.iter().any(|x| x.location == format!("{} revenue/from 6", r.node) && x.tier == Some(Tier::Inference)));
    let uses = inference_uses(&pack);
    assert!(uses.iter().any(|u| u.location == format!("revenue/{}/from 0", r.node) && u.value == Some(2.28)));
}

#[test]
fn a_revenue_rate_needs_a_unit_as_printed_its_scope_and_one_shape() {
    let v = with_revenue(traffic_design());
    for unit in ["USD/CCF", "USD2025/kgal", "USD2025/100 USD", "EUR2025/CCF"] {
        let mut b = v.clone();
        b["revenues"][0]["unit"] = json!(unit);
        assert!(matches!(load(&b), Err(LoadError::Schema(_))), "{unit}");
    }
    let mut b = v.clone();
    b["revenues"][0].as_object_mut().unwrap().remove("scope");
    assert!(matches!(load(&b), Err(LoadError::Schema(_))));
    let mut b = v.clone();
    b["revenues"][0]["blocks"].as_array_mut().unwrap().pop();
    assert!(matches!(load(&b), Err(LoadError::Schema(_))));
    let mut b = v.clone();
    b["revenues"][0]["value"] = json!(2.0);
    assert!(matches!(load(&b), Err(LoadError::Schema(_))), "a value and blocks");
}

#[test]
fn a_revenue_rate_s_unit_fits_its_component_and_its_blocks_join() {
    let invalid = |f: &dyn Fn(&mut Value)| {
        let mut v = with_revenue(traffic_design());
        f(&mut v["revenues"][0]);
        matches!(load(&v), Err(LoadError::Invalid(_)))
    };
    assert!(invalid(&|r| r["unit"] = json!("USD2025/account*month")));
    assert!(invalid(&|r| r["blocks"][1]["from"] = json!(7.0)));
    assert!(invalid(&|r| r["blocks"][0]["from"] = json!(1.0)));
    assert!(invalid(&|r| r["blocks"][0].as_object_mut().unwrap().remove("to").map(drop).unwrap()));
    assert!(invalid(&|r| r["blocks"][1]["value"] = json!(-1.0)));
    assert!(invalid(&|r| r["tier"] = json!("verified")));
    assert!(invalid(&|r| {
        r["component"] = json!("ad-valorem");
        r["unit"] = json!("USD/100 USD");
    }));
    let mut v = with_revenue(traffic_design());
    let r = &mut v["revenues"][0];
    let b = r.as_object_mut().unwrap().remove("blocks").unwrap();
    r["component"] = json!("ad-valorem");
    r["unit"] = json!("USD/100 USD");
    r["value"] = b[0]["value"].clone();
    r["year_note"] = json!("a test note");
    let pack = load(&v).unwrap();
    assert!((pack.revenues[0].unit.to_si(pack.revenues[0].value.unwrap()) - 0.0228).abs() < 1e-12);
}

/// Design points on the test rate, cited to the IDM model's own sources: a cap in the line's own
/// unit, a use in CCF, a stock in lane-miles and a ceiling in dated money, one of them at
/// inference on a verified line's node.
fn with_points(mut v: Value) -> Value {
    let source = v["revenues"][0]["source"].clone();
    v["revenues"][0]["design_points"] = json!([
        {"key": "a cap", "value": 5.37, "unit": "USD2025/CCF", "tier": "verified", "source": source},
        {"key": "a typical use", "value": 6.0, "unit": "CCF", "year": "FY2025", "tier": "verified", "source": source},
        {"key": "lane-miles maintained", "value": 8622.0, "unit": "lane-mi", "tier": "verified", "source": source},
        {"key": "a ceiling", "value": 10_000.0, "unit": "USD2025/lane-mi", "tier": "inference", "source": source},
    ]);
    v
}

#[test]
fn a_rate_s_design_points_are_keyed_in_their_own_units_each_with_its_own_tier_cited_and_surfaced() {
    let pack = load(&with_points(with_revenue(traffic_design()))).unwrap();
    let r = &pack.revenues[0];
    let points = r.design_points.as_deref().unwrap();
    assert_eq!(points.len(), 4);
    let cap = r.point("a cap").unwrap();
    assert_eq!(cap.unit, pack::PointUnit::Rate(r.unit));
    assert!((cap.unit.to_si(cap.value) - r.unit.to_si(5.37)).abs() < 1e-12);
    let use_ = r.point("a typical use").unwrap();
    assert_eq!((use_.unit, use_.year.as_deref()), (pack::PointUnit::Quantity(Unit::HundredCubicFeet), Some("FY2025")));
    assert!((use_.unit.to_si(6.0) - 6.0 * 100.0 * 0.3048f64.powi(3)).abs() < 1e-9);
    let lanes = r.point("lane-miles maintained").unwrap();
    assert!((lanes.unit.to_si(lanes.value) - 8622.0 * 1609.344).abs() < 1e-6);
    let ceiling = r.point("a ceiling").unwrap();
    assert_eq!((ceiling.tier, ceiling.unit.year()), (Tier::Inference, Some(2025)));
    assert!((ceiling.unit.to_si(10_000.0) * 1609.344 - 10_000.0).abs() < 1e-9);
    assert!(r.point("a portion").is_none());
    // Each point is cited at its own tier, not the line's.
    let cited = pack::spans::cited(&pack);
    assert!(cited.iter().any(|c| c.location == format!("{} revenue/point a cap", r.node) && c.tier == Some(Tier::Verified)));
    assert!(cited.iter().any(|c| c.location == format!("{} revenue/point a ceiling", r.node) && c.tier == Some(Tier::Inference)));
    // A point at inference is surfaced whatever its line's tier.
    let mut v = with_points(with_revenue(traffic_design()));
    v["revenues"][0]["tier"] = json!("verified");
    v["revenues"][0].as_object_mut().unwrap().remove("blocks");
    v["revenues"][0]["value"] = json!(2.28);
    let pack = load(&v).unwrap();
    let uses = inference_uses(&pack);
    assert!(uses.iter().any(|u| u.location == format!("revenue/{}/point a ceiling", pack.revenues[0].node) && u.value == Some(10_000.0)));
    assert!(!uses.iter().any(|u| u.location.contains("point a cap")));
    // The span check holds a point's span to its node, and its tier to the governing text.
    let src = &pack.revenues[0].source;
    let body = format!("{} {}\n", src.span, src.tier_span.as_deref().unwrap_or("[verified]"));
    let bodies = std::collections::BTreeMap::from([(src.node.clone(), body)]);
    let problems = pack::spans::check(&pack, &bodies);
    assert!(problems.iter().any(|p| p.contains("revenue/point a ceiling") && p.contains("recorded tier [inference]")), "{problems:?}");
    assert!(!problems.iter().any(|p| p.contains("revenue/point a cap")), "{problems:?}");
    // A line without points still loads and reads none.
    let plain = load(&with_revenue(traffic_design())).unwrap();
    assert!(plain.revenues[0].design_points.is_none() && plain.revenues[0].point("a cap").is_none());
}

#[test]
fn a_design_point_has_a_key_a_unit_the_schema_knows_its_own_tier_and_a_source_and_fits_its_line() {
    let schema = |f: &dyn Fn(&mut Value)| {
        let mut v = with_points(with_revenue(traffic_design()));
        f(&mut v["revenues"][0]["design_points"]);
        matches!(load(&v), Err(LoadError::Schema(_)))
    };
    assert!(schema(&|p| p[0]["unit"] = json!("lane-miles")));
    assert!(schema(&|p| p[0]["unit"] = json!("USD")));
    assert!(schema(&|p| p[1]["year"] = json!("25")));
    assert!(schema(&|p| p[0]["value"] = json!(-1.0)));
    assert!(schema(&|p| p[0].as_object_mut().unwrap().remove("tier").map(drop).unwrap()));
    assert!(schema(&|p| p[0].as_object_mut().unwrap().remove("source").map(drop).unwrap()));
    assert!(schema(&|p| p[0]["note"] = json!("no field for one")));
    assert!(schema(&|p| *p = json!([])));
    let invalid = |f: &dyn Fn(&mut Value)| {
        let mut v = with_points(with_revenue(traffic_design()));
        f(&mut v["revenues"][0]["design_points"]);
        matches!(load(&v), Err(LoadError::Invalid(_)))
    };
    assert!(invalid(&|p| p[1]["key"] = json!("a cap")));
    assert!(invalid(&|p| p[0]["unit"] = json!("USD/100 USD")));
    assert!(invalid(&|p| p[0]["unit"] = json!("USD2024/CCF")));
    assert!(invalid(&|p| p[3]["year"] = json!("2025")));
}

#[test]
fn a_design_point_may_be_a_stock_of_money_in_one_year_s_dollars_carrying_its_year_in_its_unit() {
    let with_stock = |unit: &str, year: Option<&str>| {
        let mut v = with_points(with_revenue(traffic_design()));
        let mut stock = v["revenues"][0]["design_points"][0].clone();
        stock["key"] = json!("a debt outstanding");
        stock["value"] = json!(826_890.0);
        stock["unit"] = json!(unit);
        if let Some(y) = year {
            stock["year"] = json!(y);
        }
        v["revenues"][0]["design_points"].as_array_mut().unwrap().push(stock);
        load(&v)
    };
    let pack = with_stock("1000 USD2025", None).unwrap();
    let debt = pack.revenues[0].point("a debt outstanding").unwrap();
    assert_eq!(debt.unit, pack::PointUnit::Stock(pack::MoneyStock { thousands: true, year: 2025 }));
    assert!((debt.unit.to_si(debt.value) - 826_890_000.0).abs() < 1e-6);
    assert!(with_stock("USD2025", None).is_ok());
    // The year is in the unit, so none stands beside it; a stock is per nothing and dated.
    assert!(matches!(with_stock("USD2025", Some("FY2025")), Err(LoadError::Invalid(_))));
    assert!(matches!(with_stock("USD", None), Err(LoadError::Schema(_))));
    assert!(matches!(with_stock("USD2025/yr", None), Err(LoadError::Schema(_))));
}

/// A dwelling's market value by jurisdiction, cited to the IDM model's own sources; only the
/// shape is under test.
fn with_value(mut v: Value) -> Value {
    let m = v["models"][0].clone();
    let source = m["parameter_sets"][0]["parameters"][0]["source"].clone();
    v["values"] = json!([{
        "node": m["node"],
        "label": "a test value",
        "measure": m["node"],
        "by_key": [
            {"key": "a city", "value": 305_370.0, "source": source},
            {"key": "a county", "value": 290_000.0, "source": source},
        ],
        "unit": "USD2024/dwelling",
        "year_note": "a test note",
        "tier": "verified",
        "source": source,
        "scope": m["formulation"],
        "jurisdiction": "US",
    }]);
    v
}

#[test]
fn a_value_keeps_its_price_year_and_is_cited_by_key() {
    let pack = load(&with_value(traffic_design())).unwrap();
    let a = &pack.values[0];
    assert_eq!(a.unit.year, 2024);
    assert_eq!(a.get("a city"), Some(305_370.0));
    let cited = pack::spans::cited(&pack);
    assert!(cited.iter().any(|x| x.location == format!("{} scope", a.node) && x.tier.is_none()));
    assert!(cited.iter().any(|x| x.location == format!("{} value/a county", a.node) && x.tier == Some(Tier::Verified)));
    let mut v = with_value(traffic_design());
    v["values"][0]["tier"] = json!("inference");
    let pack = load(&v).unwrap();
    assert!(inference_uses(&pack).iter().any(|u| u.location == format!("value/{}/a city", pack.values[0].node)));
}

#[test]
fn a_value_is_dated_money_per_dwelling_or_floor_with_its_measure_and_scope() {
    let v = with_value(traffic_design());
    for unit in ["USD/dwelling", "USD2024/m^2", "EUR2024/dwelling", "USD/100 USD"] {
        let mut b = v.clone();
        b["values"][0]["unit"] = json!(unit);
        assert!(matches!(load(&b), Err(LoadError::Schema(_))), "{unit}");
    }
    for field in ["scope", "measure"] {
        let mut b = v.clone();
        b["values"][0].as_object_mut().unwrap().remove(field);
        assert!(matches!(load(&b), Err(LoadError::Schema(_))), "{field}");
    }
    let mut b = v.clone();
    b["values"][0]["value"] = json!(1.0);
    assert!(matches!(load(&b), Err(LoadError::Schema(_))), "a value and values by key");
    let invalid = |f: &dyn Fn(&mut Value)| {
        let mut v = with_value(traffic_design());
        f(&mut v["values"][0]);
        matches!(load(&v), Err(LoadError::Invalid(_)))
    };
    assert!(invalid(&|a| a["unit"] = json!("USD2024/lane-mi")));
    assert!(invalid(&|a| a["by_key"][1]["key"] = json!("a city")));
    assert!(invalid(&|a| a["by_key"][1]["value"] = json!(-1.0)));
    let mut v = with_value(traffic_design());
    let a = &mut v["values"][0];
    a.as_object_mut().unwrap().remove("by_key");
    a["value"] = json!(146.94);
    a["unit"] = json!("USD2024/ft^2");
    let pack = load(&v).unwrap();
    assert!((pack.values[0].unit.to_si(146.94) - 146.94 / (0.3048 * 0.3048)).abs() < 1e-9);
}

/// A price index series cited to the IDM model's own source; only the shape is under test.
fn with_index(mut v: Value) -> Value {
    let m = v["models"][0].clone();
    let source = m["parameter_sets"][0]["parameters"][0]["source"].clone();
    v["price_indices"] = json!([{
        "node": source["node"],
        "label": "a test index",
        "publisher": "a test publisher",
        "scope": "all items",
        "base": "1982-84=100",
        "period": "annual-average",
        "unit": "index",
        "values": [
            {"year": "1990", "value": 130.7, "span": "year: \"1990\""},
            {"year": "2025", "value": 321.943, "span": "year: \"2025\"", "note": "eleven months"},
        ],
        "tier": "verified",
        "source": source,
        "jurisdiction": "US",
    }]);
    v
}

#[test]
fn a_price_index_holds_its_values_by_year_as_printed_and_fills_in_none() {
    let pack = load(&with_index(traffic_design())).unwrap();
    let i = &pack.price_indices[0];
    assert_eq!((i.get("1990"), i.get("2025"), i.get("2002")), (Some(130.7), Some(321.943), None));
    assert_eq!(i.values[1].note.as_deref(), Some("eleven months"));
    assert!(pack::spans::cited(&pack).iter().any(|c| c.location == format!("{} price index", i.node) && c.tier == Some(Tier::Verified)));
    let body = "all items 1982-84=100\n- year: \"1990\"\n  value: 130.7\n".to_string();
    let bodies = std::collections::BTreeMap::from([(i.node.clone(), body)]);
    let problems = pack::spans::check(&pack, &bodies);
    assert!(problems.iter().any(|p| p.contains("price index/2025")), "{problems:?}");
    assert!(
        !problems.iter().any(|p| p.contains("price index/1990") || p.contains("price index/scope") || p.contains("price index/base")),
        "{problems:?}"
    );
    let mut v = with_index(traffic_design());
    v["price_indices"][0]["tier"] = json!("inference");
    let pack = load(&v).unwrap();
    assert!(inference_uses(&pack)
        .iter()
        .any(|u| u.location == format!("price-index/{}/2025", pack.price_indices[0].node) && u.unit == "index"));
}

#[test]
fn a_price_index_is_in_unit_index_with_a_base_or_a_reason_and_one_value_a_period() {
    let schema = |f: &dyn Fn(&mut Value)| {
        let mut v = with_index(traffic_design());
        f(&mut v["price_indices"][0]);
        matches!(load(&v), Err(LoadError::Schema(_)))
    };
    assert!(schema(&|i| i["unit"] = json!("1")));
    assert!(schema(&|i| {
        i.as_object_mut().unwrap().remove("base");
    }));
    assert!(schema(&|i| i["base_note"] = json!("the page read does not print its base")));
    assert!(schema(&|i| i["values"] = json!([])));
    assert!(schema(&|i| i["values"][0]["value"] = json!(0.0)));
    assert!(schema(&|i| i["values"][0]["year"] = json!("90")));
    assert!(schema(&|i| i["period"] = json!("weekly")));
    let invalid = |f: &dyn Fn(&mut Value)| {
        let mut v = with_index(traffic_design());
        f(&mut v["price_indices"][0]);
        matches!(load(&v), Err(LoadError::Invalid(_)))
    };
    assert!(invalid(&|i| i["values"][1]["year"] = json!("1990")));
    assert!(invalid(&|i| i["period"] = json!("quarterly")));
    assert!(invalid(&|i| {
        i["period"] = json!("monthly");
        i["values"][0]["year"] = json!("2003-Q1")
    }));
    let mut v = with_index(traffic_design());
    let i = v["price_indices"][0].as_object_mut().unwrap();
    i.remove("base");
    i.insert("base_note".into(), json!("the page read does not print its base"));
    i.insert("period".into(), json!("quarterly"));
    i.insert("values".into(), json!([{"year": "2003-Q1", "value": 100.0, "span": "2003 Q1=100"}]));
    assert!(load(&v).unwrap().price_indices[0].base.is_none());
}

#[test]
fn civic_infrastructure_exports_cpi_u_to_2025_and_enr_to_2022_and_fills_in_no_year() {
    let pack = pack::load(&root().join("packs/civic-infrastructure.json")).unwrap();
    let series = |publisher: &str| pack.price_indices.iter().find(|i| i.publisher == publisher).unwrap();
    let (cpi, enr) = (series("U.S. Bureau of Labor Statistics"), series("Engineering News-Record"));
    assert_eq!((cpi.get("1990"), cpi.get("2002"), cpi.get("2025")), (Some(130.7), Some(179.9), Some(321.943)));
    assert_eq!(cpi.base.as_deref(), Some("1982-84=100"));
    assert_eq!((enr.get("2002"), enr.get("2022"), enr.get("2023")), (Some(6538.0), Some(13006.84), None));
    assert!(enr.base.is_none() && enr.base_note.is_some());
    assert!([cpi, enr].iter().all(|i| i.period == pack::IndexPeriod::AnnualAverage && i.unit == pack::Unit::Index));
    assert!(cpi.values.iter().find(|v| v.year == "2025").and_then(|v| v.note.as_ref()).is_some());
}

/// An exposure and an effect's threshold, cited to the IDM model's own sources; only the shape is
/// under test.
fn with_exposure(mut v: Value) -> Value {
    let m = v["models"][0].clone();
    let mut penalty = m["parameter_sets"][0]["parameters"][0].clone();
    penalty["name"] = json!("evening_penalty");
    penalty["value"] = json!(5);
    penalty["unit"] = json!("dB");
    penalty["tier"] = json!("inference");
    let source = m["formulation"].clone();
    v["exposures"] = json!([{
        "node": m["node"],
        "label": "a test exposure",
        "metric": "Lden",
        "unit": "dB",
        "parameters": [penalty],
        "periods": [
            {"name": "day", "start": "07:00", "end": "19:00", "movable": true, "tier": "verified", "source": source},
            {"name": "night", "start": "23:00", "end": "07:00", "tier": "inference", "source": source},
        ],
    }]);
    v["effects"] = json!([{
        "id": "a-test-effect",
        "cause": m["node"],
        "mechanism": m["node"],
        "measure": m["node"],
        "sign": "increase",
        "magnitude": {"value": 0.05, "unit": "1", "relative": true, "basis": "per 10 dB",
                      "threshold": {"value": 54, "unit": "dB", "tier": "inference", "source": source}},
        "tier": "verified",
        "source": source,
    }]);
    v
}

#[test]
fn an_exposure_and_a_threshold_load_and_are_cited_and_surfaced() {
    let pack = load(&with_exposure(traffic_design())).unwrap();
    let x = &pack.exposures[0];
    assert_eq!((x.metric.as_str(), x.unit), ("Lden", pack::Unit::Decibel));
    assert_eq!(x.get("evening_penalty").and_then(|p| p.value), Some(5.0));
    let (day, night) = (x.period("day").unwrap(), x.period("night").unwrap());
    assert_eq!((day.start_hour(), day.movable, night.start_hour(), night.movable), (Some(7), true, Some(23), false));
    let t = pack.effects[0].magnitude.as_ref().and_then(|m| m.threshold.as_ref()).unwrap();
    assert_eq!((t.value, t.unit), (54.0, pack::Unit::Decibel));
    let at = |l: &str| pack::spans::cited(&pack).iter().any(|c| c.location == l);
    let node = x.node.clone();
    assert!(at(&format!("exposure/{node}/period/day")) && at("effect/a-test-effect/threshold"));
    let surfaced: Vec<String> = inference_uses(&pack).iter().map(|u| u.location.clone()).collect();
    for l in [format!("exposure/{node}/evening_penalty"), format!("exposure/{node}/period/night"), "effect/a-test-effect/threshold".into()]
    {
        assert!(surfaced.contains(&l), "{l}");
    }
}

#[test]
fn a_period_needs_a_clock_time() {
    let mut v = with_exposure(traffic_design());
    v["exposures"][0]["periods"][0]["start"] = json!("7.00");
    assert!(matches!(load(&v), Err(LoadError::Schema(_))));
    let mut v = with_exposure(traffic_design());
    v["effects"][0]["magnitude"]["threshold"].as_object_mut().unwrap().remove("source");
    assert!(matches!(load(&v), Err(LoadError::Schema(_))));
}

#[test]
fn a_declined_default_must_quote_the_node_it_declines_with_its_tag() {
    let dir = std::env::temp_dir().join(format!("city-engine-declined-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("d.toml");
    let entry = |id: &str, rest: &str| {
        format!(
            "[[entry]]\nid = \"{id}\"\nnot_a_corpus_claim = true\nvalue = \"singly\"\ncorpus = \"traffic-design\"\ngap = \"g\"\nrationale = \"r\"\nused_by = \"u\"\n{rest}\n"
        )
    };
    let ok =
        entry("ok", "gap_kind = \"declined\"\ndeclined_node = \"model/m.yml\"\nspan = \"it is doubly. [verified]\"\ntier = \"verified\"");
    std::fs::write(&path, &ok).unwrap();
    assert!(load_choices(&path, &["traffic-design"]).is_ok(), "a declined value need not appear in its span");
    let text = [
        ok,
        entry("no-node", "gap_kind = \"declined\"\nspan = \"it is doubly. [verified]\"\ntier = \"verified\""),
        entry("wrong-tag", "gap_kind = \"declined\"\ndeclined_node = \"model/m.yml\"\nspan = \"it is doubly. [verified]\"\ntier = \"inference\""),
        entry("crossed", "gap_kind = \"declined\"\nomitted_node = \"model/m.yml\"\ndeclined_node = \"model/m.yml\"\nspan = \"it is doubly. [verified]\"\ntier = \"verified\""),
        entry("stray", "gap_kind = \"absent\"\ndeclined_node = \"model/m.yml\""),
    ]
    .concat();
    std::fs::write(&path, text).unwrap();
    let err = load_choices(&path, &["traffic-design"]).unwrap_err();
    assert!(!err.contains("ok:"), "{err}");
    assert!(err.contains("no-node: gap_kind = \"declined\" must name"), "{err}");
    assert!(err.contains("wrong-tag: span must carry the tag of its tier"), "{err}");
    assert!(err.contains("crossed: omitted_node belongs only"), "{err}");
    assert!(err.contains("stray: declined_node belongs only"), "{err}");
}
