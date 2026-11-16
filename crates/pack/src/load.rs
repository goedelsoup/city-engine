//! Loading a pack: refuse `[open]`, check the schema, then check what the schema cannot say.

use std::fmt;
use std::path::Path;

use serde_json::Value;

use crate::model::{Component, Fixture, IndexPeriod, Pack, Parameter, PriceIndex, Revenue, Source};
use crate::tier::Tier;
use crate::units::{Per, PointUnit, Unit};

/// The schema the engine holds every corpus to.
pub const SCHEMA: &str = include_str!("../../../schema/engine-pack.schema.json");

#[derive(Debug)]
pub enum LoadError {
    Io(std::io::Error),
    Json(serde_json::Error),
    /// A pack exported an `[open]` claim. Each entry is a JSON pointer and what was found there.
    OpenClaim(Vec<(String, String)>),
    Schema(Vec<String>),
    Invalid(Vec<String>),
}

impl fmt::Display for LoadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            LoadError::Io(e) => write!(f, "cannot read pack: {e}"),
            LoadError::Json(e) => write!(f, "pack is not JSON: {e}"),
            LoadError::OpenClaim(at) => {
                writeln!(f, "pack exports [open] claims, which the engine never uses:")?;
                for (path, what) in at {
                    writeln!(f, "  {path}: {what}")?;
                }
                Ok(())
            }
            LoadError::Schema(errs) => {
                writeln!(f, "pack does not satisfy schema/engine-pack.schema.json:")?;
                for e in errs {
                    writeln!(f, "  {e}")?;
                }
                Ok(())
            }
            LoadError::Invalid(errs) => {
                writeln!(f, "pack is inconsistent:")?;
                for e in errs {
                    writeln!(f, "  {e}")?;
                }
                Ok(())
            }
        }
    }
}

impl std::error::Error for LoadError {}

/// One value the engine uses at `[inference]` tier, for debug and tuning tools to show.
#[derive(Debug, Clone)]
pub struct InferenceUse<'a> {
    /// Where in the pack, e.g. `model/intelligent-driver-model.yml#sugiyama-ring-refit/v0`.
    pub location: String,
    pub value: Option<f64>,
    pub unit: &'a str,
    pub source: &'a Source,
}

pub fn load(path: &Path) -> Result<Pack, LoadError> {
    let text = std::fs::read_to_string(path).map_err(LoadError::Io)?;
    load_str(&text)
}

pub fn load_str(text: &str) -> Result<Pack, LoadError> {
    let raw: Value = serde_json::from_str(text).map_err(LoadError::Json)?;

    // [open] is refused by name before anything else, so the error says what it is rather
    // than surfacing as one schema violation among many.
    let mut open = Vec::new();
    find_open(&raw, String::new(), &mut open);
    if !open.is_empty() {
        return Err(LoadError::OpenClaim(open));
    }

    let schema: Value = serde_json::from_str(SCHEMA).expect("embedded schema is JSON");
    let compiled = jsonschema::JSONSchema::compile(&schema).expect("embedded schema compiles");
    if let Err(errors) = compiled.validate(&raw) {
        return Err(LoadError::Schema(errors.map(|e| format!("{}: {}", e.instance_path, e)).collect()));
    }

    let pack: Pack = serde_json::from_value(raw).map_err(LoadError::Json)?;
    let problems = consistency(&pack);
    if problems.is_empty() {
        Ok(pack)
    } else {
        Err(LoadError::Invalid(problems))
    }
}

fn find_open(v: &Value, path: String, out: &mut Vec<(String, String)>) {
    match v {
        Value::Object(map) => {
            for (k, child) in map {
                let here = format!("{path}/{k}");
                match (k.as_str(), child) {
                    ("tier", Value::String(s)) if s == "open" => out.push((here.clone(), "tier \"open\"".into())),
                    ("span" | "tier_span", Value::String(s)) if s.contains("[open]") => {
                        out.push((here.clone(), "a span carrying the [open] tag".into()))
                    }
                    _ => {}
                }
                find_open(child, here, out);
            }
        }
        Value::Array(items) => {
            for (i, child) in items.iter().enumerate() {
                find_open(child, format!("{path}/{i}"), out);
            }
        }
        _ => {}
    }
}

