//! Serde types mirroring `schema/engine-pack.schema.json`. The schema is checked first, so these
//! types only have to read what the schema has already admitted.

use serde::{Deserialize, Serialize};

use crate::tier::Tier;
use crate::units::{MoneyUnit, PointUnit, RevenueUnit, Unit};

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Pack {
    pub pack_format: u32,
    pub corpus: String,
    pub corpus_commit: String,
    pub produced_by: ProducedBy,
    #[serde(default)]
    pub vocabulary: Vec<VocabularyEntry>,
    pub models: Vec<Model>,
    #[serde(default)]
    pub source_terms: Vec<SourceTerm>,
    #[serde(default)]
    pub costs: Vec<Cost>,
    #[serde(default)]
    pub revenues: Vec<Revenue>,
    #[serde(default)]
    pub values: Vec<AssetValue>,
    #[serde(default)]
    pub price_indices: Vec<PriceIndex>,
    #[serde(default)]
    pub exposures: Vec<Exposure>,
    pub effects: Vec<Effect>,
    pub scenarios: Vec<Scenario>,
    pub fixtures: Vec<Fixture>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ProducedBy {
    pub kind: ProducerKind,
    pub name: String,
    #[serde(default)]
    pub note: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum ProducerKind {
    Capability,
    InterimHandWritten,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct VocabularyEntry {
    pub class: String,
    pub label: String,
    #[serde(default)]
    pub engine_object: Option<String>,
}

/// Where a value comes from: a corpus node and a verbatim span of it.
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Source {
    pub node: String,
    pub span: String,
    #[serde(default)]
    pub tier_span: Option<String>,
    #[serde(default)]
    pub note: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Fidelity {
    Macro,
    Meso,
    Micro,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Model {
    pub node: String,
    pub label: String,
    pub fidelity: Vec<Fidelity>,
    pub formulation: Source,
    pub parameter_sets: Vec<ParameterSet>,
}

impl Pack {
    /// Every node that carries parameter sets, models first, then source terms.
    pub fn parameterised(&self) -> impl Iterator<Item = (&str, &[ParameterSet])> {
        let models = self.models.iter().map(|m| (m.node.as_str(), m.parameter_sets.as_slice()));
        let terms = self.source_terms.iter().map(|t| (t.node.as_str(), t.parameter_sets.as_slice()));
        models.chain(terms)
    }
}

impl Model {
    pub fn parameter_set(&self, id: &str) -> Option<&ParameterSet> {
        self.parameter_sets.iter().find(|s| s.id == id)
    }
}

/// What a unit of activity emits into the environment. Like a model, it is bound by node and
/// carries parameter sets; unlike one, it has no fidelity, since the engine applies it to
/// whatever activity a tier produces.
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct SourceTerm {
    pub node: String,
    pub label: String,
    pub emitted_quantity: String,
    pub activity_unit: String,
    #[serde(default)]
    pub input_from: Option<String>,
    pub formulation: Source,
    pub parameter_sets: Vec<ParameterSet>,
}

/// What building, resurfacing or replacing a piece of infrastructure costs: a point value, a
/// spread the source gives, or values by a key the source names, in its own price year's money,
/// with what it includes and leaves out quoted as `scope`.
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Cost {
    pub node: String,
    pub label: String,
    /// Which part of the life cycle the line prices, as the node's `cost_component` holds it;
    /// `None` until the corpus exports it.
    #[serde(default)]
    pub component: Option<CostComponent>,
    #[serde(default)]
    pub value: Option<f64>,
    #[serde(default)]
    pub distribution: Option<Distribution>,
    #[serde(default)]
    pub by_key: Option<Vec<Keyed>>,
    pub unit: MoneyUnit,
    #[serde(default)]
    pub price_year_note: Option<String>,
    pub tier: Tier,
    pub source: Source,
    pub scope: Source,
    pub jurisdiction: String,
}

impl Cost {
    /// The value for `key`, if the cost is given by key and has it.
    pub fn get(&self, key: &str) -> Option<f64> {
        self.by_key.as_ref()?.iter().find(|k| k.key == key).map(|k| k.value)
    }
}

/// Which part of the life cycle a cost line prices, as the lifecycle-cost node's
/// `cost_component` holds it: what building it costs, running it, keeping it up, replacing it
/// worn, or servicing its debt.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum CostComponent {
    Capital,
    Operation,
    Maintenance,
    Renewal,
    DebtService,
}

impl CostComponent {
    /// The component as the schema spells it.
    pub fn name(self) -> &'static str {
        match self {
            CostComponent::Capital => "capital",
            CostComponent::Operation => "operation",
            CostComponent::Maintenance => "maintenance",
            CostComponent::Renewal => "renewal",
            CostComponent::DebtService => "debt-service",
        }
    }
}

impl std::fmt::Display for CostComponent {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.name())
    }
}

/// One of a cost's values by key, with the row it is read from.
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Keyed {
    pub key: String,
    pub value: f64,
    pub source: Source,
}

/// What an asset is worth, a stock and not a flow: a point value or values by a key the source
/// names, in its own price year's money per dwelling or per floor area, with the measure it is,
/// market, appraised or taxable value or a sale price, named as `measure` and its basis quoted
/// as `scope`.
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct AssetValue {
    pub node: String,
    pub label: String,
    pub measure: String,
    #[serde(default)]
    pub value: Option<f64>,
    #[serde(default)]
    pub by_key: Option<Vec<Keyed>>,
    pub unit: MoneyUnit,
    #[serde(default)]
    pub year_note: Option<String>,
    pub tier: Tier,
    pub source: Source,
    pub scope: Source,
    pub jurisdiction: String,
}

impl AssetValue {
    /// The value for `key`, if the line is given by key and has it.
    pub fn get(&self, key: &str) -> Option<f64> {
        self.by_key.as_ref()?.iter().find(|k| k.key == key).map(|k| k.value)
    }
}

/// A price index series as its publisher prints it: values by year, quarter or month on the
/// publisher's base, held as stated in unit `index`. Nothing here converts a line by it; a ratio
/// of two of its values is a reader's step.
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct PriceIndex {
    pub node: String,
    pub label: String,
    pub publisher: String,
    /// What the series prices, verbatim from the node.
    pub scope: String,
    /// The reference period at 100, verbatim from the node, where the source read prints it.
    #[serde(default)]
    pub base: Option<String>,
    /// Why there is no base.
    #[serde(default)]
    pub base_note: Option<String>,
    pub period: IndexPeriod,
    pub unit: Unit,
    pub values: Vec<IndexValue>,
    pub tier: Tier,
    pub source: Source,
    pub jurisdiction: String,
}

impl PriceIndex {
    /// The value printed for `year` (or year and quarter or month, as the period has it), if
    /// the source prints one. A missing period is `None`, never filled in.
    pub fn get(&self, year: &str) -> Option<f64> {
        self.values.iter().find(|v| v.year == year).map(|v| v.value)
    }
}

/// What each value of a series averages or stands for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum IndexPeriod {
    AnnualAverage,
    January,
    Quarterly,
    Monthly,
}

