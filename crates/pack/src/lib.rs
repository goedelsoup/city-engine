//! The consumer side of the corpus contract (docs/corpus-contract.md).
//!
//! - [`load()`] reads an engine pack, refuses `[open]` claims, and checks it against
//!   `schema/engine-pack.schema.json` and its own references.
//! - [`load::inference_uses`] lists every `[inference]` value, for debug and tuning tools.
//! - [`defaults`] reads the engine's own labelled choices: gameplay defaults and harness rules.
//! - [`spans`] holds a pack's spans to the corpus they quote.

pub mod defaults;
pub mod load;
pub mod model;
pub mod spans;
pub mod tier;
pub mod units;

pub use load::{inference_uses, load, load_str, LoadError};
pub use model::*;
pub use tier::Tier;
pub use units::{MoneyStock, MoneyUnit, PointUnit, RevenueUnit, Unit};

/// The city-engine checkout: the nearest directory at or above the current one holding
/// corpora.toml.
pub fn repo_root() -> Result<std::path::PathBuf, String> {
    let mut dir = std::env::current_dir().map_err(|e| e.to_string())?;
    loop {
        if dir.join("corpora.toml").is_file() {
            return Ok(dir);
        }
        if !dir.pop() {
            return Err("no corpora.toml at or above the current directory".into());
        }
    }
}

/// Every pack under `packs/`, sorted.
pub fn pack_paths(root: &std::path::Path) -> Result<Vec<std::path::PathBuf>, String> {
    let mut paths: Vec<_> = std::fs::read_dir(root.join("packs"))
        .map_err(|e| format!("packs/: {e}"))?
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.extension().is_some_and(|x| x == "json"))
        .collect();
    paths.sort();
    Ok(paths)
}