fn consistency(pack: &Pack) -> Vec<String> {
    let mut problems = Vec::new();
    let mut check_param = |at: &str, p: &Parameter| {
        if let (Some(v), Some(r)) = (p.value, &p.valid_range) {
            if v < r.min || v > r.max {
                problems.push(format!("{at}/{}: value {v} lies outside its own valid range [{}, {}]", p.name, r.min, r.max));
            }
        }
    };
    for (node, sets) in pack.parameterised() {
        for s in sets {
            for p in &s.parameters {
                check_param(&format!("{node}#{}", s.id), p);
            }
        }
    }
    for s in &pack.scenarios {
        for p in &s.parameters {
            check_param(&format!("scenario {}", s.id), p);
        }
    }
    for x in &pack.exposures {
        for p in &x.parameters {
            check_param(&format!("exposure {}", x.node), p);
        }
    }
    for c in &pack.costs {
        let mut keys: Vec<&str> = c.by_key.iter().flatten().map(|k| k.key.as_str()).collect();
        keys.sort_unstable();
        if keys.windows(2).any(|w| w[0] == w[1]) {
            problems.push(format!("{} cost: a key appears twice", c.node));
        }
        let values = c.value.into_iter().chain(c.by_key.iter().flatten().map(|k| k.value));
        let bounds = c.distribution.iter().flat_map(|d| [d.min, d.max, d.mean]).flatten();
        if values.chain(bounds).any(|v| v < 0.0) {
            problems.push(format!("{} cost: a cost is 0 or more", c.node));
        }
    }
    for r in &pack.revenues {
        problems.extend(revenue_problems(r));
    }
    for v in &pack.values {
        if !matches!(v.unit.per, Per::Dwelling | Per::SquareFoot) {
            problems.push(format!("{} value: a value is per dwelling or per ft^2 of floor", v.node));
        }
        let mut keys: Vec<&str> = v.by_key.iter().flatten().map(|k| k.key.as_str()).collect();
        keys.sort_unstable();
        if keys.windows(2).any(|w| w[0] == w[1]) {
            problems.push(format!("{} value: a key appears twice", v.node));
        }
        if v.value.into_iter().chain(v.by_key.iter().flatten().map(|k| k.value)).any(|x| x < 0.0) {
            problems.push(format!("{} value: a value is 0 or more", v.node));
        }
    }
    for i in &pack.price_indices {
        problems.extend(index_problems(i));
    }
    for f in &pack.fixtures {
        problems.extend(fixture_refs(pack, f));
    }
    let mut ids: Vec<&str> = pack.fixtures.iter().map(|f| f.id.as_str()).collect();
    ids.sort_unstable();
    for w in ids.windows(2) {
        if w[0] == w[1] {
            problems.push(format!("fixture id {} appears twice", w[0]));
        }
    }
    problems
}

