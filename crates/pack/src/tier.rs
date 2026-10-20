//! Evidence tiers, as the corpora tag their claims.

use serde::{Deserialize, Serialize};
use std::fmt;

/// A tier the engine accepts. `[open]` has no variant: the loader refuses it before a pack is
/// ever deserialized into these types (see [`crate::load()`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Tier {
    Verified,
    /// Used, and surfaced as such in debug and tuning tools.
    Inference,
}

impl Tier {
    /// The claim tag as it appears in corpus prose.
    pub fn tag(self) -> &'static str {
        match self {
            Tier::Verified => "[verified]",
            Tier::Inference => "[inference]",
        }
    }
}

impl fmt::Display for Tier {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.tag())
    }
}