/// One value of a series, with the node text it is read from; the series' source governs its
/// tier.
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct IndexValue {
    pub year: String,
    pub value: f64,
    pub span: String,
    #[serde(default)]
    pub note: Option<String>,
}

/// One rate line of a revenue instrument as the source publishes it: a point value, values by a
/// key the source names, or blocks that apply slice by slice to a period's use, in the unit the
/// source prints, with what it is and whom it applies to quoted as `scope`.
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Revenue {
    pub node: String,
    pub label: String,
    pub instrument: String,
    pub component: Component,
    #[serde(default)]
    pub value: Option<f64>,
    #[serde(default)]
    pub by_key: Option<Vec<Keyed>>,
    #[serde(default)]
    pub blocks: Option<Vec<Block>>,
    pub unit: RevenueUnit,
    #[serde(default)]
    pub year_note: Option<String>,
    /// The design points the source prints beside the rate, where the corpus exports them.
    #[serde(default)]
    pub design_points: Option<Vec<DesignPoint>>,
    pub tier: Tier,
    pub source: Source,
    pub scope: Source,
    pub jurisdiction: String,
}

impl Revenue {
    /// The value for `key`, if the line is given by key and has it.
    pub fn get(&self, key: &str) -> Option<f64> {
        self.by_key.as_ref()?.iter().find(|k| k.key == key).map(|k| k.value)
    }

    /// The design point `key` names, if the line carries one.
    pub fn point(&self, key: &str) -> Option<&DesignPoint> {
        self.design_points.as_ref()?.iter().find(|p| p.key == key)
    }
}

/// A figure a rate's source prints beside the rate and the rate was set against or is held
/// beside: a part of the rate by purpose, a portion of it earmarked, a cap on it, the use a
/// typical account is billed, a share of revenue a utility targets or the stock a figure is
/// spread over. Keyed as the source names it, in the unit the source prints, with the year it
/// is of where its unit carries none, its own tier and the verbatim text it is read from, which
/// may sit on another node than the line's.
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct DesignPoint {
    pub key: String,
    pub value: f64,
    pub unit: PointUnit,
    #[serde(default)]
    pub year: Option<String>,
    pub tier: Tier,
    pub source: Source,
}

/// Which part of a charge a revenue line is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Component {
    Fixed,
    Volumetric,
    AdValorem,
}