fn revenue_problems(r: &Revenue) -> Vec<String> {
    use crate::units::RatePer;
    let mut problems = Vec::new();
    let mut say = |m: &str| problems.push(format!("{} revenue: {m}", r.node));
    let fits = matches!(
        (r.component, r.unit.per),
        (Component::Fixed, RatePer::AccountMonth) | (Component::Volumetric, RatePer::Ccf) | (Component::AdValorem, RatePer::HundredDollars)
    );
    if !fits {
        say("its unit does not fit its component");
    }
    if r.component == Component::AdValorem && r.year_note.is_none() {
        say("an ad-valorem rate needs a year_note for the year it was levied");
    }
    if r.blocks.is_some() && r.component != Component::Volumetric {
        say("only a volumetric rate goes by blocks");
    }
    if r.blocks.is_some() && r.tier == Tier::Verified {
        say("a rate by blocks rests on the reading that they apply slice by slice, so it is inference");
    }
    let mut keys: Vec<&str> = r.by_key.iter().flatten().map(|k| k.key.as_str()).collect();
    keys.sort_unstable();
    if keys.windows(2).any(|w| w[0] == w[1]) {
        say("a key appears twice");
    }
    let blocks = r.blocks.as_deref().unwrap_or_default();
    let values = r.value.into_iter().chain(r.by_key.iter().flatten().map(|k| k.value)).chain(blocks.iter().map(|b| b.value));
    if values.into_iter().any(|v| v < 0.0) {
        say("a rate is 0 or more");
    }
    if let Some((last, rest)) = blocks.split_last() {
        let starts_at_0 = blocks[0].from == 0.0;
        let joined = rest.iter().zip(&blocks[1..]).all(|(b, next)| b.to.is_some_and(|t| t > b.from && t == next.from));
        if !starts_at_0 || !joined || last.to.is_some_and(|t| t <= last.from) {
            say("blocks start at 0 and each begins where the one before ends, only the last open");
        }
    }
    let points = r.design_points.as_deref().unwrap_or_default();
    let mut keys: Vec<&str> = points.iter().map(|p| p.key.as_str()).collect();
    keys.sort_unstable();
    if keys.windows(2).any(|w| w[0] == w[1]) {
        say("a design point's key appears twice");
    }
    if points.iter().any(|p| p.value.is_nan() || p.value < 0.0) {
        say("a design point is 0 or more");
    }
    if points.iter().any(|p| matches!(p.unit, PointUnit::Rate(u) if u != r.unit)) {
        say("a design point in a rate's unit is in the line's own");
    }
    if points.iter().any(|p| p.year.is_some() && p.unit.year().is_some()) {
        say("a design point's year is in its unit or beside it, not both");
    }
    problems
}

fn index_problems(i: &PriceIndex) -> Vec<String> {
    let mut problems = Vec::new();
    if i.unit != Unit::Index {
        problems.push(format!("{} price index: its values are in unit index", i.node));
    }
    let fits = |y: &str| match i.period {
        IndexPeriod::AnnualAverage | IndexPeriod::January => y.len() == 4,
        IndexPeriod::Quarterly => y.len() == 7 && y.as_bytes()[5] == b'Q',
        IndexPeriod::Monthly => y.len() == 7 && y.as_bytes()[5] != b'Q',
    };
    if let Some(v) = i.values.iter().find(|v| !fits(&v.year)) {
        problems.push(format!("{} price index: {} is not a {:?} key", i.node, v.year, i.period));
    }
    let mut years: Vec<&str> = i.values.iter().map(|v| v.year.as_str()).collect();
    years.sort_unstable();
    if years.windows(2).any(|w| w[0] == w[1]) {
        problems.push(format!("{} price index: a year appears twice", i.node));
    }
    problems
}

fn fixture_refs(pack: &Pack, f: &Fixture) -> Vec<String> {
    let mut problems = Vec::new();
    match pack.models.iter().find(|m| m.node == f.model) {
        None => problems.push(format!("fixture {}: model {} is not in the pack", f.id, f.model)),
        Some(m) => {
            for s in &f.parameter_sets {
                if m.parameter_set(s).is_none() {
                    problems.push(format!("fixture {}: {} has no parameter set {s}", f.id, f.model));
                }
            }
        }
    }
    if !pack.scenarios.iter().any(|s| s.id == f.scenario) {
        problems.push(format!("fixture {}: scenario {} is not in the pack", f.id, f.scenario));
    }
    if f.target.band.is_none() && f.target.value.is_none() {
        problems.push(format!("fixture {}: target has neither a value nor a band", f.id));
    }
    problems
}

