//! Engine choices: values the engine supplies itself because a corpus does not. They live in
//! `gameplay-defaults.toml` (what the game runs on) and `conformance/harness.toml` (how the
//! harness judges a fixture where the corpus states no tolerance or definition). Both use one
//! entry shape, and the loader refuses an entry that does not say it is not a corpus claim and
//! which gap it fills.

use std::path::Path;

use serde::Deserialize;

use crate::tier::Tier;
use crate::units::Unit;

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ChoicesFile {
    #[serde(default, rename = "entry")]
    pub entries: Vec<Choice>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum GapKind {
    /// The corpus holds the claim as `[open]`, so it is not exported.
    Open,
    /// The corpus says nothing on it: no node, model or stated figure exists.
    Absent,
    /// The corpus exports several candidates and names none for this use, so the engine picks
    /// one. The values still come from the pack; only the pick is the engine's.
    Selection,
    /// The corpus holds the value at `[verified]` or `[inference]`, but its pack leaves it out,
    /// as its omissions list says (most often for a unit the engine schema lacked). The entry
    /// names the node and quotes the span the value is read from, with its tier, and
    /// check-spans holds that span to the node as it does a pack's. It is deleted once the pack
    /// carries the value.
    Unexported,
    /// The corpus holds a value at `[verified]` or `[inference]` and the engine runs on
    /// another, by choice. The entry names the node and quotes the span it declines, with its
    /// tier, and check-spans holds that span to the node, so the day the node changes the entry
    /// is read again. The value is the engine's and need not appear in the span.
    Declined,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Choice {
    pub id: String,
    /// Must be literally `true`. It is there so nobody reading the file can mistake the entry.
    pub not_a_corpus_claim: bool,
    pub value: toml::Value,
    #[serde(default)]
    pub unit: Option<Unit>,
    /// For a tolerance: `absolute` or `relative`.
    #[serde(default)]
    pub kind: Option<String>,
    /// The corpus whose gap this fills, as corpora.toml names it.
    pub corpus: String,
    pub gap_kind: GapKind,
    /// The `[open]` node, when `gap_kind = "open"`.
    #[serde(default)]
    pub open_node: Option<String>,
    /// The node the pack omits, when `gap_kind = "unexported"`.
    #[serde(default)]
    pub omitted_node: Option<String>,
    /// The node whose value the engine declines, when `gap_kind = "declined"`.
    #[serde(default)]
    pub declined_node: Option<String>,
    /// The verbatim text of `omitted_node` the value is read from, or of `declined_node` the
    /// engine declines, carrying its claim tag.
    #[serde(default)]
    pub span: Option<String>,
    /// The tier that tag gives the value.
    #[serde(default)]
    pub tier: Option<Tier>,
    /// What the corpus does not supply, in a sentence.
    pub gap: String,
    /// Why this value, in a sentence.
    pub rationale: String,
    /// The code that reads it, or fixtures it applies to.
    #[serde(default)]
    pub used_by: Option<String>,
    #[serde(default)]
    pub fixtures: Vec<String>,
}

/// Whether `span` writes `value`, or every element of an array value, as [`quotes`] reads it.
fn quotes_value(span: &str, value: &toml::Value) -> bool {
    match value {
        toml::Value::Array(items) => !items.is_empty() && items.iter().all(|v| quotes_value(span, v)),
        toml::Value::String(s) => quotes(span, s),
        v => quotes(span, &v.to_string()),
    }
}

/// Whether `span` writes `value` with its sign: a negative value's minus as `-` or as `−`, as
/// corpus nodes write it, with or without a space between the minus and the digits, as a
/// formula writes "78.9270 − 3.1162 × Lden", and a positive value with no minus before it. A
/// whole number from one to twelve may be written out as a word instead, as prose writes "seven
/// years", and a number may be written with leading or trailing zeros, as a clock writes 7
/// o'clock "07.00", or with its thousands grouped by commas, as prose writes "1,068". A
/// grouped number's leading digits still read as a number of their own, as a value in thousands
/// reads 10 in "$10,000".
fn quotes(span: &str, value: &str) -> bool {
    const WORDS: [&str; 12] = ["one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten", "eleven", "twelve"];
    let spelled = value.parse::<usize>().ok().filter(|n| (1..=12).contains(n)).map(|n| WORDS[n - 1]);
    let lower = span.to_lowercase();
    let word = |w: &str| lower.split(|ch: char| !ch.is_alphabetic()).any(|t| t == w);
    if spelled.is_some_and(word) {
        return true;
    }
    let (negative, digits) = match value.strip_prefix('-') {
        Some(d) => (true, d),
        None => (false, value),
    };
    let number = |ch: char| ch.is_ascii_digit() || ch == '.';
    let signed = |at: usize| matches!(span[..at].trim_end_matches(' ').chars().next_back(), Some('-' | '−'));
    let written = span.match_indices(digits).any(|(at, _)| {
        let before = span[..at].chars().next_back();
        signed(at) == negative && !before.is_some_and(number) && !span[at + digits.len()..].starts_with(number)
    });
    let Ok(wanted) = digits.parse::<f64>() else { return written };
    written
        || span.char_indices().any(|(at, ch)| {
            let before = span[..at].chars().next_back();
            if !ch.is_ascii_digit() || before.is_some_and(number) || signed(at) != negative {
                return false;
            }
            let token: String = span[at..].chars().take_while(|&c| number(c)).collect();
            token.trim_end_matches('.').parse::<f64>().is_ok_and(|n| n == wanted) || grouped(&span[at..]) == Some(wanted)
        })
}

/// The number `text` starts with when it groups its thousands by commas, "1,068" or
/// "12,500.5": one to three digits, then each comma followed by exactly three digits, at least
/// one such group, and a fraction after the last if any. None if it starts with no such number.
fn grouped(text: &str) -> Option<f64> {
    let head: String = text.chars().take_while(char::is_ascii_digit).collect();
    if head.is_empty() || head.len() > 3 {
        return None;
    }
    let (mut whole, mut rest, mut groups) = (head.clone(), &text[head.len()..], 0);
    while let Some(after) = rest.strip_prefix(',') {
        let group: String = after.chars().take_while(char::is_ascii_digit).collect();
        if group.len() != 3 {
            break;
        }
        whole.push_str(&group);
        rest = &after[3..];
        groups += 1;
    }
    if groups == 0 || rest.starts_with(|c: char| c.is_ascii_digit()) {
        return None;
    }
    let fraction: String = rest.strip_prefix('.').map(|f| f.chars().take_while(char::is_ascii_digit).collect()).unwrap_or_default();
    let n = if fraction.is_empty() { whole } else { format!("{whole}.{fraction}") };
    n.parse().ok()
}

pub fn load_choices(path: &Path, known_corpora: &[&str]) -> Result<ChoicesFile, String> {
    let text = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let file: ChoicesFile = toml::from_str(&text).map_err(|e| format!("{}: {e}", path.display()))?;
    let mut problems = Vec::new();
    let mut seen = std::collections::BTreeSet::new();
    for c in &file.entries {
        if !seen.insert(c.id.as_str()) {
            problems.push(format!("{}: entry id appears twice", c.id));
        }
        if !c.not_a_corpus_claim {
            problems.push(format!("{}: not_a_corpus_claim must be true; a corpus claim belongs in a pack", c.id));
        }
        if c.gap.trim().is_empty() || c.rationale.trim().is_empty() {
            problems.push(format!("{}: gap and rationale must both be stated", c.id));
        }
        if !known_corpora.contains(&c.corpus.as_str()) {
            problems.push(format!("{}: corpus {} is not in corpora.toml", c.id, c.corpus));
        }
        if c.gap_kind == GapKind::Open && c.open_node.is_none() {
            problems.push(format!("{}: gap_kind = \"open\" must name the open_node", c.id));
        }
        if c.gap_kind == GapKind::Unexported {
            match (&c.omitted_node, &c.span, c.tier) {
                (Some(_), Some(span), Some(t)) if !span.contains(t.tag()) => {
                    problems.push(format!("{}: span must carry the tag of its tier, {t}", c.id))
                }
                (Some(_), Some(span), Some(_)) if !quotes_value(span, &c.value) => {
                    problems.push(format!("{}: the value {} must appear in the span it is read from", c.id, c.value))
                }
                (Some(_), Some(_), Some(_)) => {}
                _ => problems.push(format!("{}: gap_kind = \"unexported\" must name the omitted_node, its span and its tier", c.id)),
            }
        } else if c.gap_kind == GapKind::Declined {
            match (&c.declined_node, &c.span, c.tier) {
                (Some(_), Some(span), Some(t)) if !span.contains(t.tag()) => {
                    problems.push(format!("{}: span must carry the tag of its tier, {t}", c.id))
                }
                (Some(_), Some(_), Some(_)) => {}
                _ => problems.push(format!("{}: gap_kind = \"declined\" must name the declined_node, its span and its tier", c.id)),
            }
        } else if c.span.is_some() || c.tier.is_some() {
            problems.push(format!("{}: span and tier belong only to gap_kind = \"unexported\" or \"declined\"", c.id));
        }
        if c.omitted_node.is_some() && c.gap_kind != GapKind::Unexported {
            problems.push(format!("{}: omitted_node belongs only to gap_kind = \"unexported\"", c.id));
        }
        if c.declined_node.is_some() && c.gap_kind != GapKind::Declined {
            problems.push(format!("{}: declined_node belongs only to gap_kind = \"declined\"", c.id));
        }
        if c.used_by.is_none() && c.fixtures.is_empty() {
            problems.push(format!("{}: say what reads it (used_by) or which fixtures it applies to", c.id));
        }
    }
    if problems.is_empty() {
        Ok(file)
    } else {
        Err(format!("{}:\n  {}", path.display(), problems.join("\n  ")))
    }
}

impl ChoicesFile {
    pub fn get(&self, id: &str) -> Option<&Choice> {
        self.entries.iter().find(|c| c.id == id)
    }

    /// The entry that applies to a fixture, if any.
    pub fn for_fixture(&self, fixture: &str) -> Option<&Choice> {
        self.entries.iter().find(|c| c.fixtures.iter().any(|f| f == fixture))
    }
}

impl Choice {
    pub fn as_f64(&self) -> Option<f64> {
        match &self.value {
            toml::Value::Float(f) => Some(*f),
            toml::Value::Integer(i) => Some(*i as f64),
            _ => None,
        }
    }

    pub fn as_str(&self) -> Option<&str> {
        self.value.as_str()
    }

    /// The value as a list of numbers, when it is an array of them.
    pub fn as_f64s(&self) -> Option<Vec<f64>> {
        self.value.as_array()?.iter().map(|v| v.as_float().or_else(|| v.as_integer().map(|i| i as f64))).collect()
    }
}

/// The corpus names corpora.toml lists.
pub fn corpora_names(corpora_toml: &Path) -> Result<Vec<String>, String> {
    let text = std::fs::read_to_string(corpora_toml).map_err(|e| format!("{}: {e}", corpora_toml.display()))?;
    corpora(&text).map(|c| c.into_iter().map(|(n, _)| n).collect())
}

/// A corpus's pinned pack, as corpora.toml records it. Both fields are absent for a corpus
/// that publishes nothing the engine reads yet.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pin {
    pub corpus: String,
    pub pack: Option<String>,
    pub pack_commit: Option<String>,
}

/// Each corpus in corpora.toml with the pack it is pinned at, sorted by name.
pub fn pins(text: &str) -> Result<Vec<Pin>, String> {
    let v: toml::Table = toml::from_str(text).map_err(|e| e.to_string())?;
    let table = v.get("corpus").and_then(|c| c.as_table()).ok_or("corpora.toml has no [corpus.*] tables")?;
    let field = |t: &toml::Value, k: &str| t.get(k).and_then(|p| p.as_str()).map(str::to_owned);
    Ok(table.iter().map(|(name, t)| Pin { corpus: name.clone(), pack: field(t, "pack"), pack_commit: field(t, "pack_commit") }).collect())
}

/// Each corpus in corpora.toml with its path, relative to the file.
pub fn corpora(text: &str) -> Result<Vec<(String, String)>, String> {
    let v: toml::Table = toml::from_str(text).map_err(|e| e.to_string())?;
    let table = v.get("corpus").and_then(|c| c.as_table()).ok_or("corpora.toml has no [corpus.*] tables")?;
    Ok(table.iter().map(|(name, t)| (name.clone(), t.get("path").and_then(|p| p.as_str()).unwrap_or_default().to_owned())).collect())
}

#[cfg(test)]
mod tests {
    use super::{grouped, quotes, quotes_value};

    #[test]
    fn a_number_may_group_its_thousands() {
        let span = "whose median is 24 and maximum 1,068 in the estimation data";
        assert!(quotes(span, "1068") && quotes(span, "24") && !quotes(span, "106") && !quotes(span, "10680"));
        assert_eq!(grouped("12,500.5 m"), Some(12_500.5));
        assert_eq!(grouped("1,068,000"), Some(1_068_000.0));
        assert_eq!(grouped("1,06"), None);
        assert_eq!(grouped("1068"), None);
        assert_eq!(grouped("1,0689"), None);
    }

    #[test]
    fn a_small_whole_number_may_be_written_out() {
        assert!(quotes("it may reach 20% after seven years.", "7"));
        assert!(quotes("Seven years on.", "7"));
        assert!(!quotes("it may reach 20% after seventy years.", "7"));
        assert!(!quotes("after seven years.", "7.5"));
        assert!(!quotes("after seven years.", "-7"));
        assert!(quotes("set: 2.1 m²/s².", "2.1"));
    }

    #[test]
    fn a_number_may_carry_leading_and_trailing_zeros_and_an_array_needs_each() {
        let hours = "by default 07.00 to 19.00, 19.00 to 23.00 and 23.00 to 07.00 local time.";
        assert!(quotes(hours, "7"));
        assert!(!quotes(hours, "17"));
        assert!(!quotes("a slope of -1.00.", "1"));
        assert!(quotes("1.00 vehicle a worker", "1"));
        let array = |v: &[i64]| toml::Value::Array(v.iter().map(|&h| toml::Value::Integer(h)).collect());
        assert!(quotes_value(hours, &array(&[7, 19, 23])));
        assert!(!quotes_value(hours, &array(&[7, 19, 22])));
        assert!(!quotes_value(hours, &array(&[])));
    }

    #[test]
    fn a_formula_s_minus_may_stand_a_space_before_its_digits() {
        let curve = "%HA = 78.9270 − 3.1162 × Lden + 0.0342 × Lden², graded low quality";
        assert!(quotes(curve, "78.927"));
        assert!(quotes(curve, "-3.1162"));
        assert!(!quotes(curve, "3.1162"));
        assert!(quotes(curve, "0.0342"));
        assert!(!quotes(curve, "-0.0342"));
        let floats = |v: &[f64]| toml::Value::Array(v.iter().map(|&h| toml::Value::Float(h)).collect());
        assert!(quotes_value(curve, &floats(&[78.9270, -3.1162, 0.0342])));
        assert!(!quotes_value(curve, &floats(&[78.9270, 3.1162, 0.0342])));
    }
}
