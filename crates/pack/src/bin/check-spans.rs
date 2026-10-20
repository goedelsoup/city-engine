//! Fails if any span a pack records no longer appears, character for character, in the corpus
//! node it names, or if the tag governing it is not the tier the pack records.
//!
//! Usage: cargo run -p pack --bin check-spans [PACK.json ...]   (default: every packs/*.json)

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::process::{Command, ExitCode};

use pack::defaults::corpora;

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
    Ok(all_ok)
}