/// Every value in the pack held at `[inference]`, for debug and tuning tools to surface.
pub fn inference_uses(pack: &Pack) -> Vec<InferenceUse<'_>> {
    let mut out = Vec::new();
    for (node, sets) in pack.parameterised() {
        for s in sets {
            for p in &s.parameters {
                push_param(&mut out, format!("{node}#{}/{}", s.id, p.name), p);
            }
        }
    }
    for s in &pack.scenarios {
        for p in &s.parameters {
            push_param(&mut out, format!("scenario/{}/{}", s.id, p.name), p);
        }
    }
    for c in &pack.costs {
        if c.tier == Tier::Inference {
            let unit = "money";
            match &c.by_key {
                Some(keys) => out.extend(keys.iter().map(|k| InferenceUse {
                    location: format!("cost/{}/{}", c.node, k.key),
                    value: Some(k.value),
                    unit,
                    source: &k.source,
                })),
                None => out.push(InferenceUse { location: format!("cost/{}", c.node), value: c.value, unit, source: &c.source }),
            }
        }
    }
    for r in pack.revenues.iter().filter(|r| r.tier == Tier::Inference) {
        let unit = "money";
        let keyed = r.by_key.iter().flatten().map(|k| (format!("revenue/{}/{}", r.node, k.key), k.value, &k.source));
        let blocks = r.blocks.iter().flatten().map(|b| (format!("revenue/{}/from {}", r.node, b.from), b.value, &b.source));
        let one = r.value.map(|v| (format!("revenue/{}", r.node), v, &r.source));
        out.extend(keyed.chain(blocks).chain(one).map(|(location, v, source)| InferenceUse { location, value: Some(v), unit, source }));
    }
    // A design point carries its own tier, so it is listed whatever its line's.
    for r in &pack.revenues {
        out.extend(r.design_points.iter().flatten().filter(|p| p.tier == Tier::Inference).map(|p| InferenceUse {
            location: format!("revenue/{}/point {}", r.node, p.key),
            value: Some(p.value),
            unit: "point",
            source: &p.source,
        }));
    }
    for v in pack.values.iter().filter(|v| v.tier == Tier::Inference) {
        let unit = "money";
        let keyed = v.by_key.iter().flatten().map(|k| (format!("value/{}/{}", v.node, k.key), k.value, &k.source));
        let one = v.value.map(|x| (format!("value/{}", v.node), x, &v.source));
        out.extend(keyed.chain(one).map(|(location, value, source)| InferenceUse { location, value: Some(value), unit, source }));
    }
    for i in pack.price_indices.iter().filter(|i| i.tier == Tier::Inference) {
        out.extend(i.values.iter().map(|v| InferenceUse {
            location: format!("price-index/{}/{}", i.node, v.year),
            value: Some(v.value),
            unit: "index",
            source: &i.source,
        }));
    }
    for x in &pack.exposures {
        for p in &x.parameters {
            push_param(&mut out, format!("exposure/{}/{}", x.node, p.name), p);
        }
        for p in x.periods.iter().filter(|p| p.tier == Tier::Inference) {
            out.push(InferenceUse { location: format!("exposure/{}/period/{}", x.node, p.name), value: None, unit: "", source: &p.source });
        }
    }
    for e in &pack.effects {
        if let Some(t) = e.magnitude.as_ref().and_then(|m| m.threshold.as_ref()).filter(|t| t.tier == Tier::Inference) {
            out.push(InferenceUse {
                location: format!("effect/{}/threshold", e.id),
                value: Some(t.value),
                unit: t.unit.symbol(),
                source: &t.source,
            });
        }
        if e.tier == Tier::Inference {
            out.push(InferenceUse {
                location: format!("effect/{}", e.id),
                value: e.magnitude.as_ref().map(|m| m.value),
                unit: e.magnitude.as_ref().map_or("", |m| m.unit.symbol()),
                source: &e.source,
            });
        }
    }
    for f in &pack.fixtures {
        if f.target.tier == Tier::Inference {
            out.push(InferenceUse {
                location: format!("fixture/{}/target", f.id),
                value: f.target.value,
                unit: f.target.unit.symbol(),
                source: &f.target.source,
            });
        }
    }
    out
}

fn push_param<'a>(out: &mut Vec<InferenceUse<'a>>, location: String, p: &'a Parameter) {
    if p.tier == Tier::Inference {
        out.push(InferenceUse { location: location.clone(), value: p.value, unit: p.unit.symbol(), source: &p.source });
    }
    if let Some(r) = &p.valid_range {
        if r.tier == Tier::Inference {
            out.push(InferenceUse { location: format!("{location}/valid_range"), value: None, unit: p.unit.symbol(), source: &r.source });
        }
    }
}
