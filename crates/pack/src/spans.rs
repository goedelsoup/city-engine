//! Holding a pack to its corpus: every span must still appear, character for character, in the
//! node it names, and the claim tag governing it must be the tier the pack records. The same
//! idea as `yidam derive check`, applied from the consumer's side.
//!
//! Node text is read through the corpus's own pinned `yidam query --select body`, never by
//! opening corpus files, so a node the graph does not resolve is reported as missing.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::process::Command;

use crate::model::{Pack, Source};
use crate::tier::Tier;

/// How far, in bytes, a `tier_span` may sit from the span it governs. A heuristic: it catches a
/// tag borrowed from an unrelated paragraph, not every misattribution.
pub const TIER_SPAN_REACH: usize = 600;

/// Which class names a node path belongs to.
fn class_of(node: &str) -> &str {
    node.split('/').next().unwrap_or(node)
}

/// Every node body of the given classes, keyed by `class/name.yml`.
pub fn fetch_bodies(yidam: &Path, root: &Path, classes: &BTreeSet<String>) -> Result<BTreeMap<String, String>, String> {
    let mut bodies = BTreeMap::new();
    for class in classes {
        let out = Command::new(yidam)
            .args(["query", class, "--select", "node,body", "--format", "json", "--limit", "100000", "--root"])
            .arg(root)
            .output()
            .map_err(|e| format!("cannot run {}: {e}", yidam.display()))?;
        if !out.status.success() {
            return Err(format!("yidam query {class} failed: {}", String::from_utf8_lossy(&out.stderr).trim()));
        }
        let report: serde_json::Value = serde_json::from_slice(&out.stdout).map_err(|e| format!("yidam query {class}: not JSON: {e}"))?;
        if let Some(rejected) = report.get("rejected").filter(|r| !r.is_null()) {
            return Err(format!("yidam query {class} rejected: {rejected}"));
        }
        for r in report["results"].as_array().into_iter().flatten() {
            if let (Some(node), Some(body)) = (r["node"].as_str(), r["body"].as_str()) {
                bodies.insert(node.to_owned(), body.to_owned());
            }
        }
    }
    Ok(bodies)
}

/// A source together with the tier its value claims, and where in the pack it sits.
pub struct Cited<'a> {
    pub location: String,
    pub source: &'a Source,
    /// `None` for a formulation, which may carry either accepted tag.
    pub tier: Option<Tier>,
}

/// Every source in the pack.
pub fn cited(pack: &Pack) -> Vec<Cited<'_>> {
    let mut out = Vec::new();
    for m in &pack.models {
        out.push(Cited { location: format!("{} formulation", m.node), source: &m.formulation, tier: None });
        for s in &m.parameter_sets {
            for p in &s.parameters {
                push_param(&mut out, format!("{}#{}/{}", m.node, s.id, p.name), p);
            }
        }
    }
    for t in &pack.source_terms {
        out.push(Cited { location: format!("{} formulation", t.node), source: &t.formulation, tier: None });
        for s in &t.parameter_sets {
            for p in &s.parameters {
                push_param(&mut out, format!("{}#{}/{}", t.node, s.id, p.name), p);
            }
        }
    }
    for c in &pack.costs {
        out.push(Cited { location: format!("{} cost", c.node), source: &c.source, tier: Some(c.tier) });
        out.push(Cited { location: format!("{} scope", c.node), source: &c.scope, tier: None });
        for k in c.by_key.iter().flatten() {
            out.push(Cited { location: format!("{} cost/{}", c.node, k.key), source: &k.source, tier: Some(c.tier) });
        }
    }
    for r in &pack.revenues {
        out.push(Cited { location: format!("{} revenue", r.node), source: &r.source, tier: Some(r.tier) });
        out.push(Cited { location: format!("{} scope", r.node), source: &r.scope, tier: None });
        for k in r.by_key.iter().flatten() {
            out.push(Cited { location: format!("{} revenue/{}", r.node, k.key), source: &k.source, tier: Some(r.tier) });
        }
        for b in r.blocks.iter().flatten() {
            out.push(Cited { location: format!("{} revenue/from {}", r.node, b.from), source: &b.source, tier: Some(r.tier) });
        }
        for p in r.design_points.iter().flatten() {
            out.push(Cited { location: format!("{} revenue/point {}", r.node, p.key), source: &p.source, tier: Some(p.tier) });
        }
    }
    for v in &pack.values {
        out.push(Cited { location: format!("{} value", v.node), source: &v.source, tier: Some(v.tier) });
        out.push(Cited { location: format!("{} scope", v.node), source: &v.scope, tier: None });
        for k in v.by_key.iter().flatten() {
            out.push(Cited { location: format!("{} value/{}", v.node, k.key), source: &k.source, tier: Some(v.tier) });
        }
    }
    for i in &pack.price_indices {
        out.push(Cited { location: format!("{} price index", i.node), source: &i.source, tier: Some(i.tier) });
    }
    for s in &pack.scenarios {
        for p in &s.parameters {
            push_param(&mut out, format!("scenario/{}/{}", s.id, p.name), p);
        }
    }
    for x in &pack.exposures {
        for p in &x.parameters {
            push_param(&mut out, format!("exposure/{}/{}", x.node, p.name), p);
        }
        for p in &x.periods {
            out.push(Cited { location: format!("exposure/{}/period/{}", x.node, p.name), source: &p.source, tier: Some(p.tier) });
        }
    }
    for e in &pack.effects {
        out.push(Cited { location: format!("effect/{}", e.id), source: &e.source, tier: Some(e.tier) });
        if let Some(t) = e.magnitude.as_ref().and_then(|m| m.threshold.as_ref()) {
            out.push(Cited { location: format!("effect/{}/threshold", e.id), source: &t.source, tier: Some(t.tier) });
        }
    }
    for f in &pack.fixtures {
        let t = &f.target;
        out.push(Cited { location: format!("fixture/{}/target", f.id), source: &t.source, tier: Some(t.tier) });
        if let Some(b) = &t.band_source {
            out.push(Cited { location: format!("fixture/{}/band", f.id), source: b, tier: Some(t.tier) });
        }
        if let Some(crate::model::Tolerance::Absolute { source, .. } | crate::model::Tolerance::Relative { source, .. }) = &f.tolerance {
            out.push(Cited { location: format!("fixture/{}/tolerance", f.id), source, tier: None });
        }
    }
    out
}