/// One block of a rate that applies slice by slice: the rate for use from `from` up to `to`, or
/// beyond `from` if it is the last, in the unit the rate is per.
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Block {
    pub from: f64,
    #[serde(default)]
    pub to: Option<f64>,
    pub value: f64,
    pub source: Source,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ParameterSet {
    pub id: String,
    pub label: String,
    #[serde(default)]
    pub context: Option<String>,
    pub parameters: Vec<Parameter>,
}

impl ParameterSet {
    pub fn get(&self, name: &str) -> Option<&Parameter> {
        self.parameters.iter().find(|p| p.name == name)
    }
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Parameter {
    pub name: String,
    #[serde(default)]
    pub symbol: Option<String>,
    #[serde(default)]
    pub value: Option<f64>,
    #[serde(default)]
    pub distribution: Option<Distribution>,
    pub unit: Unit,
    #[serde(default)]
    pub valid_range: Option<ValidRange>,
    pub tier: Tier,
    pub source: Source,
}

impl Parameter {
    /// The point value in SI units, if the parameter has one.
    pub fn si(&self) -> Option<f64> {
        self.value.map(|v| self.unit.to_si(v))
    }
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Distribution {
    pub kind: DistributionKind,
    #[serde(default)]
    pub min: Option<f64>,
    #[serde(default)]
    pub max: Option<f64>,
    #[serde(default)]
    pub mean: Option<f64>,
    #[serde(default)]
    pub sd: Option<f64>,
    #[serde(default)]
    pub samples: Option<Vec<f64>>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum DistributionKind {
    Uniform,
    Normal,
    Lognormal,
    Empirical,
    /// A range the source reports as observed, with no distribution stated: bounds only.
    #[serde(rename = "observed-range")]
    ObservedRange,
}

impl DistributionKind {
    /// Whether a value may be drawn from it. An observed range states no distribution, so
    /// drawing from it would invent one.
    pub fn can_sample(self) -> bool {
        self != DistributionKind::ObservedRange
    }
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ValidRange {
    pub min: f64,
    pub max: f64,
    pub tier: Tier,
    pub source: Source,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Effect {
    pub id: String,
    pub cause: String,
    pub mechanism: String,
    pub measure: String,
    pub sign: EffectSign,
    #[serde(default)]
    pub magnitude: Option<Magnitude>,
    pub tier: Tier,
    pub source: Source,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum EffectSign {
    Increase,
    Decrease,
    None,
    Mixed,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Magnitude {
    pub value: f64,
    pub unit: Unit,
    #[serde(default)]
    pub relative: bool,
    pub basis: String,
    #[serde(default)]
    pub threshold: Option<Threshold>,
}

/// The level below which a magnitude's value is not applied; what holds below it is the
/// magnitude's basis's to say.
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Threshold {
    pub value: f64,
    pub unit: Unit,
    pub tier: Tier,
    pub source: Source,
}

/// An exposure indicator as its node defines it: its penalties as parameters, and the parts of
/// the day it is taken over.
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Exposure {
    pub node: String,
    pub label: String,
    pub metric: String,
    pub unit: Unit,
    pub parameters: Vec<Parameter>,
    pub periods: Vec<Period>,
}

impl Exposure {
    pub fn get(&self, name: &str) -> Option<&Parameter> {
        self.parameters.iter().find(|p| p.name == name)
    }

    pub fn period(&self, name: &str) -> Option<&Period> {
        self.periods.iter().find(|p| p.name == name)
    }
}

/// A named part of the day, from `start` to `end` local time as HH:MM, past midnight when `end`
/// is earlier; `movable` when the corpus says a jurisdiction may move it.
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Period {
    pub name: String,
    pub start: String,
    pub end: String,
    #[serde(default)]
    pub movable: bool,
    pub tier: Tier,
    pub source: Source,
}

impl Period {
    /// The hour `start` falls in, 0 to 23.
    pub fn start_hour(&self) -> Option<usize> {
        self.start.split(':').next()?.parse().ok().filter(|h| *h < 24)
    }
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Scenario {
    pub id: String,
    pub kind: String,
    pub parameters: Vec<Parameter>,
}

impl Scenario {
    pub fn get(&self, name: &str) -> Option<&Parameter> {
        self.parameters.iter().find(|p| p.name == name)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum FixtureKind {
    Empirical,
    ReferenceImplementation,
    Derivation,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Fixture {
    pub id: String,
    pub finding: String,
    pub kind: FixtureKind,
    pub model: String,
    pub parameter_sets: Vec<String>,
    pub scenario: String,
    pub measure: String,
    pub target: Target,
    #[serde(default)]
    pub tolerance: Option<Tolerance>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Target {
    #[serde(default)]
    pub value: Option<f64>,
    #[serde(default)]
    pub stated: Option<String>,
    #[serde(default)]
    pub band: Option<[f64; 2]>,
    pub unit: Unit,
    pub tier: Tier,
    pub source: Source,
    #[serde(default)]
    pub band_source: Option<Source>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum Tolerance {
    StatedPrecision,
    Absolute { value: f64, source: Source },
    Relative { value: f64, source: Source },
}
