//! Mirrors the corpora's class vocabulary into this repo's `.yidam/corpus/`, so that
//! `yidam check-diff` can ask whether a type the engine adds is one some corpus names.
//!
//! For each corpus in corpora.toml, it reads every `.ont.yml` at the commit the pack is pinned
//! at, with `git -C <corpus> show <pack_commit>:<path>`. That is read-only: nothing is written
//! to a corpus. It keeps names only (the class, its property names, and its edges'
//! relationship, target and direction) and merges a class that several corpora declare into
//! one file, because yidam takes a class's name from its file's stem and reads only the top of
//! `.yidam/corpus/`. Each file opens with a header naming every corpus and commit it came from.
//!
//! A mirrored class holds no instances and no claims. A corpus class whose name is one of this
//! corpus's own classes is refused rather than merged.
//!
//! Usage: cargo run -p pack --bin mirror-ontologies             # write the mirror
//!        cargo run -p pack --bin mirror-ontologies -- --check  # fail if it is behind its pins

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::process::{Command, ExitCode};

use pack::defaults::{corpora, pins};
use serde::Serialize;
use serde_yaml_ng::Value;

const HEADER: &str = "# Mirrored by `cargo run -p pack --bin mirror-ontologies`; do not edit.";

fn main() -> ExitCode {
    let check = std::env::args().skip(1).any(|a| a == "--check");
    match run(check) {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::FAILURE,
        Err(e) => {
            eprintln!("mirror-ontologies: {e}");
            ExitCode::from(2)
        }
    }
}

#[derive(Default)]
struct Class {
    label: Option<String>,
    sources: Vec<String>,
    properties: BTreeSet<String>,
    edges: BTreeSet<Edge>,
}

#[derive(Serialize, PartialEq, Eq, PartialOrd, Ord)]
struct Edge {
    relationship: String,
    target: String,
    direction: String,
}

#[derive(Serialize)]
struct Prop<'a> {
    name: &'a str,
}

#[derive(Serialize)]
struct Mirrored<'a> {
    class: &'a str,
    label: String,
    description: String,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    properties: Vec<Prop<'a>>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    edges: Vec<&'a Edge>,
}

fn run(check: bool) -> Result<bool, String> {
    let root = pack::repo_root()?;
    let text = std::fs::read_to_string(root.join("corpora.toml")).map_err(|e| format!("corpora.toml: {e}"))?;
    let paths: BTreeMap<String, String> = corpora(&text)?.into_iter().collect();
    let corpus_dir = root.join(".yidam/corpus");
    let (own, existing) = ontology_files(&corpus_dir)?;

    let mut classes: BTreeMap<String, Class> = BTreeMap::new();
    for pin in pins(&text)? {
        let Some(commit) = pin.pack_commit else { continue };
        let corpus_root = root.join(&paths[&pin.corpus]);
        let listing = git(&corpus_root, &["ls-tree", "--name-only", &commit, ".yidam/corpus/"])?;
        for path in listing.lines().filter(|p| p.ends_with(".ont.yml")) {
            let stem = path.rsplit('/').next().unwrap_or(path).trim_end_matches(".ont.yml").to_owned();
            if own.contains(&stem) {
                return Err(format!(
                    "{} declares `{stem}` at {}, which is one of this corpus's own classes",
                    pin.corpus,
                    &commit[..7]
                ));
            }
            let body = git(&corpus_root, &["show", &format!("{commit}:{path}")])?;
            let v: Value = serde_yaml_ng::from_str(&body).map_err(|e| format!("{} {path}: {e}", pin.corpus))?;
            let c = classes.entry(stem).or_default();
            c.sources.push(format!("{} at {} ({path})", pin.corpus, &commit[..7]));
            if c.label.is_none() {
                c.label = v.get("label").and_then(Value::as_str).map(str::to_owned);
            }
            for p in seq(&v, "properties") {
                if let Some(n) = p.get("name").and_then(Value::as_str) {
                    c.properties.insert(n.to_owned());
                }
            }
            for e in seq(&v, "edges") {
                let field = |k: &str| e.get(k).and_then(Value::as_str).unwrap_or_default().to_owned();
                c.edges.insert(Edge { relationship: field("relationship"), target: field("target"), direction: field("direction") });
            }
        }
    }

    let mut want: BTreeMap<String, String> = BTreeMap::new();
    for (name, c) in &classes {
        want.insert(format!("{name}.ont.yml"), render(name, c)?);
    }

    let mut stale = Vec::new();
    for (file, text) in &want {
        let have = std::fs::read_to_string(corpus_dir.join(file)).ok();
        if have.as_deref() != Some(text.as_str()) {
            stale.push(format!("{file}: {}", if have.is_some() { "differs from its pin" } else { "missing" }));
        }
    }
    for file in existing.iter().filter(|f| !want.contains_key(*f)) {
        stale.push(format!("{file}: no corpus declares it at its pin"));
    }

    if check {
        if stale.is_empty() {
            println!("ok: {} mirrored classes match the corpora at their pins", want.len());
            return Ok(true);
        }
        for line in &stale {
            println!("  STALE {line}");
        }
        println!("{} of the mirror is behind its pins; run `cargo run -p pack --bin mirror-ontologies`", stale.len());
        return Ok(false);
    }

    for file in existing.iter().filter(|f| !want.contains_key(*f)) {
        std::fs::remove_file(corpus_dir.join(file)).map_err(|e| format!("{file}: {e}"))?;
    }
    for (file, text) in &want {
        std::fs::write(corpus_dir.join(file), text).map_err(|e| format!("{file}: {e}"))?;
    }
    println!("{} mirrored classes written; {} files changed", want.len(), stale.len());
    Ok(true)
}