fn push_param<'a>(out: &mut Vec<Cited<'a>>, location: String, p: &'a crate::model::Parameter) {
    out.push(Cited { location: location.clone(), source: &p.source, tier: Some(p.tier) });
    if let Some(r) = &p.valid_range {
        out.push(Cited { location: format!("{location}/valid_range"), source: &r.source, tier: Some(r.tier) });
    }
}

/// Every node the pack names, spans or not.
pub fn named_nodes(pack: &Pack) -> BTreeSet<String> {
    let mut nodes: BTreeSet<String> = cited(pack).iter().map(|c| c.source.node.clone()).collect();
    for (node, _) in pack.parameterised() {
        nodes.insert(node.to_owned());
    }
    nodes.extend(pack.exposures.iter().map(|x| x.node.clone()));
    for e in &pack.effects {
        nodes.extend([e.cause.clone(), e.mechanism.clone(), e.measure.clone()]);
    }
    for f in &pack.fixtures {
        nodes.extend([f.finding.clone(), f.model.clone()]);
    }
    nodes
}

pub fn classes(pack: &Pack) -> BTreeSet<String> {
    named_nodes(pack).iter().map(|n| class_of(n).to_owned()).collect()
}

/// Problems found, one line each. Empty means the pack holds.
pub fn check(pack: &Pack, bodies: &BTreeMap<String, String>) -> Vec<String> {
    let mut problems = Vec::new();
    for node in named_nodes(pack) {
        if !bodies.contains_key(&node) {
            problems.push(format!("{node}: not a node the corpus resolves"));
        }
    }
    for c in cited(pack) {
        let Some(body) = bodies.get(&c.source.node) else { continue };
        let at = format!("{} ({})", c.location, c.source.node);
        let span_positions: Vec<usize> = body.match_indices(&c.source.span).map(|(i, _)| i).collect();
        if span_positions.is_empty() {
            problems.push(format!("{at}: span no longer appears verbatim: {:?}", c.source.span));
            continue;
        }
        let governing = c.source.tier_span.as_deref().unwrap_or(&c.source.span);
        let gov_positions: Vec<usize> = body.match_indices(governing).map(|(i, _)| i).collect();
        if gov_positions.is_empty() {
            problems.push(format!("{at}: tier_span no longer appears verbatim: {governing:?}"));
            continue;
        }
        let near = gov_positions.iter().any(|&g| span_positions.iter().any(|&s| s.abs_diff(g) <= TIER_SPAN_REACH));
        if !near {
            problems.push(format!("{at}: tier_span is more than {TIER_SPAN_REACH} bytes from the span it governs"));
        }
        match c.tier {
            Some(t) if !governing.contains(t.tag()) => {
                problems.push(format!("{at}: recorded tier {t} but the governing text {governing:?} does not carry it"))
            }
            None if !(governing.contains("[verified]") || governing.contains("[inference]")) => {
                problems.push(format!("{at}: no [verified] or [inference] tag governs {governing:?}"))
            }
            _ => {}
        }
    }
    // A series' scope, base and values sit in its node's typed properties, out of reach of any
    // tag; each must appear verbatim, and the series' source governs their tier.
    for i in &pack.price_indices {
        let Some(body) = bodies.get(&i.node) else { continue };
        let quoted = [("scope", &i.scope)].into_iter().chain(i.base.iter().map(|b| ("base", b)));
        let values = i.values.iter().map(|v| (v.year.as_str(), &v.span));
        for (what, span) in quoted.chain(values) {
            if !body.contains(span.as_str()) {
                problems.push(format!("{} price index/{what}: span no longer appears verbatim: {span:?}", i.node));
            }
        }
    }
    problems
}
