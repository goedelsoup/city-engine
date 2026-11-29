//! Fails if any span a pack records no longer appears, character for character, in the corpus
//! node it names, or if the tag governing it is not the tier the pack records. A gameplay
//! default or harness rule that runs a value its pack omits (`gap_kind = "unexported"`) is held to
//! its node the same way, across the node's line wraps.
//!
//! Usage: cargo run -p pack --bin check-spans [PACK.json ...]   (default: every packs/*.json)

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::process::{Command, ExitCode};

use pack::defaults::{corpora, load_choices, GapKind};

fn main() -> ExitCode {
    match run() {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::FAILURE,
        Err(e) => {
            eprintln!("check-spans: {e}");
            ExitCode::from(2)
        }
    }
}

fn run() -> Result<bool, String> {
    let root = pack::repo_root()?;
    let corpora: BTreeMap<String, String> =
        corpora(&std::fs::read_to_string(root.join("corpora.toml")).map_err(|e| e.to_string())?)?.into_iter().collect();
    let args: Vec<PathBuf> = std::env::args().skip(1).map(PathBuf::from).collect();
    let paths = if args.is_empty() { pack::pack_paths(&root)? } else { args };

    let mut all_ok = true;
    for path in paths {
        let p = pack::load(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        let rel = corpora.get(&p.corpus).ok_or_else(|| format!("{}: corpus {} not in corpora.toml", path.display(), p.corpus))?;
        let corpus_root = root.join(rel);
        // The corpus's own pinned CLI, never one from PATH.
        let yidam = corpus_root.join(".yidam/bin/yidam");
        let bodies = pack::spans::fetch_bodies(&yidam, &corpus_root, &pack::spans::classes(&p))?;

        let head = Command::new("git")
            .arg("-C")
            .arg(&corpus_root)
            .args(["rev-parse", "HEAD"])
            .output()
            .ok()
            .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_owned())
            .unwrap_or_default();
        let cited = pack::spans::cited(&p).len();
        println!("{} — {} at {}", path.display(), p.corpus, &head[..head.len().min(12)]);
        if head != p.corpus_commit {
            println!("  note: pack was read at {}; checking against the corpus as it is now", &p.corpus_commit[..12]);
        }
        let problems = pack::spans::check(&p, &bodies);
        if problems.is_empty() {
            println!("  ok: {cited} spans hold, across {} nodes", pack::spans::named_nodes(&p).len());
        } else {
            all_ok = false;
            for line in &problems {
                println!("  FAIL {line}");
            }
            println!("  {} of {cited} citations failed", problems.len());
        }
    }
    all_ok &= unexported(&root, &corpora)?;
    Ok(all_ok)
}

/// Each gameplay default or harness rule read from a node its pack omits, or declining a value
/// a node holds: the span it quotes must still appear in that node, carrying the tier it records. A node's prose is wrapped in
/// lines, so a span that runs across a wrap is compared with each run of whitespace as one
/// space; every other character must match.
fn unexported(root: &std::path::Path, corpora: &BTreeMap<String, String>) -> Result<bool, String> {
    let mut ok = true;
    for file in ["gameplay-defaults.toml", "conformance/harness.toml"] {
        ok &= unexported_in(root, corpora, file)?;
    }
    Ok(ok)
}

fn unexported_in(root: &std::path::Path, corpora: &BTreeMap<String, String>, file: &str) -> Result<bool, String> {
    let known: Vec<&str> = corpora.keys().map(String::as_str).collect();
    let choices = load_choices(&root.join(file), &known)?;
    let entries: Vec<_> = choices.entries.iter().filter(|c| matches!(c.gap_kind, GapKind::Unexported | GapKind::Declined)).collect();
    if entries.is_empty() {
        return Ok(true);
    }
    let declined = entries.iter().filter(|c| c.gap_kind == GapKind::Declined).count();
    println!("{file} — {} values read from nodes their packs omit, {declined} declined", entries.len() - declined);
    let mut problems = Vec::new();
    for c in &entries {
        let (Some(node), Some(span), Some(tier)) = (c.omitted_node.as_ref().or(c.declined_node.as_ref()), &c.span, c.tier) else {
            continue;
        };
        let corpus_root = root.join(&corpora[&c.corpus]);
        let class = node.split('/').next().unwrap_or(node).to_owned();
        let bodies = pack::spans::fetch_bodies(&corpus_root.join(".yidam/bin/yidam"), &corpus_root, &[class].into())?;
        match bodies.get(node) {
            None => problems.push(format!("{} ({node}): not a node {} resolves", c.id, c.corpus)),
            Some(body) if !collapse(body).contains(&collapse(span)) => {
                problems.push(format!("{} ({node}): span no longer appears verbatim: {span:?}", c.id))
            }
            Some(_) if !span.contains(tier.tag()) => problems.push(format!("{} ({node}): span does not carry {tier}", c.id)),
            Some(_) => {}
        }
    }
    if problems.is_empty() {
        println!("  ok: {} spans hold", entries.len());
    } else {
        for line in &problems {
            println!("  FAIL {line}");
        }
    }
    Ok(problems.is_empty())
}

/// The text with each run of whitespace as one space.
fn collapse(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}