/// This corpus's own classes, and the mirrored files already present, by file name.
fn ontology_files(dir: &Path) -> Result<(BTreeSet<String>, BTreeSet<String>), String> {
    let mut own = BTreeSet::new();
    let mut mirrored = BTreeSet::new();
    for entry in std::fs::read_dir(dir).map_err(|e| format!("{}: {e}", dir.display()))? {
        let name = entry.map_err(|e| e.to_string())?.file_name().to_string_lossy().into_owned();
        let Some(stem) = name.strip_suffix(".ont.yml") else { continue };
        let text = std::fs::read_to_string(dir.join(&name)).map_err(|e| format!("{name}: {e}"))?;
        if text.starts_with(HEADER) {
            mirrored.insert(name);
        } else {
            own.insert(stem.to_owned());
        }
    }
    Ok((own, mirrored))
}

fn render(name: &str, c: &Class) -> Result<String, String> {
    let corpora: Vec<&str> = c.sources.iter().map(|s| s.split(' ').next().unwrap_or(s)).collect();
    let doc = Mirrored {
        class: name,
        label: format!("{} (mirrored)", c.label.as_deref().unwrap_or(name)),
        description: format!(
            "The class `{name}` as {} {} it, mirrored by name only so that `yidam check-diff` \
             knows the name. It is not a class of this corpus, holds no instances, and makes no claim.",
            corpora.join(", "),
            if corpora.len() == 1 { "declares" } else { "declare" }
        ),
        properties: c.properties.iter().map(|n| Prop { name: n }).collect(),
        edges: c.edges.iter().collect(),
    };
    let body = serde_yaml_ng::to_string(&doc).map_err(|e| format!("{name}: {e}"))?;
    let mut out = format!("{HEADER}\n# Names only, from:\n");
    for s in &c.sources {
        out.push_str(&format!("#   {s}\n"));
    }
    out.push_str(&body);
    Ok(out)
}

fn seq<'a>(v: &'a Value, key: &str) -> impl Iterator<Item = &'a Value> {
    v.get(key).and_then(Value::as_sequence).into_iter().flatten()
}

/// Runs a read-only git command in a corpus.
fn git(dir: &Path, args: &[&str]) -> Result<String, String> {
    let out = Command::new("git").arg("-C").arg(dir).args(args).output().map_err(|e| format!("git: {e}"))?;
    if !out.status.success() {
        return Err(format!("git -C {} {}: {}", dir.display(), args.join(" "), String::from_utf8_lossy(&out.stderr).trim()));
    }
    Ok(String::from_utf8_lossy(&out.stdout).into_owned())
}
