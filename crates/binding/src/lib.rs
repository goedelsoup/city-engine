//! Pack values → sim-core parameters. This is the only place that knows both sides: the
//! pack's parameter names and units, and the SI structs sim-core runs on.

use pack::defaults::ChoicesFile;
use pack::units::{Per, Unit};
use pack::{DistributionKind, Pack, ParameterSet, Tier};
use sim_core::arsw::Arsw;
use sim_core::assign::{Bpr, ControlDelay, PedestrianTurns};
use sim_core::capture::{CaptureRates, Line, Proximity, Screen, Use};
use sim_core::density::DensityProduction;
use sim_core::emission::{AsphaltAlbedo, Band, Lden, NonExhaustPm25, RollingNoise, SpeedCorrected};
use sim_core::health::{ActiveTravelBenefit, Annoyance, NoiseRisk};
use sim_core::idm::{CurveSpeed, IdmParams, SpeedLimit};
use sim_core::meso::{FlowDensity, HeadLag, StartUp};
use sim_core::micro::{KeepRight, Mobil, StopDecision};
use sim_core::mode_choice::{Traveller, WorkModeChoice};
use sim_core::pavement::{Aashto93, Design, Improvement};
use sim_core::pedestrian::WeidmannParams;
use sim_core::proforma::ProForma;
use sim_core::social_force::{DesiredSpeed, SocialForce};
use sim_core::tariff::{self, Tariff};
use sim_core::transformer::{Aging, Thermal};
use sim_core::trips::{Intensity, ModeShares, StartTimeProfile, TripRate};
use sim_core::ttc::Ttc;
use sim_core::webster::Webster;
use sim_core::yielding::GapAcceptance;
use sim_core::yielding::PedestrianGap;

pub const BPR_NODE: &str = "model/bpr-volume-delay-function.yml";
pub const HCM_CONTROL_DELAY_NODE: &str = "model/hcm-2000-signalized-control-delay.yml";
pub const HCM_PEDESTRIAN_TURN_NODE: &str = "model/hcm-2000-pedestrian-bicycle-turn-adjustment.yml";
pub const IDM_NODE: &str = "model/intelligent-driver-model.yml";
/// traffic-design's tractor-semitrailer, whose node holds the Kentucky saturation headways, NCHRP
/// 505's design length and its accelerations the pack leaves out.
pub const TRACTOR_SEMITRAILER_NODE: &str = "vehicle-type/tractor-semitrailer.yml";
pub const FASTEST_PATH_NODE: &str = "model/fastest-path-speed-radius.yml";
/// traffic-design's mechanism on lane narrowing, whose standing holds the speed falls a narrowing
/// a driver feels brings, and which the pack exports nothing of.
pub const LANE_NARROWING_NODE: &str = "mechanism/lane-narrowing-speed-reduction.yml";
pub const GHM_NODE: &str = "model/gazis-herman-maradudin-dilemma-zone.yml";
pub const MOBIL_NODE: &str = "model/mobil-lane-changing.yml";
pub const CTM_NODE: &str = "model/cell-transmission-model.yml";
pub const WEIDMANN_NODE: &str = "model/weidmann-speed-density-function.yml";
pub const SOCIAL_FORCE_NODE: &str = "model/social-force-model.yml";
pub const HANDY_NODE: &str = "model/handy-2013-smart-growth-adjustment.yml";
pub const HANDY_REESTIMATED_NODE: &str = "model/handy-2013-re-estimated-pm-adjustment.yml";
pub const NCHRP_758_NODE: &str = "model/nchrp-758-person-trip-conversion-adjustment.yml";
pub const WHO_HEAT_NODE: &str = "model/who-heat.yml";
pub const AASHTO_93_NODE: &str = "model/aashto-1993-flexible-structural-number.yml";
pub const DESIGN_ESAL_NODE: &str = "model/design-esal-accumulation.yml";
pub const HERS_IMPROVEMENT_NODE: &str = "model/hers-pavement-improvement.yml";
pub const WEBSTER_NODE: &str = "model/webster-optimum-cycle-length.yml";
pub const MUTCD_PEDESTRIAN_TIMING_NODE: &str = "model/mutcd-pedestrian-signal-timing.yml";
pub const HCM_LANE_GROUP_NODE: &str = "model/hcm-2000-lane-group-capacity.yml";
pub const PEDESTRIAN_GAP_NODE: &str = "model/hcm-pedestrian-critical-gap.yml";
pub const TTC_NODE: &str = "model/time-to-collision-power-law.yml";
pub const NCHRP_684_NODE: &str = "model/nchrp-684-internal-capture-estimator.yml";
pub const CICCONE_HALL_NODE: &str = "model/ciccone-hall-density-production.yml";
pub const ARSW_NODE: &str = "model/ahlfeldt-redding-sturm-wolf-quantitative-city.yml";
pub const PRO_FORMA_NODE: &str = "model/residual-land-value-pro-forma.yml";
pub const C57_91_NODE: &str = "model/ieee-c57-91-insulation-aging-acceleration.yml";
pub const SHAMIR_HOWARD_NODE: &str = "model/shamir-howard-exponential-break-model.yml";
pub const SHAMIR_HOWARD_N_T0_NODE: &str = "parameter/shamir-howard-exponential-break-model-n-t0.yml";
pub const SHAMIR_HOWARD_A_NODE: &str = "parameter/shamir-howard-exponential-break-model-a.yml";
pub const START_TIME_NODE: &str = "model/nts-2025-weekday-start-time-distribution.yml";
pub const ITE_TIME_OF_DAY_NODE: &str = "model/ite-2022-weekday-vehicle-time-of-day.yml";
pub const CLIFTON_URBAN_CONTEXT_NODE: &str = "model/clifton-2015-urban-context-adjustment.yml";
pub const DESIGN_DIMENSION_NODE: &str = "built-environment-dimension/design.yml";
pub const ITE_NODE: &str = "model/ite-average-rate-method.yml";
pub const QRFM_NODE: &str = "model/qrfm-1996-commercial-vehicle-trip-generation.yml";
pub const FAMBRO_NODE: &str = "model/fambro-1977-permitted-left-turn-capacity.yml";
pub const KOPPELMAN_BHAT_NODE: &str = "model/koppelman-bhat-2006-bay-area-work-nested-logit.yml";
pub const NCHRP_365_GRAVITY_NODE: &str = "model/nchrp-365-1998-gamma-gravity-model.yml";
/// Model 26W's second set: the values of its variables in the sample it was estimated on.
pub const MTC_1990_SAMPLE_SET: &str = "mtc-1990-estimation-sample";
/// The sample's workers, whose income and vehicles a worker the pack withholds.
pub const MTC_1990_SAMPLE_WORKERS_NODE: &str = "finding/mtc-1990-bay-area-work-sample-workers.yml";
/// The sample's level of service, whose drive-alone cost the pack withholds.
pub const MTC_1990_SAMPLE_LEVEL_OF_SERVICE_NODE: &str = "finding/mtc-1990-bay-area-work-sample-level-of-service.yml";
pub const NON_EXHAUST_PM25_NODE: &str = "source-term/road-vehicle-non-exhaust-pm25.yml";
pub const ROLLING_NOISE_NODE: &str = "source-term/cnossos-rolling-noise.yml";
pub const ASPHALT_ALBEDO_NODE: &str = "source-term/asphalt-pavement-albedo.yml";
pub const ROAD_NOISE_IHD_EFFECT: &str = "road-noise-raises-ihd-incidence";
pub const LDEN_NODE: &str = "exposure/road-traffic-noise-lden.yml";
/// urban-environment-health's node holding Guski 2017's road noise annoyance curve and odds ratio,
/// which its pack does not export, and the outcome an effect exporting them would measure.
pub const ROAD_NOISE_ANNOYANCE_NODE: &str = "dose-response/guski-2017-road-noise-annoyance.yml";
pub const HIGH_NOISE_ANNOYANCE_OUTCOME: &str = "health-outcome/high-noise-annoyance.yml";
/// The octave bands CNOSSOS-EU's coefficients are given for, Hz.
pub const OCTAVE_BANDS: [u32; 8] = [63, 125, 250, 500, 1000, 2000, 4000, 8000];

/// A value from a pack, with the `<set>/<parameter>` it came from.
pub type Picked = (String, f64);

/// civic-infrastructure's node on what a distribution transformer carries, which the engine
/// reads around the pack for the DOE and Dominion figures the pack does not export.
pub const TRANSFORMER_PEAK_LOAD_NODE: &str = "load-condition/distribution-transformer-peak-load.yml";

/// How a transformer's load runs over the day (gameplay default `transformer-load-cycle`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum LoadCycle {
    /// Its load all day, so each rise sits at its ultimate value and F_AA is the day's aging.
    #[default]
    Steady,
    /// Its block's weekday vehicle trip ends hour by hour, the busiest founding hour carrying
    /// the load per unit, stepped through a periodic day and aged by F_EQA.
    TripEndsByHour,
}

/// How a transformer's founding peak is set (gameplay default `transformer-peak-load-draw`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PeakDraw {
    /// Every unit at `transformer-load-per-unit`, DOE's median.
    #[default]
    Median,
    /// Each unit's own, drawn from DOE's triangle (`transformer-initial-peak-load-triangle`).
    DoeTriangle,
}

/// The game's transformers as [`game_transformers`] reads them.
#[derive(Debug, Clone, PartialEq)]
pub struct Transformers {
    /// The aging set's id and the rated set's.
    pub sets: [String; 2],
    pub thermal: Thermal,
    pub aging: Aging,
    /// The range a transformer's loss ratio is drawn over.
    pub r: (f64, f64),
    /// The range a transformer's rated top-oil time constant is drawn over, s.
    pub tau_oil: (f64, f64),
    /// The winding time constant, s.
    pub tau_winding: f64,
    /// The peak load, per unit of rating, a transformer serving any trip ends carries as the
    /// city was founded under [`PeakDraw::Median`]: steady all day under [`LoadCycle::Steady`].
    pub load: f64,
    pub cycle: LoadCycle,
    pub peak_draw: PeakDraw,
    /// DOE's first-year peak loading as a triangle's minimum, apex and maximum, per unit of
    /// rating, read around the pack at `tier`.
    pub triangle: [f64; 3],
    /// DOE's annual per-unit loads' range, per unit of rating: a comparator, read by nothing in
    /// play.
    pub per_unit_load: (f64, f64),
    /// Dominion's measured mode of peak load per unit of nameplate: a comparator.
    pub measured_peak_mode: f64,
    /// Dominion's modes by bank type, residential, mixed use and commercial, per unit of
    /// nameplate: comparators, read by nothing in play.
    pub mode_by_bank: BankModes,
    /// The homes KUA's design standard puts on one 25 kVA unit, its fewest and most: a
    /// comparator.
    pub homes_per_unit: (f64, f64),
    /// The load per unit of nameplate Central Hudson sizes a new unit for: a comparator.
    pub new_unit_sizing: f64,
    /// The node the six figures are read from, and the weakest tier among them.
    pub node: String,
    pub tier: Tier,
}

/// Dominion's 2018 modes of peak kW over nameplate kVA by the kind of bank, as the peak-load node
/// holds them, the commercial with zero loads set aside.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BankModes {
    pub residential: f64,
    pub mixed: f64,
    pub commercial: f64,
}

pub fn si(set: &ParameterSet, name: &str) -> Result<f64, String> {
    let p = set.get(name).ok_or_else(|| format!("parameter set {} has no {name}", set.id))?;
    p.si().ok_or_else(|| format!("{}/{name} is a distribution; the harness needs a value", set.id))
}

pub fn idm(set: &ParameterSet) -> Result<IdmParams, String> {
    Ok(IdmParams {
        v0: si(set, "v0")?,
        t: si(set, "time_headway")?,
        a: si(set, "max_acceleration")?,
        b: si(set, "comfortable_deceleration")?,
        delta: si(set, "acceleration_exponent")?,
        s0: si(set, "jam_distance")?,
        s1: si(set, "jam_distance_sqrt_term")?,
        length: si(set, "vehicle_length")?,
    })
}

/// The a an IDM set gives a queue's head on its start, where the set carries one: the
/// pooled Lankershim fit's `free_start_max_acceleration`, fitted to free starts, "for a car
/// with no one ahead", where its `max_acceleration` was fitted to following.
pub fn idm_free_start(set: &ParameterSet) -> Result<Option<f64>, String> {
    set.get("free_start_max_acceleration").map(|_| si(set, "free_start_max_acceleration")).transpose()
}

/// Gazis, Herman and Maradudin's δ and a, as a micro stop decision.
pub fn stop_decision(set: &ParameterSet) -> Result<StopDecision, String> {
    Ok(StopDecision { reaction: si(set, "perception_reaction_time")?, deceleration: si(set, "deceleration")? })
}

/// A GHM parameter set from the pack, by id.
pub fn ghm_set<'a>(pack: &'a Pack, id: &str) -> Result<&'a ParameterSet, String> {
    let model = pack.models.iter().find(|m| m.node == GHM_NODE).ok_or("pack has no Gazis–Herman–Maradudin model")?;
    model.parameter_set(id).ok_or_else(|| format!("Gazis–Herman–Maradudin has no parameter set {id}"))
}

/// MOBIL's symmetric rules on a pack set's b_safe and Δa_th, with a politeness the pack does
/// not supply. The set's Δa_bias belongs to the asymmetric rules and is not read.
pub fn mobil(set: &ParameterSet, politeness: f64) -> Result<Mobil, String> {
    Ok(Mobil { politeness, b_safe: si(set, "b_safe")?, threshold: si(set, "delta_a_th")?, keep_right: None })
}

/// MOBIL's asymmetric, keep-right rules on a pack set's b_safe, Δa_th, Δa_bias and critical
/// speed v_crit, with a politeness the pack does not supply.
pub fn mobil_keep_right(set: &ParameterSet, politeness: f64) -> Result<Mobil, String> {
    let (bias, v_crit) = (si(set, "delta_a_bias")?, si(set, "v_crit")?);
    Ok(Mobil { keep_right: Some(KeepRight { bias, v_crit }), ..mobil(set, politeness)? })
}

/// The BPR volume-delay function's a and b.
pub fn bpr(set: &ParameterSet) -> Result<Bpr, String> {
    Ok(Bpr { a: si(set, "a")?, b: si(set, "b")? })
}

/// The share of trips for `purpose` starting in each hour of the day, `s_<purpose>_h00` to
/// `s_<purpose>_h23`. A set without all 24 hours for the purpose is refused. ITE's vehicle
/// time-of-day shares are named the same way, with a land-use code for the purpose.
pub fn start_time_profile(set: &ParameterSet, purpose: &str) -> Result<StartTimeProfile, String> {
    let mut shares = [0.0; 24];
    for (h, s) in shares.iter_mut().enumerate() {
        *s = si(set, &format!("s_{purpose}_h{h:02}"))?;
    }
    Ok(StartTimeProfile::new(shares))
}

pub fn weidmann(set: &ParameterSet) -> Result<WeidmannParams, String> {
    Ok(WeidmannParams { free_speed: si(set, "free_speed")?, gamma: si(set, "shape_constant")?, jam_density: si(set, "jam_density")? })
}

/// Handy et al.'s PM-peak adjustment at a site: the intercept, and for each scenario value
/// its coefficient `b_<name>_pm`. The smart-growth factor is `sgf`, with coefficient `b1_pm`
/// (Handy's b₁); at the calibration mean (SGF = 0) its term is zero and the coefficient is not
/// needed. A land use the model has no coefficient for is its reference category and is left
/// out of the scenario, not given as 1.
pub fn smart_growth_pm(set: &ParameterSet, site: &[(&str, f64)]) -> Result<(f64, Vec<(f64, f64)>), String> {
    let mut terms = Vec::new();
    for &(name, x) in site {
        if x == 0.0 {
            continue;
        }
        let coefficient = if name == "sgf" { "b1_pm".to_owned() } else { format!("b_{name}_pm") };
        terms.push((si(set, &coefficient)?, x));
    }
    Ok((si(set, "b0_pm")?, terms))
}

/// WHO HEAT's benefit of one active mode, `walking` or `cycling`, from a set of the model.
pub fn active_travel(set: &ParameterSet, mode: &str) -> Result<ActiveTravelBenefit, String> {
    Ok(ActiveTravelBenefit {
        relative_risk: si(set, &format!("rr_{mode}"))?,
        reference_volume: si(set, &format!("reference_volume_{mode}"))?,
        cap: si(set, &format!("benefit_cap_{mode}"))?,
    })
}

pub fn active_travel_walking(set: &ParameterSet) -> Result<ActiveTravelBenefit, String> {
    active_travel(set, "walking")
}

/// WHO HEAT's walking and cycling benefits for the game, from the pack's one set of the model;
/// refused if the pack carries more than one, which would be a selection with no gameplay
/// default to make it.
pub fn game_heat(pack: &Pack) -> Result<(String, [ActiveTravelBenefit; 2]), String> {
    let model = pack.models.iter().find(|m| m.node == WHO_HEAT_NODE).ok_or("pack has no WHO HEAT model")?;
    match &model.parameter_sets[..] {
        [set] => Ok((set.id.clone(), [active_travel(set, "walking")?, active_travel(set, "cycling")?])),
        sets => Err(format!("WHO HEAT has {} parameter sets, and the game reads it only with one", sets.len())),
    }
}

/// How many one-way commutes a worker makes a week, by the gameplay default
/// `heat-commutes-a-week`, which reads it around travel-demand's pack from the node it omits.
pub fn game_heat_commutes(defaults: &ChoicesFile) -> Result<f64, String> {
    let id = "heat-commutes-a-week";
    let c = defaults.get(id).ok_or_else(|| format!("gameplay-defaults.toml has no {id}"))?;
    if c.gap_kind != pack::defaults::GapKind::Unexported {
        return Err(format!("{id} must be a gap of kind Unexported"));
    }
    match (c.as_f64(), c.unit) {
        (Some(v), Some(unit)) if v >= 0.0 => Ok(unit.to_si(v)),
        _ => Err(format!("{id} must give a count of 0 or more and its unit")),
    }
}

/// Names of the parameters in a set that the corpus holds at `[inference]`.
pub fn inference_inputs(set: &ParameterSet) -> Vec<&str> {
    set.parameters.iter().filter(|p| p.tier == Tier::Inference).map(|p| p.name.as_str()).collect()
}

/// The IDM parameters the game's micro tier runs on. Which set to use is a gameplay default
/// (`micro-idm-parameter-set`), not a corpus claim; the values come from the pack.
pub fn game_micro_idm(pack: &Pack, defaults: &ChoicesFile) -> Result<(String, IdmParams), String> {
    game_micro_idm_under(pack, defaults, None)
}

/// As [`game_micro_idm`], its v0 the speed drivers choose under `limit`, if the streets are
/// signed with one.
pub fn game_micro_idm_under(pack: &Pack, defaults: &ChoicesFile, limit: Option<SpeedLimit>) -> Result<(String, IdmParams), String> {
    let (id, set) = game_micro_idm_set(pack, defaults)?;
    let p = idm(set)?;
    Ok((id, limit.map_or(p, |l| l.on(&p))))
}

/// A signed speed limit of `km_h` over the game's streets, drivers giving up the share of their
/// desired speed's excess over it that the gameplay default `speed-limit-share` gives, not a
/// corpus claim.
pub fn game_speed_limit(defaults: &ChoicesFile, km_h: f64) -> Result<SpeedLimit, String> {
    let id = "speed-limit-share";
    let c = defaults.get(id).ok_or_else(|| format!("gameplay-defaults.toml has no {id}"))?;
    if c.gap_kind != pack::defaults::GapKind::Absent {
        return Err(format!("{id} must be a gap of kind Absent"));
    }
    let (v, unit) = c.as_f64().zip(c.unit).ok_or_else(|| format!("{id} must give a number and its unit"))?;
    let share = unit.to_si(v);
    if !(0.0..=1.0).contains(&share) || km_h.is_nan() || km_h <= 0.0 {
        return Err(format!("{id} must be a share from 0 to 1, and a limit above 0 km/h, not {share} and {km_h}"));
    }
    Ok(SpeedLimit { limit: km_h / 3.6, share })
}

/// The speed a bend in a street is taken at, by its radius: the pack's fastest-path speed–radius
/// relation in the cross-slope set named by the gameplay default `bend-speed-cross-slope`, its
/// exponent B and its coefficient A from the pack, A in mph with R in ft as its node and the set's
/// context hold it; the relation comes back in SI. Until traffic-design's 7df02bda the pack did
/// not export A and the gameplay default `fastest-path-speed-radius-coefficient` held it, which
/// is refused while it stands beside the pack's. The pick and taking a roundabout design relation for
/// a street's bend at all are the engine's; the corpus itself says the relation overpredicts on a
/// curve drivers are slowing into.
pub fn game_bend_speed(pack: &Pack, defaults: &ChoicesFile) -> Result<(String, CurveSpeed), String> {
    let id = "bend-speed-cross-slope";
    let choice = defaults.get(id).ok_or_else(|| format!("gameplay-defaults.toml has no {id}"))?;
    let set_id = choice.as_str().ok_or_else(|| format!("{id} must name a parameter set"))?;
    let model = pack.models.iter().find(|m| m.node == FASTEST_PATH_NODE).ok_or("pack has no fastest-path speed–radius relation")?;
    let set = model.parameter_set(set_id).ok_or_else(|| format!("the fastest-path relation has no parameter set {set_id}"))?;
    let exponent =
        set.parameters.iter().find(|p| p.symbol.as_deref() == Some("B")).ok_or_else(|| format!("{set_id} carries no exponent B"))?;
    let b = exponent.si().ok_or_else(|| format!("{set_id}/{} has no point value", exponent.name))?;
    // The coefficient A is in mph with R in ft, as the corpus holds it. From traffic-design's
    // 7df02bda the set carries it, and its context says so; until then the gameplay default
    // quoted it around the pack, and it is refused while it stands beside the pack's.
    let id = "fastest-path-speed-radius-coefficient";
    let name = exponent.name.replace("exponent", "coefficient");
    let a = match set.get(&name) {
        Some(p) => {
            if defaults.get(id).is_some() {
                return Err(format!("the pack's set {} now carries {name}; delete gameplay default {id} and read the pack's", set.id));
            }
            if p.symbol.as_deref() != Some("A") || p.unit != Unit::MilePerHour {
                return Err(format!("{}'s {name} must be A in mph, with R in ft as its node holds it", set.id));
            }
            si(set, &name)?
        }
        None => {
            let c = defaults.get(id).ok_or_else(|| format!("gameplay-defaults.toml has no {id}"))?;
            if c.gap_kind != pack::defaults::GapKind::Unexported || c.unit != Some(Unit::MilePerHour) {
                return Err(format!("{id} must be a gap of kind Unexported, in mph with R in ft as its node holds it"));
            }
            unexported(defaults, id, set, &name)?
        }
    };
    if !(a > 0.0 && a.is_finite() && b > 0.0 && b < 1.0) {
        return Err(format!("the fastest-path relation needs a coefficient above 0 and an exponent between 0 and 1, not {a} m/s and {b}"));
    }
    // V = A (R / ft)^B with R in m, so V = (A / ft^B) R^B.
    Ok((set_id.to_owned(), CurveSpeed { coefficient: a / Unit::Foot.to_si(1.0).powf(b), exponent: b }))
}

/// The radius a bend in a street by points is taken at where the street gives none, m: the
/// gameplay default `bend-radius`, not a corpus claim.
pub fn game_bend_radius(defaults: &ChoicesFile) -> Result<f64, String> {
    game_radius(defaults, "bend-radius")
}

/// The radius a vehicle turns back with at a cul-de-sac's head, where a street ends within a
/// block, m: the gameplay default `cul-de-sac-radius`, not a corpus claim. The pack's
/// fastest-path relation at it caps the street's last piece, out and back, as at a bend.
pub fn game_cul_de_sac_radius(defaults: &ChoicesFile) -> Result<f64, String> {
    game_radius(defaults, "cul-de-sac-radius")
}

/// The gameplay default `id`, a radius in m: a gap of kind Absent, a number with its unit, above 0.
fn game_radius(defaults: &ChoicesFile, id: &str) -> Result<f64, String> {
    let c = defaults.get(id).ok_or_else(|| format!("gameplay-defaults.toml has no {id}"))?;
    if c.gap_kind != pack::defaults::GapKind::Absent {
        return Err(format!("{id} must be a gap of kind Absent"));
    }
    let (v, unit) = c.as_f64().zip(c.unit).ok_or_else(|| format!("{id} must give a number and its unit"))?;
    let radius = unit.to_si(v);
    if !(radius > 0.0 && radius.is_finite()) {
        return Err(format!("{id} is {radius} m; it must be more than 0"));
    }
    Ok(radius)
}

/// land-use-activity's measure of vehicle-miles traveled, the one its design effects on driving
/// are on.
pub const VMT_MEASURE_NODE: &str = "activity-measure/vehicle-miles-traveled.yml";
/// Its measure of walking: walk trip counts in some studies, the probability or share of walking
/// in others, pooled.
pub const WALKING_MEASURE_NODE: &str = "activity-measure/walking.yml";

/// One of the pack's effects of the design dimension with a magnitude: an elasticity to
/// intersection density, the corpus's, with its tier and the basis the pack states.
#[derive(Debug, Clone, PartialEq)]
pub struct DesignEffect {
    pub id: String,
    pub elasticity: f64,
    pub tier: Tier,
    pub basis: String,
}

/// A design effect the corpus holds at a tier and its pack omits, read around the pack as a
/// gameplay default with `gap_kind = "unexported"`: the corpus's elasticity, the node it is held
/// in, the verbatim span the entry cites, with its tier. A comparator the probe prints beside the
/// engine's own; it adjusts nothing, and is refused the day the pack exports the effect.
#[derive(Debug, Clone, PartialEq)]
pub struct UnexportedDesignEffect {
    pub id: String,
    pub elasticity: f64,
    pub tier: Tier,
    pub node: String,
    pub span: String,
}

/// What the game measures land-use-activity's design dimension with, and what the corpus holds
/// against it. Nothing here adjusts a trip; the elasticities are comparators the probe prints
/// beside the engine's own.
#[derive(Debug, Clone, PartialEq)]
pub struct DesignMeasures {
    /// The buffer intersections are counted within of a block's centre, m: Clifton's half mile,
    /// read around the pack by the gameplay default `design-buffer-radius`.
    pub buffer: f64,
    /// The fewest legs a junction counts as an intersection with, the gameplay default
    /// `intersection-legs`, the engine's; the corpus holds whether it matches what the studies
    /// counted as open.
    pub legs: usize,
    /// The pack's effects of design on vehicle-miles traveled that carry a magnitude: Ewing and
    /// Cervero's −0.12 and Stevens's −0.14, two estimates the corpus holds neither of as
    /// governing.
    pub vmt: Vec<DesignEffect>,
    /// The pack's effect of design on walking, 0.39, on a measure that pools walk trip counts
    /// with the probability or share of walking.
    pub walking: DesignEffect,
    /// The corpus's elasticities of vehicle-miles traveled to the share of intersections that are
    /// four-way, Ewing and Cervero's −0.12 over 3 studies and Stevens's −0.06, held verified and
    /// omitted by the pack, which exports design's effects on intersection density alone: the
    /// gameplay defaults `four-way-vmt-elasticity-ewing-cervero-2010` and `-stevens-2017`, read
    /// around the pack.
    pub four_way_vmt: Vec<UnexportedDesignEffect>,
    /// Its elasticity of walking to the four-way share, −0.06 over 5 studies, the opposite sign to
    /// intersection density's 0.39, likewise omitted: the gameplay default
    /// `four-way-walking-elasticity`.
    pub four_way_walking: UnexportedDesignEffect,
    /// Clifton's Model I standardized coefficient on intersection density, the one parameter the
    /// pack exports of the model, with its set's id; the corpus says it ranks the measures and
    /// adjusts nothing, and that the model applies only at three land uses in one hour, none the
    /// game's, so the engine applies it to nothing.
    pub clifton_beta_std: (String, f64),
}

/// The design measures from land-use-activity's pack and gameplay-defaults.toml. The buffer is
/// read around the pack as an unexported default and the legs as the engine's choice on an open
/// claim; the elasticities to intersection density are the pack's, and the two defaults that
/// stood in for them until the pack exported design's effects are refused if they are still
/// there; the elasticities to the four-way share are read around the pack as unexported defaults
/// until it exports them.
pub fn game_design_measures(pack: &Pack, defaults: &ChoicesFile) -> Result<DesignMeasures, String> {
    let model =
        pack.models.iter().find(|m| m.node == CLIFTON_URBAN_CONTEXT_NODE).ok_or("pack has no Clifton 2015 urban context adjustment")?;
    let set = model.parameter_set("model-i").ok_or("the Clifton 2015 adjustment has no parameter set model-i")?;
    let beta = si(set, "beta_std_intersection_density")?;
    let id = "design-buffer-radius";
    let buffer = unexported(defaults, id, set, "buffer_radius")?;
    if !(buffer > 0.0 && buffer.is_finite()) {
        return Err(format!("{id} is {buffer} m; it must be more than 0"));
    }
    let id = "intersection-legs";
    let c = defaults.get(id).ok_or_else(|| format!("gameplay-defaults.toml has no {id}"))?;
    if c.gap_kind != pack::defaults::GapKind::Open || c.open_node.as_deref() != Some(DESIGN_DIMENSION_NODE) || c.unit != Some(Unit::Count) {
        return Err(format!("{id} must be a gap of kind Open on {DESIGN_DIMENSION_NODE}, a count"));
    }
    let legs = c.as_f64().ok_or_else(|| format!("{id} must give a number"))?;
    if !(legs >= 3.0 && legs.fract() == 0.0) {
        return Err(format!("{id} is {legs}; an intersection has three or more legs, a whole number"));
    }
    for id in ["design-vmt-elasticity", "design-walking-elasticity"] {
        if defaults.get(id).is_some() {
            return Err(format!("the pack exports design's effects; delete gameplay default {id} and read the pack's"));
        }
    }
    let read = |e: &pack::Effect, sign: pack::EffectSign| -> Result<DesignEffect, String> {
        let m = e.magnitude.as_ref().ok_or_else(|| format!("effect {} has no magnitude", e.id))?;
        if m.unit != Unit::Dimensionless || !m.relative {
            return Err(format!("effect {} must be a relative elasticity, unit 1", e.id));
        }
        let agrees = match sign {
            pack::EffectSign::Decrease => m.value < 0.0,
            pack::EffectSign::Increase => m.value > 0.0,
            _ => false,
        };
        if e.sign != sign || !agrees || !m.value.is_finite() {
            return Err(format!("effect {} is {} with sign {:?}; it must be {:?} and agree", e.id, m.value, e.sign, sign));
        }
        Ok(DesignEffect { id: e.id.clone(), elasticity: m.value, tier: e.tier, basis: m.basis.clone() })
    };
    let design = || pack.effects.iter().filter(|e| e.cause == DESIGN_DIMENSION_NODE);
    let vmt = design()
        .filter(|e| e.measure == VMT_MEASURE_NODE && e.magnitude.is_some())
        .map(|e| read(e, pack::EffectSign::Decrease))
        .collect::<Result<Vec<_>, _>>()?;
    if vmt.is_empty() {
        return Err("the pack has no design effect on vehicle-miles traveled with a magnitude".to_string());
    }
    let mut on_walking = design().filter(|e| e.measure == WALKING_MEASURE_NODE);
    let walking = match (on_walking.next(), on_walking.next()) {
        (Some(e), None) => read(e, pack::EffectSign::Increase)?,
        (None, _) => return Err("the pack has no design effect on walking".to_string()),
        (Some(a), Some(b)) => return Err(format!("the pack has more than one design effect on walking, {} and {}", a.id, b.id)),
    };
    let four_way_vmt = ["four-way-vmt-elasticity-ewing-cervero-2010", "four-way-vmt-elasticity-stevens-2017"]
        .iter()
        .map(|id| four_way_effect(pack, defaults, id, VMT_MEASURE_NODE, pack::EffectSign::Decrease))
        .collect::<Result<Vec<_>, _>>()?;
    let four_way_walking =
        four_way_effect(pack, defaults, "four-way-walking-elasticity", WALKING_MEASURE_NODE, pack::EffectSign::Decrease)?;
    Ok(DesignMeasures {
        buffer,
        legs: legs as usize,
        vmt,
        walking,
        four_way_vmt,
        four_way_walking,
        clifton_beta_std: (set.id.clone(), beta),
    })
}

/// Whether a pack effect's id or basis names the share of intersections that are four-way.
fn names_four_way(text: &str) -> bool {
    let t = text.to_lowercase();
    ["four-way", "four way", "4-way"].iter().any(|w| t.contains(w))
}

/// The corpus's elasticity of `measure` to the four-way share, read around the pack as the
/// gameplay default `id`: a gap of kind unexported on the design dimension node or on the pathway
/// the pack's design effects on that measure name as their mechanism, a dimensionless value of
/// `sign`, with the verbatim span and its tier for check-spans to hold. Refused once the pack
/// exports a design effect on the measure whose id or basis names the four-way share, when the
/// entry is to be deleted and the pack's read.
fn four_way_effect(
    pack: &Pack,
    defaults: &ChoicesFile,
    id: &str,
    measure: &str,
    sign: pack::EffectSign,
) -> Result<UnexportedDesignEffect, String> {
    let on_measure = || pack.effects.iter().filter(|e| e.cause == DESIGN_DIMENSION_NODE && e.measure == measure);
    if let Some(e) = on_measure().find(|e| names_four_way(&e.id) || e.magnitude.as_ref().is_some_and(|m| names_four_way(&m.basis))) {
        return Err(format!("the pack exports the four-way share's effect {}; delete gameplay default {id} and read the pack's", e.id));
    }
    let c = defaults.get(id).ok_or_else(|| format!("gameplay-defaults.toml has no {id}"))?;
    let node = c.omitted_node.as_deref().unwrap_or_default();
    let held_in = node == DESIGN_DIMENSION_NODE || on_measure().any(|e| e.mechanism == node);
    if c.gap_kind != pack::defaults::GapKind::Unexported || !held_in {
        return Err(format!(
            "{id} must be a gap of kind Unexported on {DESIGN_DIMENSION_NODE} or on a pathway the pack's design effects on {measure} run through"
        ));
    }
    let (Some(span), Some(tier)) = (c.span.clone(), c.tier) else {
        return Err(format!("{id} must quote the span it is read from, with its tier"));
    };
    if c.unit != Some(Unit::Dimensionless) {
        return Err(format!("{id} must be a relative elasticity, unit 1"));
    }
    let elasticity = c.as_f64().ok_or_else(|| format!("{id} must give a number"))?;
    let agrees = match sign {
        pack::EffectSign::Decrease => elasticity < 0.0,
        pack::EffectSign::Increase => elasticity > 0.0,
        _ => false,
    };
    if !agrees || !elasticity.is_finite() {
        return Err(format!("{id} is {elasticity}; the corpus holds the four-way share's effect as a {sign:?}"));
    }
    Ok(UnexportedDesignEffect { id: id.to_string(), elasticity, tier, node: node.to_string(), span })
}

/// The free-start a of the IDM set the game's micro tier drives with, if the set carries one
/// (see [`idm_free_start`]), and the clear distance ahead, front to front, within which a
/// vehicle ends a head's free start: the same set's `free_start_clear_distance`, the distance
/// within which no vehicle may be for its finding to count a start free.
pub fn game_micro_free_start(pack: &Pack, defaults: &ChoicesFile) -> Result<Option<(f64, f64)>, String> {
    let set = game_micro_idm_set(pack, defaults)?.1;
    let Some(a) = idm_free_start(set)? else { return Ok(None) };
    let clear = si(set, "free_start_clear_distance")?;
    if clear <= 0.0 {
        return Err(format!("{}/free_start_clear_distance must be positive", set.id));
    }
    Ok(Some((a, clear)))
}

fn game_micro_idm_set<'a>(pack: &'a Pack, defaults: &ChoicesFile) -> Result<(String, &'a ParameterSet), String> {
    let choice = defaults.get("micro-idm-parameter-set").ok_or("gameplay-defaults.toml has no micro-idm-parameter-set")?;
    let id = choice.as_str().ok_or("micro-idm-parameter-set must name a parameter set")?;
    let model = pack.models.iter().find(|m| m.node == IDM_NODE).ok_or("pack has no IDM model")?;
    let set = model.parameter_set(id).ok_or_else(|| format!("IDM has no parameter set {id}"))?;
    Ok((id.to_owned(), set))
}

/// How a micro vehicle decides to stop when a line stops being green: the GHM set named by the
/// gameplay default `micro-stop-decision-set`. The pick, and using the model as a driver's
/// choice rule at all, are the engine's; the values come from the pack.
pub fn game_stop_decision(pack: &Pack, defaults: &ChoicesFile) -> Result<(String, StopDecision), String> {
    let id = "micro-stop-decision-set";
    let choice = defaults.get(id).ok_or_else(|| format!("gameplay-defaults.toml has no {id}"))?;
    let set = choice.as_str().ok_or_else(|| format!("{id} must name a parameter set"))?;
    Ok((set.to_owned(), stop_decision(ghm_set(pack, set)?)?))
}

/// How a micro vehicle changes lane: MOBIL on the pack's one MOBIL set, under the rules named by
/// the gameplay default `micro-lane-change-rules` with the politeness named by
/// `micro-lane-change-politeness`. Both are the engine's; b_safe and Δa_th come from the pack.
pub fn game_mobil(pack: &Pack, defaults: &ChoicesFile) -> Result<(String, Mobil), String> {
    let model = pack.models.iter().find(|m| m.node == MOBIL_NODE).ok_or("pack has no MOBIL model")?;
    let [set] = &model.parameter_sets[..] else {
        return Err(format!("MOBIL has {} parameter sets; a gameplay default must pick one", model.parameter_sets.len()));
    };
    let rules =
        defaults.get("micro-lane-change-rules").and_then(|c| c.as_str()).ok_or("gameplay-defaults.toml has no micro-lane-change-rules")?;
    if rules != "symmetric" {
        return Err(format!("micro-lane-change-rules is {rules}; sim-core runs only MOBIL's symmetric rules"));
    }
    let p = defaults
        .get("micro-lane-change-politeness")
        .and_then(|c| c.as_f64())
        .ok_or("gameplay-defaults.toml has no micro-lane-change-politeness")?;
    Ok((set.id.clone(), mobil(set, p)?))
}

/// Whether a micro vehicle changes lane to reach the turn its route takes: by MOBIL's safety
/// criterion alone, as the gameplay default `micro-lane-change-for-route` names. The rule is the
/// engine's; no corpus holds one, and MOBIL puts route-driven changes outside it.
pub fn game_route_lane_changes(defaults: &ChoicesFile) -> Result<String, String> {
    let (id, runs) = ("micro-lane-change-for-route", "mobil-safety");
    let choice = defaults.get(id).and_then(|c| c.as_str()).ok_or_else(|| format!("gameplay-defaults.toml has no {id}"))?;
    if choice != runs {
        return Err(format!("{id} is {choice}; sim-core runs only {runs}"));
    }
    Ok(choice.to_owned())
}

/// Whether, by the gameplay default `micro-let-in`, a micro vehicle holds back to let in a vehicle
/// off course beside it ahead that was refused its lane: `hold-back`, the game's, or `none`,
/// offered for a trial.
pub fn game_let_in(defaults: &ChoicesFile) -> Result<bool, String> {
    let id = "micro-let-in";
    match defaults.get(id).and_then(|c| c.as_str()) {
        Some("hold-back") => Ok(true),
        Some("none") => Ok(false),
        other => Err(format!("{id} is {other:?}; the game's micro lets in only hold-back or none")),
    }
}

/// Whether, by the gameplay default `micro-fall-in`, a micro vehicle off course that was refused
/// the lane nearer its turn slows to fall in behind that lane's rearmost vehicle ahead of its rear:
/// `fall-in`, the game's, or `none`, offered for a trial.
pub fn game_fall_in(defaults: &ChoicesFile) -> Result<bool, String> {
    let id = "micro-fall-in";
    match defaults.get(id).and_then(|c| c.as_str()) {
        Some("fall-in") => Ok(true),
        Some("none") => Ok(false),
        other => Err(format!("{id} is {other:?}; the game's micro falls in only fall-in or none")),
    }
}

/// Whether, by the gameplay default `micro-give-way-at-b-safe`, a micro vehicle too near a
/// giving-way line to stop by the run's `StopDecision` still gives way while braking at MOBIL's
/// b_safe would stop it: `b-safe`, the game's, or `none`, offered for a trial.
pub fn game_give_way_at_b_safe(defaults: &ChoicesFile) -> Result<bool, String> {
    let id = "micro-give-way-at-b-safe";
    match defaults.get(id).and_then(|c| c.as_str()) {
        Some("b-safe") => Ok(true),
        Some("none") => Ok(false),
        other => Err(format!("{id} is {other:?}; the game's micro gives way only at b-safe or none")),
    }
}

/// A value from a gameplay default with `gap_kind = "unexported"`, in SI: one its pack omits.
/// Refused once `set` carries `name` itself, since the entry is then to be deleted.
fn unexported(defaults: &ChoicesFile, id: &str, set: &ParameterSet, name: &str) -> Result<f64, String> {
    if set.get(name).is_some() {
        return Err(format!("the pack's set {} now carries {name}; delete gameplay default {id} and read the pack's", set.id));
    }
    let c = defaults.get(id).ok_or_else(|| format!("gameplay-defaults.toml has no {id}"))?;
    let (v, unit) = c.as_f64().zip(c.unit).ok_or_else(|| format!("{id} must give a number and its unit"))?;
    Ok(unit.to_si(v))
}

/// How the game's walkers move on the micro tier: the social force model on the set named by
/// the gameplay default `pedestrian-micro-model`, with desired speeds drawn from the set's v⁰.
/// The pick, leaving out fluctuations (`pedestrian-micro-fluctuations`) and holding walls
/// (`pedestrian-walls`) are the engine's; every value, the ellipse step Δt among them, comes
/// from the pack.
pub fn game_social_force(pack: &Pack, defaults: &ChoicesFile) -> Result<(String, SocialForce, DesiredSpeed), String> {
    let id = "pedestrian-micro-model";
    let choice = defaults.get(id).and_then(|c| c.as_str()).ok_or_else(|| format!("gameplay-defaults.toml has no {id}"))?;
    let set_id =
        choice.strip_prefix("social-force/").ok_or_else(|| format!("{id} is {choice}; sim-core runs only the social force model"))?;
    let model = pack.models.iter().find(|m| m.node == SOCIAL_FORCE_NODE).ok_or("pack has no social force model")?;
    let set = model.parameter_set(set_id).ok_or_else(|| format!("the social force model has no parameter set {set_id}"))?;
    let fluctuations = "pedestrian-micro-fluctuations";
    match defaults.get(fluctuations).and_then(|c| c.as_str()) {
        Some("none") => {}
        other => return Err(format!("{fluctuations} is {other:?}; sim-core runs the social force model without fluctuations")),
    }
    let walls = "pedestrian-walls";
    match defaults.get(walls).and_then(|c| c.as_str()) {
        Some("impassable") => {}
        other => return Err(format!("{walls} is {other:?}; sim-core always holds walls")),
    }
    let v0 = set.get("v0").ok_or_else(|| format!("parameter set {set_id} has no v0"))?;
    let speed = match &v0.distribution {
        Some(d) if d.kind == pack::DistributionKind::Normal => DesiredSpeed {
            mean: v0.unit.to_si(d.mean.ok_or("v0's normal distribution has no mean")?),
            sd: v0.unit.to_si(d.sd.ok_or("v0's normal distribution has no sd")?),
        },
        _ => return Err(format!("{set_id}/v0 is not a normal distribution; sim-core draws desired speeds from one")),
    };
    let p = SocialForce {
        tau: si(set, "tau")?,
        v0_repulsion: si(set, "v0_repulsion")?,
        sigma: si(set, "sigma")?,
        u0: si(set, "u0")?,
        r: si(set, "r")?,
        sight_angle: si(set, "sight_angle")?,
        c: si(set, "c")?,
        vmax_ratio: si(set, "vmax_ratio")?,
        ellipse_step: si(set, "ellipse_step")?,
    };
    Ok((set_id.to_owned(), p, speed))
}

/// When the game's crossings let walkers start, and how fast a crossing's clearance is timed
/// at: the walk, s, the MUTCD timing's parameter the gameplay default `pedestrian-walk-interval`
/// names, and the clearance speed, m/s: the set's `clearance_walking_speed`, in ft/s or another
/// speed, which the pack carries from traffic-design's 7df02bda; until then the gameplay default
/// `pedestrian-clearance-speed` held the walking speed node's figure, and it is refused while it
/// stands beside the pack's. That walkers step off only on WALK is `pedestrian-signal-compliance`, read by
/// [`game_walker_arrivals`].
pub fn game_walk_signals(pack: &Pack, defaults: &ChoicesFile) -> Result<(f64, f64), String> {
    let model = pack.models.iter().find(|m| m.node == MUTCD_PEDESTRIAN_TIMING_NODE).ok_or("pack has no MUTCD pedestrian signal timing")?;
    let [set] = model.parameter_sets.as_slice() else {
        return Err(format!("MUTCD pedestrian signal timing has {} parameter sets; the game reads one", model.parameter_sets.len()));
    };
    let walk = match choice_str(defaults, "pedestrian-walk-interval")? {
        name @ ("walk_minimum" | "walk_low_volume") => si(set, name)?,
        other => return Err(format!("pedestrian-walk-interval is {other}; the game walks walk_minimum or walk_low_volume")),
    };
    // The clearance speed is the MUTCD's 3.5 ft/s, held by the corpus as a parameter in ft/s and
    // left out of the pack until the corpus maps that unit; the gameplay default quotes it around
    // the pack and is refused the day the set carries it.
    let id = "pedestrian-clearance-speed";
    let name = "clearance_walking_speed";
    let is_speed = |u: Unit| matches!(u, Unit::MetrePerSecond | Unit::KilometrePerHour | Unit::MilePerHour | Unit::FootPerSecond);
    let speed = match set.get(name) {
        Some(p) => {
            if defaults.get(id).is_some() {
                return Err(format!("the pack's set {} now carries {name}; delete gameplay default {id} and read the pack's", set.id));
            }
            if !is_speed(p.unit) {
                return Err(format!("{}'s {name} is in {}; the clearance speed is a speed", set.id, p.unit.symbol()));
            }
            si(set, name)?
        }
        None => {
            let c = defaults.get(id).ok_or_else(|| format!("gameplay-defaults.toml has no {id}"))?;
            let v = c.as_f64().ok_or_else(|| format!("{id} must give a number"))?;
            let unit = c.unit.ok_or_else(|| format!("{id} gives {v} with no unit; the clearance speed is a speed"))?;
            if !is_speed(unit) {
                return Err(format!("{id} is in {}; the clearance speed is a speed", unit.symbol()));
            }
            unit.to_si(v)
        }
    };
    if walk > 0.0 && speed > 0.0 {
        Ok((walk, speed))
    } else {
        Err(format!("{}'s walk and {id} must be positive", set.id))
    }
}

/// What traffic-design's packs give a signal's lost time and a lane's saturation flow, for the
/// probes to print beside the engine's own reckoning, which they do not replace: the FHWA
/// manual's lost time a phase and start-up lost time, s, from Webster's set, and HCM 2000's
/// base saturation flow, a lane a second, from its base saturation headway.
pub fn signal_site_inputs(pack: &Pack) -> Result<(f64, f64, f64), String> {
    let set = |node: &str| -> Result<&ParameterSet, String> {
        let model = pack.models.iter().find(|m| m.node == node).ok_or_else(|| format!("pack has no {node}"))?;
        match model.parameter_sets.as_slice() {
            [set] => Ok(set),
            sets => Err(format!("{node} has {} parameter sets; the probe reads one", sets.len())),
        }
    };
    let (webster, hcm) = (set(WEBSTER_NODE)?, set(HCM_LANE_GROUP_NODE)?);
    Ok((si(webster, "lost_time_per_phase")?, si(webster, "start_up_lost_time")?, 1.0 / si(hcm, "base_saturation_headway")?))
}

/// How many walkers come in at each end of the game's walkway, a second: the gameplay default
/// `pedestrian-arrivals`, given an hour. sim-core's walkers cross only at crossings and only on
/// WALK, and take a shortest way, so the defaults `pedestrian-signal-compliance` and
/// `pedestrian-route-choice` must say so.
pub fn game_walker_arrivals(defaults: &ChoicesFile) -> Result<f64, String> {
    for (id, rule) in [("pedestrian-signal-compliance", "walk-only"), ("pedestrian-route-choice", "shortest")] {
        match defaults.get(id).and_then(|c| c.as_str()) {
            Some(v) if v == rule => {}
            other => return Err(format!("{id} is {other:?}; sim-core's walkers run only {rule}")),
        }
    }
    let id = "pedestrian-arrivals";
    let rate = defaults.get(id).and_then(|c| c.as_f64()).ok_or_else(|| format!("gameplay-defaults.toml has no {id}"))?;
    if rate >= 0.0 {
        Ok(rate / 3600.0)
    } else {
        Err(format!("{id} must be at least 0"))
    }
}

/// Whether, by the gameplay default `vehicle-yielding-to-walkers`, the game holds a micro vehicle
/// for anyone on a crossing it would drive over who is heading for the half beside its link's
/// lanes as well as anyone on it: `own-half-or-heading`, the game's, or `own-half`, offered for a
/// trial, on it only.
pub fn game_vehicle_yielding(defaults: &ChoicesFile) -> Result<bool, String> {
    let id = "vehicle-yielding-to-walkers";
    match defaults.get(id).and_then(|c| c.as_str()) {
        Some("own-half-or-heading") => Ok(true),
        Some("own-half") => Ok(false),
        other => Err(format!("{id} is {other:?}; the game's vehicles give way only own-half-or-heading or own-half")),
    }
}

/// Whether, by the gameplay default `meso-walker-holds`, the game holds meso's movements for the
/// crossings its walkers have in use: `live-crossings`, the game's, or `none`, offered for a
/// trial.
pub fn game_meso_walker_holds(defaults: &ChoicesFile) -> Result<bool, String> {
    let id = "meso-walker-holds";
    match defaults.get(id).and_then(|c| c.as_str()) {
        Some("live-crossings") => Ok(true),
        Some("none") => Ok(false),
        other => Err(format!("{id} is {other:?}; the game's meso holds for walkers only live-crossings or none")),
    }
}

/// Model 26W's coefficients from `set`, in SI, with the employment density terms given by mode,
/// drive alone first, from the set or, while the pack omits them, from gameplay defaults. Each
/// mode's terms are read by its suffix: `shared_ride_2`, `shared_ride_3plus`, `transit`, `bike`
/// and `walk`; vehicles per worker is one term for both shared rides, and the shared rides have
/// no income term.
pub fn work_mode_choice(set: &ParameterSet, employment_density: [f64; 6]) -> Result<WorkModeChoice, String> {
    const MODES: [&str; 5] = ["shared_ride_2", "shared_ride_3plus", "transit", "bike", "walk"];
    let by_mode = |term: &str| -> Result<[f64; 6], String> {
        let mut a = [0.0; 6];
        for (k, m) in MODES.iter().enumerate() {
            a[k + 1] = si(set, &format!("nl_{term}_{m}"))?;
        }
        Ok(a)
    };
    let vpw_shared = si(set, "nl_vehicles_per_worker_shared_ride")?;
    Ok(WorkModeChoice {
        constant: by_mode("constant")?,
        cbd: by_mode("cbd")?,
        employment_density,
        vehicles_per_worker: [
            0.0,
            vpw_shared,
            vpw_shared,
            si(set, "nl_vehicles_per_worker_transit")?,
            si(set, "nl_vehicles_per_worker_bike")?,
            si(set, "nl_vehicles_per_worker_walk")?,
        ],
        income: [0.0, 0.0, 0.0, si(set, "nl_income_transit")?, si(set, "nl_income_bike")?, si(set, "nl_income_walk")?],
        cost_by_income: si(set, "nl_cost_by_income")?,
        time_motorized: si(set, "nl_time_motorized")?,
        time_non_motorized: si(set, "nl_time_non_motorized")?,
        ovt_by_distance: si(set, "nl_ovt_by_distance")?,
        motorized_theta: si(set, "nl_motorized_nest_logsum")?,
        shared_ride_theta: si(set, "nl_shared_ride_nest_logsum")?,
    })
}

/// The game's density terms' gameplay defaults, one a mode in [`work_mode_choice`]'s order.
pub const EMPLOYMENT_DENSITY_DEFAULTS: [&str; 5] = [
    "koppelman-bhat-2006-model-26w-employment-density-shared-ride-2",
    "koppelman-bhat-2006-model-26w-employment-density-shared-ride-3plus",
    "koppelman-bhat-2006-model-26w-employment-density-transit",
    "koppelman-bhat-2006-model-26w-employment-density-bike",
    "koppelman-bhat-2006-model-26w-employment-density-walk",
];

/// How the game's workers would choose a mode: Koppelman and Bhat's Model 26W on the set the
/// gameplay default `macro-work-mode-choice` names. The pick is the engine's; every coefficient
/// comes from the pack but the employment density terms, which travel-demand's pack omits for
/// want of their unit, employees per acre of a work zone's commercial and industrial land, in
/// the engine's schema: until it carries them they are read from their nodes by the five
/// [`EMPLOYMENT_DENSITY_DEFAULTS`], each in that unit and no other. The day the set carries
/// them, in that unit, they are read from it, and a default still standing beside them is
/// refused.
pub fn game_work_mode_choice(pack: &Pack, defaults: &ChoicesFile) -> Result<(String, WorkModeChoice), String> {
    let id = "macro-work-mode-choice";
    let choice = defaults.get(id).and_then(|c| c.as_str()).ok_or_else(|| format!("gameplay-defaults.toml has no {id}"))?;
    let set_id = choice
        .strip_prefix("koppelman-bhat-2006/")
        .ok_or_else(|| format!("{id} is {choice}; sim-core runs only Koppelman and Bhat's Model 26W"))?;
    let model = pack.models.iter().find(|m| m.node == KOPPELMAN_BHAT_NODE).ok_or("pack has no Koppelman and Bhat nested logit")?;
    let set = model.parameter_set(set_id).ok_or_else(|| format!("Koppelman and Bhat's nested logit has no parameter set {set_id}"))?;
    const MODES: [&str; 5] = ["shared_ride_2", "shared_ride_3plus", "transit", "bike", "walk"];
    const UNIT: Unit = Unit::PerEmployeePerCommercialAcre;
    let mut employment_density = [0.0; 6];
    if set.parameters.iter().any(|p| p.name.starts_with("nl_employment_density_")) {
        if let Some(d) = EMPLOYMENT_DENSITY_DEFAULTS.iter().find(|d| defaults.get(d).is_some()) {
            return Err(format!(
                "the pack's set {set_id} now carries employment density terms; delete gameplay default {d} and read the pack's"
            ));
        }
        for (k, m) in MODES.iter().enumerate() {
            let name = format!("nl_employment_density_{m}");
            let p = set.get(&name).ok_or_else(|| format!("the pack's set {set_id} carries density terms but not {name}"))?;
            if p.unit != UNIT {
                return Err(format!("{set_id}/{name} is in {}; Model 26W's density is read only in {}", p.unit.symbol(), UNIT.symbol()));
            }
            employment_density[k + 1] = si(set, &name)?;
        }
    } else {
        for (k, d) in EMPLOYMENT_DENSITY_DEFAULTS.iter().enumerate() {
            let c = defaults.get(d).ok_or_else(|| format!("gameplay-defaults.toml has no {d}"))?;
            let (v, unit) = c.as_f64().zip(c.unit).ok_or_else(|| format!("{d} must give a number and its unit"))?;
            if unit != UNIT {
                return Err(format!("{d} is in {}; Model 26W's density is read only in {}", unit.symbol(), UNIT.symbol()));
            }
            employment_density[k + 1] = unit.to_si(v);
        }
    }
    Ok((set_id.to_owned(), work_mode_choice(set, employment_density)?))
}

/// The price year of Model 26W's money, the year its income terms' unit names on the set the
/// gameplay default `macro-work-mode-choice` names: the money a cordon charge on the game's
/// trips is in, as it is added to the model's cost.
pub fn work_mode_choice_price_year(pack: &Pack, defaults: &ChoicesFile) -> Result<u16, String> {
    let (set_id, _) = game_work_mode_choice(pack, defaults)?;
    let model = pack.models.iter().find(|m| m.node == KOPPELMAN_BHAT_NODE).ok_or("pack has no Koppelman and Bhat nested logit")?;
    let set = model.parameter_set(&set_id).ok_or_else(|| format!("Koppelman and Bhat's nested logit has no parameter set {set_id}"))?;
    let years = ["nl_income_transit", "nl_income_walk"]
        .iter()
        .map(|name| match set.get(name).map(|p| p.unit) {
            Some(Unit::PerThousandUsd1990) => Ok(1990),
            Some(u) => Err(format!("{set_id}/{name} is in {u:?}, which names no price year")),
            None => Err(format!("{set_id} has no {name}")),
        })
        .collect::<Result<Vec<u16>, String>>()?;
    Ok(years[0])
}

/// How many days a year a cordon charge is levied, by the gameplay default
/// `cordon-charge-days-a-year`, which reads it around travel-demand's pack from the node it
/// omits: more than none and no more than a year's.
pub fn game_cordon_days(defaults: &ChoicesFile) -> Result<f64, String> {
    let id = "cordon-charge-days-a-year";
    let days = defaults.get(id).and_then(|c| c.as_f64()).ok_or_else(|| format!("gameplay-defaults.toml has no {id}"))?;
    if !(days > 0.0 && days <= 366.0) {
        return Err(format!("{id} is {days}; it must be more than 0 and at most 366"));
    }
    Ok(days)
}

/// NCHRP 758's baseline, from which ITE vehicle trips become person trips (its Eq. 1): the
/// transit and walk-and-bike shares every set of the model holds, which must agree, at
/// `occupancy` persons a vehicle, which must lie within the occupancy range every set holds.
pub fn person_trip_baseline(pack: &Pack, occupancy: f64) -> Result<ModeShares, String> {
    let model = pack.models.iter().find(|m| m.node == NCHRP_758_NODE).ok_or("pack has no NCHRP 758 person-trip conversion")?;
    let agreed = |name: &str| -> Result<f64, String> {
        let values = model.parameter_sets.iter().map(|s| si(s, name)).collect::<Result<Vec<_>, _>>()?;
        match values[..] {
            [] => Err("NCHRP 758 has no parameter set".to_owned()),
            [v, ..] if values.iter().all(|&w| w == v) => Ok(v),
            _ => Err(format!("NCHRP 758's sets disagree on {name}; a gameplay default must pick one")),
        }
    };
    for s in &model.parameter_sets {
        let p = s.get("occ_base").ok_or_else(|| format!("parameter set {} has no occ_base", s.id))?;
        let d = p.distribution.as_ref().ok_or_else(|| format!("{}/occ_base is not a range", s.id))?;
        let (Some(lo), Some(hi)) = (d.min, d.max) else {
            return Err(format!("{}/occ_base has no bounds", s.id));
        };
        if !(p.unit.to_si(lo)..=p.unit.to_si(hi)).contains(&occupancy) {
            return Err(format!("an occupancy of {occupancy} is outside {}/occ_base, {lo} to {hi}", s.id));
        }
    }
    Ok(ModeShares { occupancy, transit: agreed("transit_base")?, walk_bike: agreed("walkbike_base")? })
}

/// The baseline the game's ITE vehicle trips become person trips at: NCHRP 758's, at the
/// occupancy the gameplay default `macro-person-trip-baseline-occupancy` picks within the
/// range the pack holds. The pick is the engine's; the range and shares come from the pack.
pub fn game_person_trip_baseline(pack: &Pack, defaults: &ChoicesFile) -> Result<ModeShares, String> {
    let id = "macro-person-trip-baseline-occupancy";
    let occupancy = defaults.get(id).and_then(|c| c.as_f64()).ok_or_else(|| format!("gameplay-defaults.toml has no {id}"))?;
    person_trip_baseline(pack, occupancy)
}

/// Model 26W's estimation sample, the set holding its variables' values in the data it was fitted to.
fn estimation_sample(pack: &Pack) -> Result<&ParameterSet, String> {
    let model = pack.models.iter().find(|m| m.node == KOPPELMAN_BHAT_NODE).ok_or("pack has no Koppelman and Bhat nested logit")?;
    model
        .parameter_set(MTC_1990_SAMPLE_SET)
        .ok_or_else(|| format!("Koppelman and Bhat's nested logit has no parameter set {MTC_1990_SAMPLE_SET}"))
}

/// Persons in each of the game's shared rides of three or more: the occupancy of Model 26W's
/// estimation sample that the gameplay default `macro-shared-ride-3plus-occupancy` picks,
/// `koppelman-bhat-2006/mtc-1990-estimation-sample/<parameter>`. The pick is the engine's; the
/// value is the pack's.
pub fn game_shared_ride_3plus_occupancy(pack: &Pack, defaults: &ChoicesFile) -> Result<f64, String> {
    let id = "macro-shared-ride-3plus-occupancy";
    let choice = choice_str(defaults, id)?;
    let name = choice
        .strip_prefix("koppelman-bhat-2006/")
        .and_then(|rest| rest.strip_prefix(MTC_1990_SAMPLE_SET))
        .and_then(|rest| rest.strip_prefix('/'))
        .ok_or_else(|| format!("{id} is {choice}; it must name a parameter of koppelman-bhat-2006/{MTC_1990_SAMPLE_SET}"))?;
    let n = si(estimation_sample(pack)?, name)?;
    if n < 3.0 {
        return Err(format!("{id} is {n}; a shared ride of three or more holds at least three"));
    }
    Ok(n)
}

/// The share of the trip ends at an industrial park (land use 130) made by heavy vehicles, with
/// the `<set>/<parameter>` it came from: land-use-activity's weekday daily truck share, ITE's
/// truck rate over its vehicle rate. That a daily share holds in each hour of the day is the
/// engine's reading; the share is the pack's.
pub fn game_heavy_share_land_use_130(pack: &Pack) -> Result<Picked, String> {
    let (set, name) = ("ite-2021", "s_130_weekday_daily");
    let model = pack.models.iter().find(|m| m.node == ITE_NODE).ok_or("pack has no ITE average-rate method")?;
    let ps = model.parameter_set(set).ok_or_else(|| format!("the ITE average-rate method has no parameter set {set}"))?;
    let share = si(ps, name)?;
    if !(0.0..=1.0).contains(&share) {
        return Err(format!("{set}/{name} is {share}; a share lies from 0 to 1"));
    }
    Ok((format!("{set}/{name}"), share))
}

/// The heavy vehicle trip ends a dwelling makes a weekday, with the `<set>/<parameter>`s they came
/// from: twice land-use-activity's QRFM single-unit and combination truck destinations a
/// household a day, a truck that arrives leaving again. The four-tire destinations are vans and
/// pickups, which drive as cars, and are left out. That a household is a dwelling is the pack's
/// unit; the doubling and the classes are the engine's reading.
pub fn game_heavy_ends_a_dwelling(pack: &Pack) -> Result<Picked, String> {
    let set = "fhwa-1996";
    let model = pack.models.iter().find(|m| m.node == QRFM_NODE).ok_or("pack has no QRFM commercial vehicle trip generation")?;
    let ps = model.parameter_set(set).ok_or_else(|| format!("the QRFM's trip generation has no parameter set {set}"))?;
    let names = ["household_single_unit_daily", "household_combination_daily"];
    let mut ends = 0.0;
    for name in names {
        let p = ps.get(name).ok_or_else(|| format!("parameter set {set} has no {name}"))?;
        if p.unit != Unit::PerDwellingUnit {
            return Err(format!("{set}/{name} is per {:?}, not per dwelling", p.unit));
        }
        ends += 2.0 * si(ps, name)?;
    }
    Ok((names.map(|n| format!("{set}/{n}")).join(" + "), ends))
}

/// How a heavy vehicle drives: `car`, the game's micro set, with the length of the gameplay
/// default `fleet-heavy-length` and its v0 scaled by `fleet-heavy-desired-speed-ratio`.
pub fn game_heavy_driver(car: IdmParams, defaults: &ChoicesFile) -> Result<IdmParams, String> {
    let get = |id: &str| defaults.get(id).and_then(|c| c.as_f64()).ok_or_else(|| format!("gameplay-defaults.toml has no {id}"));
    let (length, ratio) = (get("fleet-heavy-length")?, get("fleet-heavy-desired-speed-ratio")?);
    if length <= car.length || !(ratio > 0.0 && ratio <= 1.0) {
        return Err(format!("a heavy vehicle is longer than a car ({length} m) and wants no more than its speed ({ratio})"));
    }
    Ok(IdmParams { length, v0: car.v0 * ratio, ..car })
}

/// The truck figures traffic-design holds and its pack leaves out, read around the pack as
/// comparators for the game's heavy driver ([`game_heavy_driver`]): the errata's freeway truck
/// column (gameplay defaults `heavy-freeway-desired-speed`, `heavy-freeway-time-headway`,
/// `heavy-freeway-jam-distance`, `heavy-freeway-max-acceleration`,
/// `heavy-freeway-comfortable-deceleration`), the order of a truck's time gap in any scenario
/// (`heavy-time-headway-order`), the authors' simulator's rule for making a truck from a car and
/// its city truck length (`heavy-simulator-time-headway-factor`,
/// `heavy-simulator-acceleration-factor`, `heavy-simulator-city-length`), all from [`IDM_NODE`];
/// and Agent and Crabtree 1982's Kentucky saturation headways, NCHRP 505's design length and its
/// 100 lb/hp truck's acceleration (`heavy-combination-saturation-headway`,
/// `heavy-car-saturation-headway`, `heavy-semitrailer-length`, `heavy-semitrailer-acceleration`)
/// from [`TRACTOR_SEMITRAILER_NODE`]; and the weakest of their tiers, inference for the metric
/// acceleration. Read by nothing in play. Each default is refused the day a set of a model of
/// the pack carries its figure from its node, when the probe reads the set.
#[derive(Debug, Clone, PartialEq)]
pub struct HeavyDriverComparators {
    /// The freeway column's v0, m/s.
    pub freeway_v0: f64,
    /// The freeway column's T, s.
    pub freeway_t: f64,
    /// The freeway column's s0, m.
    pub freeway_s0: f64,
    /// The freeway column's a, m/s².
    pub freeway_a: f64,
    /// The freeway column's b, m/s².
    pub freeway_b: f64,
    /// The order of a truck's T in any scenario, s.
    pub order_t: f64,
    /// The simulator's factor on a car's T.
    pub simulator_t_factor: f64,
    /// The simulator's factor on a car's a.
    pub simulator_a_factor: f64,
    /// The simulator's city truck length, m.
    pub simulator_city_length: f64,
    /// The Kentucky saturation headways of a through combination truck and a through car, s.
    pub saturation_headways: (f64, f64),
    /// NCHRP 505's design tractor-semitrailer length, m.
    pub semitrailer_length: f64,
    /// NCHRP 505's 100 lb/hp truck's mean acceleration from a stop to 40 mph, m/s².
    pub semitrailer_a: f64,
    pub tier: Tier,
}

impl HeavyDriverComparators {
    /// The errata's freeway truck on a street whose cars drive by `car`, `length` long: the
    /// column's T, s0, a and b, its v0 or the car's where the street's cars want less, and the
    /// car's δ and s1, which the column does not give.
    pub fn freeway_truck(&self, car: IdmParams, length: f64) -> IdmParams {
        IdmParams {
            v0: car.v0.min(self.freeway_v0),
            t: self.freeway_t,
            a: self.freeway_a,
            b: self.freeway_b,
            s0: self.freeway_s0,
            length,
            ..car
        }
    }

    /// A truck as the authors' simulator makes one from `car`: T and a by its factors, v0 capped
    /// at the freeway column's, s0 and b the car's, the simulator's city length.
    pub fn simulator_truck(&self, car: IdmParams) -> IdmParams {
        IdmParams {
            v0: car.v0.min(self.freeway_v0),
            t: car.t * self.simulator_t_factor,
            a: car.a * self.simulator_a_factor,
            length: self.simulator_city_length,
            ..car
        }
    }

    /// `car` with T of the order the errata give for a truck in any scenario, `length` long.
    pub fn order_truck(&self, car: IdmParams, length: f64) -> IdmParams {
        IdmParams { t: self.order_t, length, ..car }
    }

    /// NCHRP 505's tractor-semitrailer: the freeway truck at the design length, with the 100
    /// lb/hp truck's acceleration.
    pub fn semitrailer(&self, car: IdmParams) -> IdmParams {
        IdmParams { a: self.semitrailer_a, ..self.freeway_truck(car, self.semitrailer_length) }
    }

    /// The Kentucky passenger-car equivalent of a through combination truck: its saturation
    /// headway over a car's.
    pub fn kentucky_pce(&self) -> f64 {
        self.saturation_headways.0 / self.saturation_headways.1
    }
}

/// Reads [`HeavyDriverComparators`] from `defaults` and traffic-design's pack.
pub fn game_heavy_driver_comparators(pack: &Pack, defaults: &ChoicesFile) -> Result<HeavyDriverComparators, String> {
    let mut tier = Tier::Verified;
    let mut read = |id: &str, node: &str, unit: Unit, as_: &str| -> Result<f64, String> {
        let (c, t) = read_around(pack, defaults, id, node, unit, as_)?;
        let v = c.as_f64().filter(|v| *v > 0.0).ok_or_else(|| format!("{id} must be above nothing"))?;
        for model in &pack.models {
            refuse_carried_parameter(model, id, node, v, unit)?;
        }
        tier = tier.max(t);
        Ok(unit.to_si(v))
    };
    let (idm, semi) = (IDM_NODE, TRACTOR_SEMITRAILER_NODE);
    let (s, m, acc, one) = (Unit::Second, Unit::Metre, Unit::MetrePerSecondSquared, Unit::Dimensionless);
    let freeway_v0 = read("heavy-freeway-desired-speed", idm, Unit::KilometrePerHour, "km/h")?;
    let freeway_t = read("heavy-freeway-time-headway", idm, s, "s")?;
    let freeway_s0 = read("heavy-freeway-jam-distance", idm, m, "m")?;
    let freeway_a = read("heavy-freeway-max-acceleration", idm, acc, "m/s^2")?;
    let freeway_b = read("heavy-freeway-comfortable-deceleration", idm, acc, "m/s^2")?;
    let order_t = read("heavy-time-headway-order", idm, s, "s")?;
    let simulator_t_factor = read("heavy-simulator-time-headway-factor", idm, one, "a factor")?;
    let simulator_a_factor = read("heavy-simulator-acceleration-factor", idm, one, "a factor")?;
    let simulator_city_length = read("heavy-simulator-city-length", idm, m, "m")?;
    let saturation_headways =
        (read("heavy-combination-saturation-headway", semi, s, "s")?, read("heavy-car-saturation-headway", semi, s, "s")?);
    let semitrailer_length = read("heavy-semitrailer-length", semi, m, "m")?;
    let semitrailer_a = read("heavy-semitrailer-acceleration", semi, acc, "m/s^2")?;
    if simulator_t_factor < 1.0 || simulator_a_factor > 1.0 {
        return Err("the simulator's truck wants no less time than a car and no more acceleration".into());
    }
    if saturation_headways.0 <= saturation_headways.1 {
        return Err("a combination truck's saturation headway is longer than a car's".into());
    }
    Ok(HeavyDriverComparators {
        freeway_v0,
        freeway_t,
        freeway_s0,
        freeway_a,
        freeway_b,
        order_t,
        simulator_t_factor,
        simulator_a_factor,
        simulator_city_length,
        saturation_headways,
        semitrailer_length,
        semitrailer_a,
        tier,
    })
}

/// The speed falls traffic-design's lane-narrowing mechanism holds for a narrowing a driver feels
/// or must steer around, read around the pack from [`LANE_NARROWING_NODE`] as comparators: the
/// rumble strips' fall in the 85th percentile (`narrowing-rumble-strip-speed-fall`), the two ends
/// of the kerbed chokers' falls (`narrowing-choker-speed-fall-low`,
/// `narrowing-choker-speed-fall-high`) and Ewing's average over seven narrowings
/// (`narrowing-review-speed-fall`), each m/s; and the weakest of their tiers, inference for the
/// mechanism's standing. Read by nothing in play: no street in the game narrows, and neither
/// the grid's lane width nor works that close a lane move a driver's desired speed. Each default
/// is refused the day a set of a model of the pack carries its figure from the node.
#[derive(Debug, Clone, PartialEq)]
pub struct NarrowingComparators {
    /// The rumble strips' fall in the 85th-percentile speed, m/s.
    pub rumble_strips: f64,
    /// The kerbed chokers' smallest and largest falls in the 85th-percentile speed, m/s.
    pub chokers: (f64, f64),
    /// Ewing's average fall in the 85th-percentile speed over seven narrowings, m/s.
    pub review: f64,
    pub tier: Tier,
}

/// Reads [`NarrowingComparators`] around `pack` from `defaults`.
pub fn game_narrowing_comparators(pack: &Pack, defaults: &ChoicesFile) -> Result<NarrowingComparators, String> {
    let mut tier = Tier::Verified;
    let mut read = |id: &str| -> Result<f64, String> {
        let (c, t) = read_around(pack, defaults, id, LANE_NARROWING_NODE, Unit::MilePerHour, "mph")?;
        let v = c.as_f64().filter(|v| *v > 0.0).ok_or_else(|| format!("{id} must be a fall above nothing"))?;
        for model in &pack.models {
            refuse_carried_parameter(model, id, LANE_NARROWING_NODE, v, Unit::MilePerHour)?;
        }
        tier = tier.max(t);
        Ok(Unit::MilePerHour.to_si(v))
    };
    let rumble_strips = read("narrowing-rumble-strip-speed-fall")?;
    let chokers = (read("narrowing-choker-speed-fall-low")?, read("narrowing-choker-speed-fall-high")?);
    let review = read("narrowing-review-speed-fall")?;
    if chokers.0 >= chokers.1 {
        return Err("the chokers' smallest fall must be below their largest".into());
    }
    Ok(NarrowingComparators { rumble_strips, chokers, review, tier })
}

/// What tier-1's context says sends vehicle-km disaggregated by speed, as the engine's are, to
/// Tier 2.
pub const NON_EXHAUST_PM25_TIER_RULE: &str = "its decision tree sends vehicle-km disaggregated by speed to Tier 2";

/// The non-exhaust PM2.5 the game's vehicles emit per vehicle-metre driven, from the source
/// term's set the guidebook names for vehicle-km disaggregated by speed: tier-1's context says
/// its decision tree sends them to Tier 2, and every metre the engine drives has a mean speed.
/// The factors come from the pack. Tier 1's rate per distance stays in `NonExhaustPm25`, unread.
/// Tier 2's are each wear's total suspended particulate factor times its
/// PM2.5 share, with tyre and brake wear scaled by the set's speed corrections, which take a
/// trip's mean speed.
pub fn game_non_exhaust_pm25(pack: &Pack) -> Result<(String, NonExhaustPm25), String> {
    let term = pack.source_terms.iter().find(|t| t.node == NON_EXHAUST_PM25_NODE).ok_or("pack has no non-exhaust PM2.5 source term")?;
    let names = |s: &&ParameterSet| s.id == "tier-1" && s.context.as_deref().is_some_and(|c| c.contains(NON_EXHAUST_PM25_TIER_RULE));
    if !term.parameter_sets.iter().any(|s| names(&s)) {
        return Err(format!("non-exhaust PM2.5's tier-1 context no longer says \"{NON_EXHAUST_PM25_TIER_RULE}\""));
    }
    let choice = "tier-2";
    let set =
        term.parameter_sets.iter().find(|s| s.id == choice).ok_or_else(|| format!("non-exhaust PM2.5 has no parameter set {choice}"))?;
    let wear = |tsp: &str, share: &str, part: &str, line: &str| -> Result<SpeedCorrected, String> {
        Ok(SpeedCorrected {
            factor: si(set, tsp)? * si(set, share)?,
            intercept: si(set, &format!("s_{part}_v_{line}_intercept"))?,
            slope: si(set, &format!("s_{part}_v_{line}_slope"))?,
            slow: si(set, &format!("s_{part}_v_below_40"))?,
            fast: si(set, &format!("s_{part}_v_above_{}", &line[6..]))?,
        })
    };
    let pm = NonExhaustPm25::Tier2 {
        road: si(set, "ef_r")? * si(set, "f_r_pm25")?,
        tyre: wear("ef_tsp_t", "f_t_pm25", "t", "40_to_90")?,
        brake: wear("ef_tsp_b", "f_b_pm25", "b", "40_to_95")?,
    };
    Ok((choice.to_owned(), pm))
}

/// Light vehicles' rolling noise, from the CNOSSOS-EU source term: the set that gives each
/// octave band's A_R, B_R and A-weighting, and the reference speed from the set that gives it,
/// with those two sets' ids. The pack holds category 1 only, light motor vehicles.
pub fn game_rolling_noise(pack: &Pack) -> Result<([String; 2], RollingNoise), String> {
    let term = pack.source_terms.iter().find(|t| t.node == ROLLING_NOISE_NODE).ok_or("pack has no CNOSSOS-EU rolling noise source term")?;
    let holding = |name: &str| {
        let sets: Vec<_> = term.parameter_sets.iter().filter(|s| s.get(name).is_some()).collect();
        match sets[..] {
            [set] => Ok(set),
            _ => Err(format!("CNOSSOS-EU rolling noise has {} sets giving {name}; the game reads one", sets.len())),
        }
    };
    let (coefficients, reference) = (holding("a_r_1000hz")?, holding("v_ref")?);
    let bands = OCTAVE_BANDS
        .iter()
        .map(|hz| {
            Ok(Band {
                a: si(coefficients, &format!("a_r_{hz}hz"))?,
                b: si(coefficients, &format!("b_r_{hz}hz"))?,
                a_weighting: si(coefficients, &format!("awc_{hz}hz"))?,
            })
        })
        .collect::<Result<_, String>>()?;
    Ok(([coefficients.id.clone(), reference.id.clone()], RollingNoise { bands, v_ref: si(reference, "v_ref")? }))
}

/// How the game's asphalt reflects shortwave radiation as it ages: the aging model's α0, A and
/// B from the source term's set the gameplay default `asphalt-albedo-set` names, with the set's
/// id. That an overlay restarts the course is the set's context; that a reconstruction does
/// too, and that one site's course is every street's, are the engine's.
pub fn game_asphalt_albedo(pack: &Pack, defaults: &ChoicesFile) -> Result<(String, AsphaltAlbedo), String> {
    let term = pack.source_terms.iter().find(|t| t.node == ASPHALT_ALBEDO_NODE).ok_or("pack has no asphalt pavement albedo source term")?;
    let id = choice_str(defaults, "asphalt-albedo-set")?;
    let set = term.parameter_sets.iter().find(|s| s.id == id).ok_or_else(|| format!("asphalt pavement albedo has no set {id}"))?;
    let albedo = AsphaltAlbedo { alpha_0: si(set, "aging_alpha_0")?, a: si(set, "aging_a")?, b: si(set, "aging_b")? };
    Ok((set.id.clone(), albedo))
}

/// The day–evening–night level's periods and penalties: the hours its day, evening and night
/// begin, and the evening's and the night's penalties. They are the pack's exposure
/// `road-traffic-noise-lden`, which the pack carries from urban-environment-health's 3443843a;
/// until then the gameplay defaults `lden-hours`, `lden-evening-penalty` and
/// `lden-night-penalty` held the exposure node's figures, read around the pack. A pack that carries them while a default still stands is refused, so
/// the default is deleted as the pack fills its gap.
pub fn game_lden(pack: &Pack, defaults: &ChoicesFile) -> Result<Lden, String> {
    const IDS: [&str; 3] = ["lden-hours", "lden-evening-penalty", "lden-night-penalty"];
    if let Some(x) = pack.exposures.iter().find(|x| x.node == LDEN_NODE) {
        if let Some(id) = IDS.iter().find(|id| defaults.get(id).is_some()) {
            return Err(format!("the pack carries {LDEN_NODE}; delete the gameplay default {id}"));
        }
        let period = |name: &str| -> Result<(usize, &str, &str), String> {
            let p = x.period(name).ok_or_else(|| format!("{LDEN_NODE} has no {name} period"))?;
            match (p.start_hour(), p.start.ends_with(":00")) {
                (Some(h), true) => Ok((h, p.start.as_str(), p.end.as_str())),
                _ => Err(format!("{LDEN_NODE}'s {name} must start on the hour, not at {}", p.start)),
            }
        };
        let [(day_from, day_start, day_end), (evening_from, evening_start, evening_end), (night_from, night_start, night_end)] =
            [period("day")?, period("evening")?, period("night")?];
        if day_end != evening_start || evening_end != night_start || night_end != day_start {
            return Err(format!("{LDEN_NODE}'s day, evening and night must each end where the next begins"));
        }
        if !(day_from < evening_from && evening_from < night_from) {
            return Err(format!("{LDEN_NODE}'s day, evening and night must begin in order within a day"));
        }
        let db = |name: &str| -> Result<f64, String> {
            match x.get(name) {
                Some(p) if p.unit == Unit::Decibel && p.value.is_some() => Ok(p.value.unwrap_or_default()),
                _ => Err(format!("{LDEN_NODE}/{name} must give a number of dB")),
            }
        };
        return Ok(Lden {
            day_from,
            evening_from,
            night_from,
            evening_penalty: db("evening_penalty")?,
            night_penalty: db("night_penalty")?,
        });
    }
    let id = IDS[0];
    let hours: Vec<usize> = defaults
        .get(id)
        .and_then(|c| c.value.as_array())
        .map(|a| a.iter().filter_map(|v| v.as_integer().and_then(|h| usize::try_from(h).ok())).collect())
        .unwrap_or_default();
    let [day_from, evening_from, night_from] = hours[..] else {
        return Err(format!("{id} must give three whole hours, the day's, the evening's and the night's"));
    };
    if !(day_from < evening_from && evening_from < night_from && night_from < 24) {
        return Err(format!("{id} must give the day's, evening's and night's hours in order within a day"));
    }
    let db = |id: &str| -> Result<f64, String> {
        let c = defaults.get(id).ok_or_else(|| format!("gameplay-defaults.toml has no {id}"))?;
        match (c.as_f64(), c.unit) {
            (Some(v), Some(Unit::Decibel)) => Ok(v),
            _ => Err(format!("{id} must give a number of dB")),
        }
    };
    Ok(Lden { day_from, evening_from, night_from, evening_penalty: db(IDS[1])?, night_penalty: db(IDS[2])? })
}

/// How road traffic noise at a dwelling's façade raises its risk of ischaemic heart disease: the
/// pack's effect `road-noise-raises-ihd-incidence`, a relative rise per 10 dB of Lden, above the
/// effect's threshold, which the pack carries from urban-environment-health's 3443843a; until
/// then the gameplay default `road-noise-ihd-threshold` held the pathway node's threshold; with
/// the effect's id. A pack that carries the threshold while the default stands is refused.
pub fn game_road_noise_ihd(pack: &Pack, defaults: &ChoicesFile) -> Result<(String, NoiseRisk), String> {
    let effect =
        pack.effects.iter().find(|e| e.id == ROAD_NOISE_IHD_EFFECT).ok_or_else(|| format!("pack has no effect {ROAD_NOISE_IHD_EFFECT}"))?;
    let m = effect.magnitude.as_ref().ok_or_else(|| format!("{ROAD_NOISE_IHD_EFFECT} gives no magnitude"))?;
    if !m.relative || !matches!(m.unit, Unit::Dimensionless) || !m.basis.contains("per 10 dB") {
        return Err(format!(
            "{ROAD_NOISE_IHD_EFFECT} must give a relative rise per 10 dB, not {} {} on {}",
            m.value,
            m.unit.symbol(),
            m.basis
        ));
    }
    let id = "road-noise-ihd-threshold";
    let threshold = match (&m.threshold, defaults.get(id)) {
        (Some(_), Some(_)) => return Err(format!("{ROAD_NOISE_IHD_EFFECT} carries its threshold; delete the gameplay default {id}")),
        (Some(t), None) if t.unit == Unit::Decibel => t.value,
        (Some(t), None) => return Err(format!("{ROAD_NOISE_IHD_EFFECT}'s threshold must be in dB, not {}", t.unit.symbol())),
        (None, c) => match c.map(|c| (c.as_f64(), c.unit)) {
            Some((Some(v), Some(Unit::Decibel))) => v,
            Some(_) => return Err(format!("{id} must give a number of dB")),
            None => return Err(format!("gameplay-defaults.toml has no {id}")),
        },
    };
    Ok((effect.id.clone(), NoiseRisk { per_10_db: m.value, threshold }))
}

/// How road traffic noise at a dwelling's façade annoys its residents, read around the pack: the
/// curve of the share highly annoyed and the odds ratio per 10 dB, the node they are held in
/// and the weaker of their tiers.
#[derive(Debug, Clone, PartialEq)]
pub struct RoadNoiseAnnoyance {
    pub annoyance: Annoyance,
    pub node: String,
    pub tier: Tier,
}

/// How road traffic noise at a dwelling's façade annoys its residents: Guski 2017's curve of the
/// share highly annoyed, %HA = a + b·Lden + c·Lden², the range it was fitted over and his pooled
/// odds ratio per 10 dB, which urban-environment-health holds at verified in
/// [`ROAD_NOISE_ANNOYANCE_NODE`] and its pack does not export, read around the pack as the
/// gameplay defaults `road-noise-annoyance-curve`, `road-noise-annoyance-curve-range` and
/// `road-noise-annoyance-odds-ratio`, each required to be a gap of kind unexported on that
/// node, to carry its span and tier, and to be in its unit: none for the coefficients, dB for
/// the range, dimensionless for the odds ratio. Refused the day the pack exports an effect
/// measuring [`HIGH_NOISE_ANNOYANCE_OUTCOME`], when the entries are to be deleted and the
/// effect read.
pub fn game_road_noise_annoyance(pack: &Pack, defaults: &ChoicesFile) -> Result<RoadNoiseAnnoyance, String> {
    if let Some(e) = pack.effects.iter().find(|e| e.measure == HIGH_NOISE_ANNOYANCE_OUTCOME) {
        return Err(format!(
            "the pack now exports {} on {HIGH_NOISE_ANNOYANCE_OUTCOME}; delete the road-noise-annoyance gameplay defaults and read it",
            e.id
        ));
    }
    let node = ROAD_NOISE_ANNOYANCE_NODE;
    let read = |id: &str, unit: Option<Unit>| -> Result<(&pack::defaults::Choice, Tier), String> {
        let c = defaults.get(id).ok_or_else(|| format!("gameplay-defaults.toml has no {id}"))?;
        if c.gap_kind != pack::defaults::GapKind::Unexported || c.omitted_node.as_deref() != Some(node) {
            return Err(format!("{id} must be a gap of kind Unexported on {node}"));
        }
        let (Some(_), Some(tier)) = (&c.span, c.tier) else {
            return Err(format!("{id} must quote the span it is read from, with its tier"));
        };
        if c.unit != unit {
            return Err(match unit {
                Some(u) => format!("{id} must be in {}", u.symbol()),
                None => format!("{id} carries no unit, its coefficients being in %, %/dB and %/dB²"),
            });
        }
        Ok((c, tier))
    };
    let numbers = |c: &pack::defaults::Choice, n: usize| -> Result<Vec<f64>, String> {
        c.as_f64s().filter(|v| v.len() == n && v.iter().all(|x| x.is_finite())).ok_or_else(|| format!("{} must give {n} numbers", c.id))
    };
    let (curve, curve_tier) = read("road-noise-annoyance-curve", None)?;
    let k = numbers(curve, 3)?;
    let (range, range_tier) = read("road-noise-annoyance-curve-range", Some(Unit::Decibel))?;
    let r = numbers(range, 2)?;
    if r[0] >= r[1] {
        return Err(format!("{} must run from a lower level to a higher, not {} to {} dB", range.id, r[0], r[1]));
    }
    let (odds, odds_tier) = read("road-noise-annoyance-odds-ratio", Some(Unit::Dimensionless))?;
    let odds_per_10_db =
        odds.as_f64().filter(|o| o.is_finite() && *o > 1.0).ok_or_else(|| format!("{} must give a ratio above 1", odds.id))?;
    let annoyance = Annoyance { coefficients: [k[0], k[1], k[2]], range: (r[0], r[1]), odds_per_10_db };
    for end in [r[0], r[1]] {
        let share = annoyance.highly_annoyed(end);
        if !(0.0..=100.0).contains(&share) {
            return Err(format!("{} gives {share}% highly annoyed at {end} dB; a share is between 0 and 100", curve.id));
        }
    }
    Ok(RoadNoiseAnnoyance { annoyance, node: node.to_string(), tier: curve_tier.max(range_tier).max(odds_tier) })
}

/// The AASHTO 1993 flexible design equation's constants, from a set of its model's.
pub fn aashto_93(set: &ParameterSet) -> Result<Aashto93, String> {
    Ok(Aashto93 {
        sn_coefficient: si(set, "sn_coefficient")?,
        constant_term: si(set, "constant_term")?,
        denominator_constant: si(set, "denominator_constant")?,
        denominator_coefficient: si(set, "denominator_coefficient")?,
        denominator_exponent: si(set, "denominator_exponent")?,
        mr_coefficient: si(set, "mr_coefficient")?,
        mr_constant: si(set, "mr_constant")?,
        psi_initial_ref: si(set, "psi_initial_ref")?,
        psi_terminal_ref: si(set, "psi_terminal_ref")?,
    })
}

/// How the game's streets are built and wear: the AASHTO 1993 equation from the one set of the
/// pack's that carries it, and the design each street's pavement takes for its own traffic, with
/// the serviceability at which it is worn out. The reliability Z_R is the equation set's
/// parameter the gameplay default `pavement-reliability-z-r` names, the terminal serviceability
/// the `<set>/<parameter>` that `pavement-terminal-serviceability` names, and the design period the parameter
/// `pavement-design-period-years` names in the design-ESAL set `pavement-esal-heavy-factor`
/// picks. The growth factor is a gameplay default (`pavement-design-growth-factor`), and so is
/// the load a street is designed for, its weekday ESALs as the city is founded
/// (`pavement-design-load`). The subgrade modulus `pavement-subgrade-resilient-modulus-psi` is a
/// number in psi while the equation set carries no modulus, as the pinned pack carries none, and
/// the name of one of the set's `m_r_*` parameters, in psi, the day it does; a number beside a
/// carried modulus is refused, naming the moduli to pick from, and so is a modulus in any other
/// unit. The equation takes M_R in psi, so the design keeps it in psi whatever it was read
/// through. A street starts at the equation's reference initial serviceability, which is the
/// engine's reading. The pack gives S0 only as a range, so a Z_R other than 0 is refused: it
/// would need a pick of S0 as well.
pub fn game_pavement(pack: &Pack, defaults: &ChoicesFile) -> Result<(String, Design), String> {
    let model = pack.models.iter().find(|m| m.node == AASHTO_93_NODE).ok_or("pack has no AASHTO 1993 flexible model")?;
    let carrying: Vec<_> = model.parameter_sets.iter().filter(|s| aashto_93(s).is_ok()).collect();
    let [set] = carrying[..] else {
        return Err(format!("{} of the AASHTO 1993 flexible model's sets carry the equation; the game reads one", carrying.len()));
    };
    let eq = aashto_93(set)?;
    let terminal = {
        let id = "pavement-terminal-serviceability";
        let pick = choice_str(defaults, id)?;
        let (name, p) = pick.split_once('/').ok_or_else(|| format!("{id}: {pick} must be <set>/<parameter>"))?;
        si(model.parameter_set(name).ok_or_else(|| format!("the AASHTO 1993 flexible model has no parameter set {name}"))?, p)?
    };
    let get = |id: &str| defaults.get(id).and_then(|c| c.as_f64()).ok_or_else(|| format!("gameplay-defaults.toml has no {id}"));
    let esal_set = {
        let id = "pavement-esal-heavy-factor";
        let pick = choice_str(defaults, id)?;
        let (name, _) = pick.split_once('/').ok_or_else(|| format!("{id}: {pick} must be <set>/<parameter>"))?;
        let model = pack.models.iter().find(|m| m.node == DESIGN_ESAL_NODE).ok_or("pack has no design-ESAL model")?;
        model.parameter_set(name).ok_or_else(|| format!("the design-ESAL model has no parameter set {name}"))?
    };
    let mr_psi = {
        let id = "pavement-subgrade-resilient-modulus-psi";
        let c = defaults.get(id).ok_or_else(|| format!("gameplay-defaults.toml has no {id}"))?;
        let carried: Vec<&str> = set.parameters.iter().map(|p| p.name.as_str()).filter(|n| n.starts_with("m_r_")).collect();
        let in_psi = |unit: Unit, what: &str| {
            if unit == Unit::Psi {
                Ok(())
            } else {
                Err(format!("{what} is in {}; the AASHTO 1993 equation takes M_R in psi", unit.symbol()))
            }
        };
        let pa = match (c.as_f64(), c.as_str()) {
            (Some(v), _) => {
                if !carried.is_empty() {
                    return Err(format!(
                        "the equation set {} carries moduli {carried:?}; {id} must name one of them, not give {v}",
                        set.id
                    ));
                }
                let unit = c.unit.ok_or_else(|| format!("{id} gives {v} with no unit; the AASHTO 1993 equation takes M_R in psi"))?;
                in_psi(unit, id)?;
                unit.to_si(v)
            }
            (None, Some(name)) => {
                let p = set
                    .get(name)
                    .filter(|_| carried.contains(&name))
                    .ok_or_else(|| format!("{id} names {name}; the equation set {} carries moduli {carried:?}", set.id))?;
                in_psi(p.unit, &format!("{}/{name}", set.id))?;
                si(set, name)?
            }
            (None, None) => return Err(format!("{id} must be a modulus in psi or the name of one the equation set carries")),
        };
        Unit::Psi.from_si(pa)
    };
    let (z_r, years, growth) = (
        si(set, choice_str(defaults, "pavement-reliability-z-r")?)?,
        si(esal_set, choice_str(defaults, "pavement-design-period-years")?)? / Unit::Year.to_si(1.0),
        get("pavement-design-growth-factor")?,
    );
    let id = "pavement-design-load";
    match choice_str(defaults, id)? {
        "founding-esals" => {}
        other => return Err(format!("{id} is {other}; the game designs a street only for founding-esals")),
    }
    if z_r != 0.0 {
        return Err(format!("pavement-reliability-z-r is {z_r}; the pack's S0 is a range, so only the mean (0) runs"));
    }
    if !(mr_psi > 0.0 && terminal > 0.0 && terminal < eq.psi_initial_ref && years > 0.0 && growth > 0.0) {
        return Err(format!(
            "a street needs a positive modulus ({mr_psi}), design period ({years}) and growth factor ({growth}), and wears out \
             below {} ({terminal})",
            eq.psi_initial_ref
        ));
    }
    let design = Design { equation: eq, mr_psi, reliability: 0.0, initial: eq.psi_initial_ref, terminal, years, growth };
    Ok((set.id.clone(), design))
}

/// How the game's streets are improved, with the HERS set's id and the period in years: FHWA
/// HERS's rule at the deficiency and reconstruction levels of the functional class the gameplay
/// default `pavement-hers-functional-class` names, for every street not classed an arterial
/// (see [`game_arterial_improvement`]), with a high-type flexible pavement's gains, checked
/// every `pavement-improvement-period-years`. The levels and gains are the pack's; the class and
/// the period are the engine's.
pub fn game_improvement(pack: &Pack, defaults: &ChoicesFile) -> Result<(String, Improvement, f64), String> {
    let set = hers_set(pack)?;
    let rule = hers_rule(set, choice_str(defaults, "pavement-hers-functional-class")?)?;
    let id = "pavement-improvement-period-years";
    let period = defaults.get(id).and_then(|c| c.as_f64()).ok_or_else(|| format!("gameplay-defaults.toml has no {id}"))?;
    if period <= 0.0 {
        return Err(format!("{id} must be positive: {period}"));
    }
    Ok((set.id.clone(), rule, period))
}

/// The class the game's busiest streets take, the HERS rule at its levels, and the share of
/// streets that take it: the gameplay defaults `pavement-arterial-class` and
/// `pavement-arterial-share`. The levels are the pack's; the class and the share are the
/// engine's.
pub fn game_arterial_improvement(pack: &Pack, defaults: &ChoicesFile) -> Result<(String, Improvement, f64), String> {
    let class = choice_str(defaults, "pavement-arterial-class")?;
    let rule = hers_rule(hers_set(pack)?, class)?;
    let id = "pavement-arterial-share";
    let share = defaults.get(id).and_then(|c| c.as_f64()).ok_or_else(|| format!("gameplay-defaults.toml has no {id}"))?;
    if !(0.0..=1.0).contains(&share) {
        return Err(format!("{id} must be a share from 0 to 1: {share}"));
    }
    Ok((class.to_string(), rule, share))
}

/// HERS-ST's flexible thicknesses after improvement by forecast design-life ESALs (Table 4-9),
/// with Eq. 4.1's coefficients, by which the rule raises a street's structural number at every
/// resurfacing or reconstruction: SN := max(SN, NEWSNC1 + NEWSNC2 · D_f). The coefficients are
/// the pack's HERS set's; the thicknesses are the set's `df_flexible_*_esal` parameters, in
/// inches, where the pack carries them, and until it does, the pinned pack predating the
/// schema's inch, the gameplay defaults [`HERS_THICKNESS_BANDS`] names, each its node's own
/// figure at verified read around the pack. Whether Table 4-9's thickness is the overlay alone
/// or the pavement after improvement the node holds open; Eq. 4.1 takes the one figure either
/// way. Read by the street redesign probe and nothing in play: the game's improvements leave the
/// structural number as it was ([`game_improvement`]).
#[derive(Debug, Clone, PartialEq)]
pub struct HersThickness {
    pub newsnc1: f64,
    /// NEWSNC2 per metre of thickness, as the pack's per-inch value converts to SI.
    pub newsnc2_per_m: f64,
    /// Each band's most forecast ESALs, the last unbounded, and the thickness it takes, m.
    pub bands: Vec<(f64, f64)>,
}

impl HersThickness {
    /// Table 4-9's thickness, m, for a street forecast to carry `esals` over its design life.
    pub fn thickness(&self, esals: f64) -> f64 {
        self.bands.iter().find(|(most, _)| esals <= *most).or(self.bands.last()).map_or(0.0, |b| b.1)
    }

    /// The structural number Eq. 4.1 raises a street forecast to carry `esals` to at an improvement.
    pub fn sn_floor(&self, esals: f64) -> f64 {
        self.newsnc1 + self.newsnc2_per_m * self.thickness(esals)
    }
}

/// Table 4-9's six bands: the gameplay default holding each thickness in inches until the pack
/// does, the name the pack gives its node's parameter when it does, as civic-infrastructure's
/// generator names `parameter/hers-pavement-improvement-df-flexible-<band>-esal.yml`, and the
/// most design-life ESALs of the band, the last unbounded.
pub const HERS_THICKNESS_BANDS: [(&str, &str, f64); 6] = [
    ("pavement-hers-thickness-to-50000-esal", "df_flexible_50000_esal", 50_000.0),
    ("pavement-hers-thickness-to-150000-esal", "df_flexible_150000_esal", 150_000.0),
    ("pavement-hers-thickness-to-500000-esal", "df_flexible_500000_esal", 500_000.0),
    ("pavement-hers-thickness-to-2000000-esal", "df_flexible_2000000_esal", 2_000_000.0),
    ("pavement-hers-thickness-to-7000000-esal", "df_flexible_7000000_esal", 7_000_000.0),
    ("pavement-hers-thickness-over-7000000-esal", "df_flexible_over_7000000_esal", f64::INFINITY),
];

/// HERS's thickening at an improvement, with the HERS set's id: Eq. 4.1's NEWSNC1 and NEWSNC2
/// from the pack's set, and Table 4-9's thicknesses from the set's `df_flexible_*_esal`
/// parameters where it carries them, in inches, the whole table or none of it, else from
/// [`HERS_THICKNESS_BANDS`]'s defaults, each in inches. Both at once is refused: the day the set
/// carries a thickness, its default is deleted and the pack's read.
pub fn game_hers_thickness(pack: &Pack, defaults: &ChoicesFile) -> Result<(String, HersThickness), String> {
    let set = hers_set(pack)?;
    let carried: Vec<&str> = HERS_THICKNESS_BANDS.iter().map(|(_, name, _)| *name).filter(|n| set.get(n).is_some()).collect();
    let standing: Vec<&str> = HERS_THICKNESS_BANDS.iter().map(|(id, _, _)| *id).filter(|id| defaults.get(id).is_some()).collect();
    let positive = |what: &str, m: f64| -> Result<f64, String> {
        if m <= 0.0 {
            return Err(format!("{what} must be a positive thickness: {m}"));
        }
        Ok(m)
    };
    let bands = if carried.is_empty() {
        HERS_THICKNESS_BANDS
            .iter()
            .map(|(id, _, most)| {
                let c = defaults.get(id).ok_or_else(|| format!("gameplay-defaults.toml has no {id}"))?;
                let (v, unit) = c.as_f64().zip(c.unit).ok_or_else(|| format!("{id} must give a number and its unit"))?;
                if unit != Unit::Inch {
                    return Err(format!("{id} is in {}; Table 4-9 states its thicknesses in in", unit.symbol()));
                }
                Ok((*most, positive(id, unit.to_si(v))?))
            })
            .collect::<Result<Vec<_>, String>>()?
    } else {
        if !standing.is_empty() {
            return Err(format!(
                "the HERS set carries thicknesses {carried:?}; delete pavement-hers-thickness-* ({standing:?}) from gameplay-defaults.toml and read them from it"
            ));
        }
        let missing: Vec<&str> = HERS_THICKNESS_BANDS.iter().map(|(_, name, _)| *name).filter(|n| set.get(n).is_none()).collect();
        if !missing.is_empty() {
            return Err(format!("the HERS set carries thicknesses {carried:?} and not {missing:?}; Table 4-9 is read whole"));
        }
        HERS_THICKNESS_BANDS
            .iter()
            .map(|(_, name, most)| {
                let p = set.get(name).ok_or_else(|| format!("parameter set {} has no {name}", set.id))?;
                if p.unit != Unit::Inch {
                    return Err(format!("{}/{name} is in {}; Table 4-9 states its thicknesses in in", set.id, p.unit.symbol()));
                }
                Ok((*most, positive(&format!("{}/{name}", set.id), si(set, name)?)?))
            })
            .collect::<Result<Vec<_>, String>>()?
    };
    if bands.windows(2).any(|w| w[0].1 > w[1].1) {
        return Err("the HERS thicknesses must not thin as the design-life ESALs grow".into());
    }
    let rule = HersThickness { newsnc1: si(set, "newsnc1")?, newsnc2_per_m: si(set, "newsnc2")?, bands };
    Ok((set.id.clone(), rule))
}

/// Who makes the game's trips when its work mode choice splits them. The household income, the
/// vehicles a worker, drive alone's cost outside the CBDs a mile and a trip, the minutes out of
/// the vehicle driving alone and in either shared ride, the minutes each shared ride adds, and
/// the bike's speed over a trip's whole time are Model 26W's estimation sample's, from the pack,
/// typical of the data its coefficients were fitted to; that the game's workers share them is
/// the engine's reading. The income, vehicles and costs are read in their 1990 units alone
/// (`sample_income` in 1000 USD1990, `sample_vehicles_per_worker` in veh/worker,
/// `sample_da_cost_per_mile` in cents1990/mi, `sample_da_cost_per_trip` in cents1990/trip), since
/// Model 26W's coefficients are in 1990 money; until travel-demand's pack carried them, from
/// b4522b05, they were gameplay defaults (`macro-traveller-income`,
/// `macro-traveller-vehicles-per-worker`, `macro-car-cost-per-km`, `macro-car-cost-per-trip`),
/// and each is refused while it stands beside the pack's. The rest are gameplay defaults, as no
/// corpus exports the city's work zones: whether the work zone is a CBD (`macro-work-zone-cbd`)
/// and the employment density of a work zone beyond the city's blocks
/// (`macro-work-zone-employment-density`, the estimation data's median, which travel-demand's
/// node gives in the variable's unit, employees per acre of a work zone's commercial and
/// industrial land, and which is read in that unit and no other; the game's own blocks take
/// their own, by [`game_work_floor`]); with
/// shared rides of three or more at `occupancy_3plus` and walking at `walk_speed`, m/s.
pub fn game_traveller(pack: &Pack, defaults: &ChoicesFile, occupancy_3plus: f64, walk_speed: f64) -> Result<Traveller, String> {
    let number = |id: &str| -> Result<f64, String> {
        let n = defaults.get(id).and_then(|c| c.as_f64()).ok_or_else(|| format!("gameplay-defaults.toml has no {id}"))?;
        if n < 0.0 {
            return Err(format!("{id} is {n}; it cannot be negative"));
        }
        Ok(n)
    };
    let cbd_id = "macro-work-zone-cbd";
    let cbd = defaults.get(cbd_id).and_then(|c| c.value.as_bool()).ok_or_else(|| format!("gameplay-defaults.toml has no {cbd_id}"))?;
    let sample = estimation_sample(pack)?;
    let bike = si(sample, "sample_bike_speed")?;
    if bike <= 0.0 {
        return Err(format!("{MTC_1990_SAMPLE_SET}/sample_bike_speed is {bike}; a bike must move"));
    }
    // The sample's `name` in `unit`, in SI, when the set carries it, else the gameplay default
    // `id` carried to SI by `default_si`. Both at once is refused: the day the pack exports a
    // value, the default is deleted and the pack's read.
    let sample_or = |name: &str, unit: Unit, id: &str, default_si: fn(f64) -> f64| -> Result<f64, String> {
        let Some(p) = sample.get(name) else { return Ok(default_si(number(id)?)) };
        if defaults.get(id).is_some() {
            return Err(format!("the pack's set {} now carries {name}; delete gameplay default {id} and read the pack's", sample.id));
        }
        if p.unit != unit {
            return Err(format!(
                "{}/{name} is in {}; Model 26W's money is 1990's, so the game reads it only in {}",
                sample.id,
                p.unit.symbol(),
                unit.symbol()
            ));
        }
        si(sample, name)
    };
    Ok(Traveller {
        income: sample_or("sample_income", Unit::ThousandUsd1990, "macro-traveller-income", |v| v)?,
        vehicles_per_worker: sample_or("sample_vehicles_per_worker", Unit::VehiclePerWorker, "macro-traveller-vehicles-per-worker", |v| v)?,
        cbd,
        employment_density: {
            let id = "macro-work-zone-employment-density";
            let c = defaults.get(id).ok_or_else(|| format!("gameplay-defaults.toml has no {id}"))?;
            match c.unit {
                Some(u @ Unit::EmployeePerCommercialAcre) => u.to_si(number(id)?),
                Some(u) => {
                    return Err(format!(
                        "{id} is in {}; Model 26W's density is read only in employees/commercial-industrial acre",
                        u.symbol()
                    ))
                }
                None => return Err(format!("{id} must give its unit, employees/commercial-industrial acre")),
            }
        },
        car_cost: sample_or("sample_da_cost_per_mile", Unit::Cents1990PerMile, "macro-car-cost-per-km", |v| v / 1000.0)?,
        car_cost_per_trip: sample_or("sample_da_cost_per_trip", Unit::Cents1990PerTrip, "macro-car-cost-per-trip", |v| v)?,
        out_of_vehicle: [si(sample, "sample_da_ovt")?, si(sample, "sample_sr_ovt")?, si(sample, "sample_sr_ovt")?],
        shared_ride_extra: [si(sample, "sample_sr2_extra_ivt")?, si(sample, "sample_sr3_extra_ivt")?],
        occupancy_3plus,
        bike_speed: bike,
        walk_speed,
    })
}

/// How a block's floor for work counts its workers, for the employment density each of the
/// city's blocks hands Model 26W as its work zone's. Each is per m² of floor, or per worker per
/// m² of land for `most`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WorkFloor {
    /// Workers a m² of gross floor area.
    pub per_floor_area: f64,
    /// Workers a m² of gross leasable area.
    pub per_leasable_area: f64,
    /// The most employees a m² of a work zone's land the model is handed, the estimation data's
    /// maximum.
    pub most: f64,
}

/// The game's [`WorkFloor`], by three gameplay defaults, each read in its own unit and no other:
/// `macro-office-workers-per-floor-area`, ITE 710's employees per 1,000 sq ft of gross floor
/// area, which land-use-activity's office node holds and its pack does not export, in
/// `1/(1000 ft^2 GFA)`; `macro-retail-workers-per-leasable-area`, in `1/(1000 ft^2 GLA)`, for
/// which no corpus the engine reads gives a figure; and `macro-work-zone-employment-density-most`,
/// the estimation data's maximum density that travel-demand's nodes give, in
/// `employees/commercial-industrial acre`.
pub fn game_work_floor(defaults: &ChoicesFile) -> Result<WorkFloor, String> {
    let read = |id: &str, want: Unit| -> Result<f64, String> {
        let c = defaults.get(id).ok_or_else(|| format!("gameplay-defaults.toml has no {id}"))?;
        let v = c.as_f64().ok_or_else(|| format!("{id} must be a number"))?;
        match c.unit {
            Some(u) if u == want => {}
            Some(u) => return Err(format!("{id} is in {}; it is read only in {}", u.symbol(), want.symbol())),
            None => return Err(format!("{id} must give its unit, {}", want.symbol())),
        }
        if !(v > 0.0 && v.is_finite()) {
            return Err(format!("{id} is {v}; it must be above zero"));
        }
        Ok(want.to_si(v))
    };
    Ok(WorkFloor {
        per_floor_area: read("macro-office-workers-per-floor-area", Unit::PerThousandSquareFeetGfa)?,
        per_leasable_area: read("macro-retail-workers-per-leasable-area", Unit::PerThousandSquareFeetGla)?,
        most: read("macro-work-zone-employment-density-most", Unit::EmployeePerCommercialAcre)?,
    })
}

/// The car time the game's mode choice reads, by the gameplay default
/// `macro-mode-split-car-time`: each trip's quickest route at the flows the gravity model's
/// feedback settled the split trips on, and beyond a gate the site's distance at meso's free
/// speed. Only `settled-congested` runs.
pub fn game_mode_split_car_time(defaults: &ChoicesFile) -> Result<(), String> {
    let id = "macro-mode-split-car-time";
    match choice_str(defaults, id)? {
        "settled-congested" => Ok(()),
        other => Err(format!("{id} is {other}; the game reads only settled-congested car times")),
    }
}

fn choice_str<'a>(defaults: &'a ChoicesFile, id: &str) -> Result<&'a str, String> {
    defaults.get(id).and_then(|c| c.as_str()).ok_or_else(|| format!("gameplay-defaults.toml has no {id}"))
}

/// The HERS rule's one parameter set.
fn hers_set(pack: &Pack) -> Result<&ParameterSet, String> {
    let model = pack.models.iter().find(|m| m.node == HERS_IMPROVEMENT_NODE).ok_or("pack has no HERS pavement improvement rule")?;
    let [set] = model.parameter_sets.as_slice() else {
        return Err(format!("the HERS rule has {} sets; the game reads one", model.parameter_sets.len()));
    };
    Ok(set)
}

/// The HERS rule at `class`'s urban levels, with a high-type flexible pavement's gains.
fn hers_rule(set: &ParameterSet, class: &str) -> Result<Improvement, String> {
    let rule = Improvement {
        deficiency: si(set, &format!("dl_{class}"))?,
        reconstruction: si(set, &format!("rl_{class}"))?,
        resurface_gain: si(set, "psrinc_high_flexible")?,
        resurfaced_max: si(set, "psrrmx_high_flexible")?,
        reconstructed: si(set, "psrrec_high_flexible")?,
    };
    if !(rule.reconstruction < rule.deficiency && rule.deficiency < rule.resurfaced_max && rule.resurface_gain > 0.0) {
        return Err(format!(
            "the HERS rule for {class} needs reconstruction below deficiency below the resurfaced cap, and a gain: {rule:?}"
        ));
    }
    Ok(rule)
}

/// The part of HERS-ST's lifecycle-cost nodes' names that gives the cost class each urban
/// functional class of the HERS rule falls in, as the cost lines' labels group them.
const HERS_COST_CLASSES: [(&str, &str); 5] = [
    ("urban_interstate", "urban-interstate-freeway"),
    ("urban_other_freeway_expressway", "urban-interstate-freeway"),
    ("urban_other_principal_arterial", "urban-other-principal-arterial"),
    ("urban_minor_arterial", "urban-minor-arterial-collector"),
    ("urban_collector", "urban-minor-arterial-collector"),
];

/// What resurfacing and reconstructing a lane-metre of a street of the HERS functional class
/// `class` costs, with the price year: HERS-ST's national averages from civic-infrastructure's
/// pack for the class's cost class, at the urban area size the gameplay default
/// `street-cost-urban-area-size` names, each with its cost's node. In dollars of the price year,
/// never another's, as the engine holds no price index. The costs are the pack's; the size is
/// the engine's.
pub fn game_street_costs(pack: &Pack, defaults: &ChoicesFile, class: &str) -> Result<(u16, [Picked; 2]), String> {
    let id = "street-cost-urban-area-size";
    let size = choice_str(defaults, id)?;
    let (_, line) =
        HERS_COST_CLASSES.iter().find(|(c, _)| *c == class).ok_or_else(|| format!("no HERS cost class for functional class {class}"))?;
    let read = |work: &str| -> Result<(u16, Picked), String> {
        let prefix = format!("lifecycle-cost/us-hers-{line}-{work}-cost-");
        let found: Vec<_> = pack.costs.iter().filter(|c| c.node.starts_with(&prefix)).collect();
        let [cost] = found[..] else {
            return Err(format!("the pack has {} costs at {prefix}*; the game reads one", found.len()));
        };
        if cost.unit.per != Per::LaneMile {
            return Err(format!("{} is in {}; the game prices a lane-mile", cost.node, cost.unit));
        }
        let v = cost.get(size).ok_or_else(|| format!("{} has no value for {id} {size:?}", cost.node))?;
        Ok((cost.unit.year, (cost.node.clone(), cost.unit.to_si(v))))
    };
    let ((year, resurface), (rebuilt, reconstruct)) = (read("resurfacing")?, read("reconstruction")?);
    if rebuilt != year {
        return Err(format!("{class}'s resurfacing is in {year} dollars and its reconstruction in {rebuilt}'s"));
    }
    Ok((year, [resurface, reconstruct]))
}

/// What building a street where there was none costs a metre of street, with the price year and
/// the cost's node: the lifecycle cost the gameplay default `street-build-cost` names, a price
/// a mile of new construction. In dollars of the price year, never another's. The cost is the
/// pack's; which cross-section prices the game's streets is the engine's, and the line is refused
/// the day it carries a component other than capital.
pub fn game_street_build_cost(pack: &Pack, defaults: &ChoicesFile) -> Result<(u16, Picked), String> {
    let id = "street-build-cost";
    let node = choice_str(defaults, id)?;
    let cost = pack.costs.iter().find(|c| c.node == node).ok_or_else(|| format!("the pack has no cost {node}"))?;
    require_component(cost, id, pack::CostComponent::Capital)?;
    if cost.unit.per != Per::Mile {
        return Err(format!("{node} is in {}; the game prices a length of street", cost.unit));
    }
    let v = cost.value.ok_or_else(|| format!("{node} has no single value"))?;
    Ok((cost.unit.year, (node.to_string(), cost.unit.to_si(v))))
}

/// How the game's water mains break as they age, with the Shamir and Howard set's id: the
/// break rate a kilometre a year when a main is laid (`water-main-initial-break-rate`), each
/// main's own growth coefficient a drawn uniformly (`water-main-break-coefficient-draw`) over the
/// observed range for a in the set `water-main-break-set` names, and how many years old the
/// mains are when the city is founded (`water-main-age-at-founding`). The range is the pack's;
/// the set, the starting rate, the draw and the age are the engine's. The rate is returned a kilometre a year, the range a year and
/// the age in years.
pub fn game_water_mains(pack: &Pack, defaults: &ChoicesFile) -> Result<(String, f64, (f64, f64), f64), String> {
    let model = pack.models.iter().find(|m| m.node == SHAMIR_HOWARD_NODE).ok_or("pack has no Shamir and Howard break model")?;
    let name = choice_str(defaults, "water-main-break-set")?;
    let set = model.parameter_set(name).ok_or_else(|| format!("the Shamir and Howard model has no parameter set {name}"))?;
    let p = set.get("a").ok_or_else(|| format!("parameter set {} has no a", set.id))?;
    let range = match &p.distribution {
        Some(d) if d.kind == DistributionKind::ObservedRange => d.min.zip(d.max),
        _ => None,
    };
    let (lo, hi) = range.ok_or_else(|| format!("{}/a must be an observed range with a min and a max", set.id))?;
    if p.unit != Unit::PerYear || !(0.0 < lo && lo <= hi) {
        return Err(format!("{}/a must be a positive range a year: {lo} to {hi} {}", set.id, p.unit.symbol()));
    }
    let id = "water-main-initial-break-rate";
    let c = defaults.get(id).ok_or_else(|| format!("gameplay-defaults.toml has no {id}"))?;
    let initial = match (c.as_f64(), c.unit) {
        (Some(v), Some(Unit::PerKilometreYear)) if v > 0.0 => v,
        _ => return Err(format!("{id} must be a positive rate in 1/(km*yr)")),
    };
    let id = "water-main-break-coefficient-draw";
    match choice_str(defaults, id)? {
        "uniform" => {}
        other => return Err(format!("{id} is {other}; the game draws a main's a only uniformly")),
    }
    let id = "water-main-age-at-founding";
    let age = defaults.get(id).and_then(|c| c.as_f64()).ok_or_else(|| format!("gameplay-defaults.toml has no {id}"))?;
    if age < 0.0 {
        return Err(format!("{id} must not be negative: {age}"));
    }
    Ok((set.id.clone(), initial, (lo, hi), age))
}

/// The fits of Shamir and Howard's model that civic-infrastructure holds and its pack leaves out,
/// read around the pack as comparators for the mains the game lays ([`game_water_mains`]): Kleiner,
/// McDonald and Rajani 2003's initial breakage rate N0 and ageing coefficient for Ottawa's cast
/// iron laid 1961–71, fitted from 1972, and its ductile iron laid 1972–77, fitted from 1976, each
/// a rate a kilometre a year with a coefficient a year, and the rate at age zero Kleiner and
/// Rajani 2004 assume for an illustration (gameplay defaults `water-main-n0-cast-iron-1961-71`,
/// `water-main-a-cast-iron-1961-71`, `water-main-n0-ductile-iron-1972-77`,
/// `water-main-a-ductile-iron-1972-77` and `water-main-n0-at-age-zero`, read around the pack from
/// [`SHAMIR_HOWARD_N_T0_NODE`] and [`SHAMIR_HOWARD_A_NODE`]), and the weakest of their tiers. Read
/// by nothing in play. Each default is refused the day a set of the model carries its figure from
/// its node, when the probe reads the set.
#[derive(Debug, Clone, PartialEq)]
pub struct MainBreakFits {
    /// N0 a kilometre a year and a a year for the cast iron of 1961–71.
    pub cast_iron: (f64, f64),
    /// N0 a kilometre a year and a a year for the ductile iron of 1972–77.
    pub ductile_iron: (f64, f64),
    /// The rate a kilometre a year assumed at age zero.
    pub age_zero: f64,
    pub tier: Tier,
}

/// Reads [`MainBreakFits`] from `defaults` and civic-infrastructure's pack.
pub fn game_main_break_fits(civic: &Pack, defaults: &ChoicesFile) -> Result<MainBreakFits, String> {
    let model = civic.models.iter().find(|m| m.node == SHAMIR_HOWARD_NODE).ok_or("pack has no Shamir and Howard break model")?;
    let mut tier = Tier::Verified;
    let mut read = |id: &str, node: &str, unit: Unit, as_: &str| -> Result<f64, String> {
        let (c, t) = read_around(civic, defaults, id, node, unit, as_)?;
        let v = c.as_f64().filter(|v| *v > 0.0).ok_or_else(|| format!("{id} must be above nothing"))?;
        refuse_carried_parameter(model, id, node, v, unit)?;
        tier = tier.max(t);
        Ok(v)
    };
    let (n0, a) = (Unit::PerKilometreYear, Unit::PerYear);
    let cast_iron = (
        read("water-main-n0-cast-iron-1961-71", SHAMIR_HOWARD_N_T0_NODE, n0, "breaks a kilometre a year")?,
        read("water-main-a-cast-iron-1961-71", SHAMIR_HOWARD_A_NODE, a, "1/yr")?,
    );
    let ductile_iron = (
        read("water-main-n0-ductile-iron-1972-77", SHAMIR_HOWARD_N_T0_NODE, n0, "breaks a kilometre a year")?,
        read("water-main-a-ductile-iron-1972-77", SHAMIR_HOWARD_A_NODE, a, "1/yr")?,
    );
    let age_zero = read("water-main-n0-at-age-zero", SHAMIR_HOWARD_N_T0_NODE, n0, "breaks a kilometre a year")?;
    Ok(MainBreakFits { cast_iron, ductile_iron, age_zero, tier })
}

/// Refuses gameplay default `id`, read around `model` from `node`, if a set of the model carries a
/// parameter read from that node with the default's `value` in its `unit`: the pack then carries
/// the figure the default stood in for, so the default is deleted and the set read.
fn refuse_carried_parameter(model: &pack::model::Model, id: &str, node: &str, value: f64, unit: Unit) -> Result<(), String> {
    for set in &model.parameter_sets {
        for p in &set.parameters {
            if p.source.node == node && p.unit == unit && p.value.is_some_and(|v| (v - value).abs() <= 1e-12) {
                return Err(format!(
                    "the pack's set {} now carries {} from {node}, {value} {}; delete gameplay default {id} and read the set",
                    set.id,
                    p.name,
                    unit.symbol()
                ));
            }
        }
    }
    Ok(())
}

/// Refuses `cost` the day it carries a component other than `prices`: a cost line the game
/// names by node for one part of the life cycle must price that part once the pack says which
/// part it prices. Until the corpus exports the component, the line's scope is all that says.
fn require_component(cost: &pack::Cost, id: &str, prices: pack::CostComponent) -> Result<(), String> {
    match cost.component {
        Some(c) if c != prices => {
            Err(format!("{} is a {c} line; the game prices {prices} — name a {prices} line for gameplay default {id}", cost.node))
        }
        _ => Ok(()),
    }
}

/// How the game renews its water mains, with the cost's price year: a main is replaced when its
/// breaks a kilometre a year reach the gameplay default `water-main-replacement-break-rate`,
/// which must lie above the rate `initial` a main is laid at, at the cost a metre of main that
/// civic-infrastructure's lifecycle cost `water-main-replacement-cost` gives for the key
/// `water-main-replacement-cost-key`, with the cost's node. In dollars of the price year, never
/// another's. The cost is the pack's; the level, the line and the key are the engine's, and the
/// line is refused the day it carries a component other than renewal.
pub fn game_main_renewal(pack: &Pack, defaults: &ChoicesFile, initial: f64) -> Result<(f64, u16, Picked), String> {
    let id = "water-main-replacement-break-rate";
    let c = defaults.get(id).ok_or_else(|| format!("gameplay-defaults.toml has no {id}"))?;
    let rate = match (c.as_f64(), c.unit) {
        (Some(v), Some(Unit::PerKilometreYear)) if v > initial => v,
        _ => return Err(format!("{id} must be a rate in 1/(km*yr) above the {initial} a main is laid at")),
    };
    let id = "water-main-replacement-cost";
    let node = choice_str(defaults, id)?;
    let key = choice_str(defaults, "water-main-replacement-cost-key")?;
    let cost = pack.costs.iter().find(|c| c.node == node).ok_or_else(|| format!("the pack has no cost {node}"))?;
    require_component(cost, id, pack::CostComponent::Renewal)?;
    if !matches!(cost.unit.per, Per::Foot | Per::Mile) {
        return Err(format!("{node} is in {}; the game prices a length of main", cost.unit));
    }
    let v = cost.get(key).ok_or_else(|| format!("{node} has no value for {key:?}"))?;
    Ok((rate, cost.unit.year, (node.to_string(), cost.unit.to_si(v))))
}

/// What the game's water utility bills a dwelling's account a month, with the rates' year and
/// the two lines' nodes, fixed then volumetric: the pack's one fixed charge by meter size at the
/// gameplay default `water-meter-size`, and its one volumetric rate's blocks, converted to m³.
/// It also returns what an account uses a month, converted to m³, the volume rate's design point
/// `billed_water_usage` (a gameplay default, `water-use-per-account`, until the pack carried it
/// from 6024615, and refused while it stands beside it), and how many accounts a dwelling has
/// (`water-accounts-per-dwelling`). In dollars of the rates' year, never another's. The rates and
/// the use are the pack's; the meter and the accounts are the engine's.
pub fn game_water_charge(pack: &Pack, defaults: &ChoicesFile) -> Result<(u16, Tariff, [String; 2], f64, f64), String> {
    let (fixed, volume) = (the_water_rate(pack, pack::Component::Fixed)?, the_water_rate(pack, pack::Component::Volumetric)?);
    let year = fixed.unit.year.unwrap_or_default();
    if volume.unit.year != Some(year) {
        return Err(format!("{} is in {} and {} in {year}'s dollars", volume.node, volume.unit, fixed.node));
    }
    let meter = choice_str(defaults, "water-meter-size")?;
    let charge = fixed.get(meter).ok_or_else(|| format!("{} has no value for water-meter-size {meter:?}", fixed.node))?;
    let blocks = volume.blocks.as_deref().ok_or_else(|| format!("{} has no blocks; the game bills use by blocks", volume.node))?;
    let u = volume.unit;
    let blocks = blocks
        .iter()
        .map(|b| tariff::Block { from: u.quantity_to_si(b.from), to: b.to.map(|t| u.quantity_to_si(t)), rate: u.to_si(b.value) })
        .collect();
    let positive = |id: &str, unit: Unit| -> Result<f64, String> {
        let c = defaults.get(id).ok_or_else(|| format!("gameplay-defaults.toml has no {id}"))?;
        match (c.as_f64(), c.unit) {
            (Some(v), Some(x)) if x == unit && v > 0.0 => Ok(x.to_si(v)),
            _ => Err(format!("{id} must be positive in {}", unit.symbol())),
        }
    };
    let (used, _) =
        carried_quantity(volume, "billed_water_usage", &volume.node, Unit::HundredCubicFeet, defaults, "water-use-per-account")?;
    if used <= 0.0 {
        return Err(format!("{}'s billed_water_usage must be above nothing", volume.node));
    }
    let accounts = positive("water-accounts-per-dwelling", Unit::Dimensionless)?;
    Ok((year, Tariff { fixed: fixed.unit.to_si(charge), blocks }, [fixed.node.clone(), volume.node.clone()], used, accounts))
}

/// The pack's one water rate line of `component` that has a price year.
fn the_water_rate(pack: &Pack, component: pack::Component) -> Result<&pack::Revenue, String> {
    let found: Vec<_> = pack.revenues.iter().filter(|r| r.component == component && r.unit.year.is_some()).collect();
    match found[..] {
        [r] => Ok(r),
        _ => Err(format!("the pack has {} {component:?} water rates; the game reads one", found.len())),
    }
}

/// civic-infrastructure's node holding Fort Worth's 2025 residential water volume rates, whose
/// billed indoor volume the engine reads around the pack.
pub const WATER_VOLUME_RATE_NODE: &str = "revenue-rate/fort-worth-water-volume-rate-residential-2025.yml";
/// civic-infrastructure's node holding Fort Worth's 2025 water service charge by meter size,
/// whose fixed-to-variable revenue target the engine reads around the pack.
pub const WATER_SERVICE_CHARGE_NODE: &str = "revenue-rate/fort-worth-water-service-charge-fixed-2025.yml";

/// What shapes a water bill beyond the one use the game bills, as comparators from
/// civic-infrastructure's pack: what a residential account uses indoors a month, Fort Worth's
/// billed winter volume, m³ (the volume rate's design point `billed_sewer_volume`, read from
/// [`WATER_VOLUME_RATE_NODE`]); the share of water revenue the utility means to take through its
/// fixed charges, a ratio (the service charge's `fixed_revenue_target`, from
/// [`WATER_SERVICE_CHARGE_NODE`]); every meter size's service charge a month as the pack prints
/// them, dollars of the rates' year, in the pack's order; and the lower of the two points' tiers.
/// Read by nothing in play. Until the pack carried the two points, from 6024615, they were
/// gameplay defaults read around it (`water-indoor-use-per-account`, `water-fixed-revenue-share`),
/// each refused while it stands beside its point.
#[derive(Debug, Clone, PartialEq)]
pub struct WaterUseShape {
    pub indoor: f64,
    pub fixed_share: f64,
    pub meters: Vec<(String, f64)>,
    pub tier: Tier,
}

/// Reads [`WaterUseShape`] from `defaults` and civic-infrastructure's pack, refusing a pack whose
/// water rate lines are not the nodes the defaults are read around.
pub fn game_water_use_shape(civic: &Pack, defaults: &ChoicesFile) -> Result<WaterUseShape, String> {
    let (fixed, volume) = (the_water_rate(civic, pack::Component::Fixed)?, the_water_rate(civic, pack::Component::Volumetric)?);
    if volume.node != WATER_VOLUME_RATE_NODE || fixed.node != WATER_SERVICE_CHARGE_NODE {
        return Err(format!(
            "the pack's water rates are {} and {}; water-indoor-use-per-account and water-fixed-revenue-share are read around {WATER_VOLUME_RATE_NODE} and {WATER_SERVICE_CHARGE_NODE}",
            volume.node, fixed.node
        ));
    }
    let (indoor, indoor_tier) = carried_quantity(
        volume,
        "billed_sewer_volume",
        WATER_VOLUME_RATE_NODE,
        Unit::HundredCubicFeet,
        defaults,
        "water-indoor-use-per-account",
    )?;
    if indoor <= 0.0 {
        return Err(format!("{}'s billed_sewer_volume must be above nothing", volume.node));
    }
    let (fixed_share, share_tier) =
        carried_quantity(fixed, "fixed_revenue_target", WATER_SERVICE_CHARGE_NODE, Unit::Percent, defaults, "water-fixed-revenue-share")?;
    if fixed_share <= 0.0 || fixed_share >= 1.0 {
        return Err(format!("{}'s fixed_revenue_target must be a share of the revenue, above nothing and below all of it", fixed.node));
    }
    let keyed = fixed.by_key.as_deref().ok_or_else(|| format!("{} is not given by meter size", fixed.node))?;
    let meters = keyed.iter().map(|k| (k.key.clone(), fixed.unit.to_si(k.value))).collect();
    Ok(WaterUseShape { indoor, fixed_share, meters, tier: indoor_tier.max(share_tier) })
}

/// The game's property tax: civic-infrastructure's one ad-valorem rate, as a ratio, levied on
/// the value line of urban-land-markets' pack whose label `property-tax-base` names, which must be
/// per dwelling. Returns the rate, its node, the value a dwelling in dollars of its year, that
/// year and its node. The levy is in the value's year's dollars, the rate being dollars over
/// dollars.
pub fn game_property_tax(civic: &Pack, land: &Pack, defaults: &ChoicesFile) -> Result<(f64, String, f64, u16, String), String> {
    let rates: Vec<_> = civic.revenues.iter().filter(|r| r.component == pack::Component::AdValorem).collect();
    let [rate] = rates[..] else {
        return Err(format!("the pack has {} ad-valorem rates; the game levies one", rates.len()));
    };
    let r = rate.value.ok_or_else(|| format!("{} has no single value", rate.node))?;
    let (v, year, node) = dwelling_value(land, defaults, "property-tax-base")?;
    Ok((rate.unit.to_si(r), rate.node.clone(), v, year, node))
}

/// civic-infrastructure's node holding Fort Worth's fiscal 2025 property tax rate, whose split
/// into general operating and debt service the engine reads around the pack.
pub const PROPERTY_TAX_RATE_NODE: &str = "revenue-rate/fort-worth-property-tax-ad-valorem-2025.yml";
/// civic-infrastructure's node for the instrument that rate is a rate of, whose cap on the rate
/// the engine reads around the pack.
pub const PROPERTY_TAX_INSTRUMENT_NODE: &str = "revenue-instrument/fort-worth-property-tax.yml";

/// Fort Worth's property tax rate as the pack exports it, split and capped, each as dollars per
/// dollar of assessed value: the levied rate, its general operating and debt service parts (the
/// rate line's design points `general_operating` and `debt_service`, read from
/// [`PROPERTY_TAX_RATE_NODE`]) and the City Charter's cap on the whole, debt service included
/// (`charter_cap`, read from [`PROPERTY_TAX_INSTRUMENT_NODE`]), with the rate's node, the nodes
/// the split and the cap are read from and the lowest of their tiers. Comparators, read by nothing
/// in play. Until the pack carried the points, from 6024615, the split and the cap were gameplay
/// defaults read around it (`property-tax-rate-split`, `property-tax-rate-cap`).
#[derive(Debug, Clone, PartialEq)]
pub struct DebtServiceRates {
    pub levy: f64,
    pub operating: f64,
    pub debt_service: f64,
    pub cap: f64,
    pub rate_node: String,
    pub nodes: [String; 2],
    pub tier: Tier,
}

impl DebtServiceRates {
    /// Debt service's share of the levied rate.
    pub fn debt_service_share(&self) -> f64 {
        self.debt_service / self.levy
    }
}

/// Fort Worth's property tax rate split and cap, from civic-infrastructure's pack: the pack's one
/// ad-valorem rate, which must be [`PROPERTY_TAX_RATE_NODE`]'s, and three of its design points,
/// each in the rate's own unit; the split's parts must sum to the rate and the cap be at or
/// above it. Refused the day the pack carries more than one ad-valorem rate, the split then
/// being the pack's to export as lines, or while `property-tax-rate-split` or
/// `property-tax-rate-cap` stands beside the points.
pub fn game_debt_service_rates(civic: &Pack, defaults: &ChoicesFile) -> Result<DebtServiceRates, String> {
    let (rate, levy) = the_ad_valorem_rate(civic, "the split and the cap")?;
    let split = "property-tax-rate-split";
    let (operating, operating_tier) = carried_rate_part(rate, "general_operating", PROPERTY_TAX_RATE_NODE, defaults, split)?;
    let (debt_service, debt_tier) = carried_rate_part(rate, "debt_service", PROPERTY_TAX_RATE_NODE, defaults, split)?;
    if operating <= 0.0 || debt_service < 0.0 {
        return Err(format!("{}'s general_operating must be above nothing and its debt_service not below it", rate.node));
    }
    if (operating + debt_service - levy).abs() > 1e-9 {
        return Err(format!(
            "{}'s general_operating and debt_service sum to {:.4} per $100 and its rate is {:.4}",
            rate.node,
            100.0 * (operating + debt_service),
            100.0 * levy
        ));
    }
    let (cap, cap_tier) = carried_rate_part(rate, "charter_cap", PROPERTY_TAX_INSTRUMENT_NODE, defaults, "property-tax-rate-cap")?;
    if cap < levy {
        return Err(format!("{}'s charter_cap must be a rate at or above its {:.4} per $100", rate.node, 100.0 * levy));
    }
    Ok(DebtServiceRates {
        levy,
        operating,
        debt_service,
        cap,
        rate_node: rate.node.clone(),
        nodes: [PROPERTY_TAX_RATE_NODE.to_owned(), PROPERTY_TAX_INSTRUMENT_NODE.to_owned()],
        tier: operating_tier.max(debt_tier).max(cap_tier),
    })
}

/// The pack's one ad-valorem rate, which must be [`PROPERTY_TAX_RATE_NODE`]'s, with its value as
/// dollars per dollar of assessed value; refused the day the pack carries more than one, `what`
/// then being the pack's to export as lines.
fn the_ad_valorem_rate<'a>(civic: &'a Pack, what: &str) -> Result<(&'a pack::Revenue, f64), String> {
    let rates: Vec<_> = civic.revenues.iter().filter(|r| r.component == pack::Component::AdValorem).collect();
    let [rate] = rates[..] else {
        return Err(format!("the pack has {} ad-valorem rates; read {what} from them", rates.len()));
    };
    if rate.node != PROPERTY_TAX_RATE_NODE {
        return Err(format!("the pack's ad-valorem rate is {}'s, not {PROPERTY_TAX_RATE_NODE}'s, which {what} is read from", rate.node));
    }
    let levy = rate.unit.to_si(rate.value.ok_or_else(|| format!("{} has no single value", rate.node))?);
    Ok((rate, levy))
}

/// Gameplay default `id` as a value read around `pack` from `node`: a gap of kind unexported on
/// that node, quoting its span with its tier, in `unit`, described as `as_`; the choice and its
/// tier. Refused the day a rate line of the pack carries a design point read from that node,
/// since the figure then reaches the engine through the pack and the default is deleted, as
/// [`refuse_carried_points`] says.
fn read_around<'a>(
    pack: &Pack,
    defaults: &'a ChoicesFile,
    id: &str,
    node: &str,
    unit: Unit,
    as_: &str,
) -> Result<(&'a pack::defaults::Choice, Tier), String> {
    read_around_where(pack, defaults, id, node, unit, as_, |_| true)
}

/// [`read_around`], refused only by the design points from `node` that `stands_for` picks: for a
/// default the node's other points do not carry.
fn read_around_where<'a>(
    pack: &Pack,
    defaults: &'a ChoicesFile,
    id: &str,
    node: &str,
    unit: Unit,
    as_: &str,
    stands_for: impl Fn(&pack::model::DesignPoint) -> bool,
) -> Result<(&'a pack::defaults::Choice, Tier), String> {
    let c = defaults.get(id).ok_or_else(|| format!("gameplay-defaults.toml has no {id}"))?;
    if c.gap_kind != pack::defaults::GapKind::Unexported || c.omitted_node.as_deref() != Some(node) {
        return Err(format!("{id} must be a gap of kind Unexported on {node}"));
    }
    let (Some(_), Some(tier)) = (&c.span, c.tier) else {
        return Err(format!("{id} must quote the span it is read from, with its tier"));
    };
    if c.unit != Some(unit) {
        return Err(format!("{id} must be in {as_}"));
    }
    refuse_carried_points(pack, id, node, stands_for)?;
    Ok((c, tier))
}

/// Refuses gameplay default `id`, read around `pack` from `node`, if any rate line of the pack
/// carries a design point whose source is that node and that `stands_for` picks: the pack then
/// carries the figures the default stood in for, so the default is deleted and a reader written
/// against the points' keys. Names the keys carried.
fn refuse_carried_points(pack: &Pack, id: &str, node: &str, stands_for: impl Fn(&pack::model::DesignPoint) -> bool) -> Result<(), String> {
    let carried: Vec<&str> = pack
        .revenues
        .iter()
        .flat_map(|r| r.design_points.iter().flatten())
        .filter(|p| p.source.node == node && stands_for(p))
        .map(|p| p.key.as_str())
        .collect();
    if carried.is_empty() {
        return Ok(());
    }
    Err(format!(
        "the pack carries design points read from {node}, {carried:?}; delete {id} from gameplay-defaults.toml and read it from them"
    ))
}

/// Design point `key` of rate line `line`, read from `node`, in SI with its tier, if its unit is
/// one `fits` accepts, `as_` naming what it must be. Refused while gameplay default `id`, which
/// stood in for the point until the pack carried it, still stands beside it.
fn carried_point(
    line: &pack::Revenue,
    key: &str,
    node: &str,
    fits: impl Fn(pack::PointUnit) -> bool,
    as_: &str,
    defaults: &ChoicesFile,
    id: &str,
) -> Result<(f64, Tier), String> {
    let p = line.point(key).ok_or_else(|| format!("{} carries no design point {key}; the engine reads it from there", line.node))?;
    if p.source.node != node {
        return Err(format!("{}'s {key} is read from {}; the engine reads it from {node}", line.node, p.source.node));
    }
    if defaults.get(id).is_some() {
        return Err(format!(
            "{} carries {key}, read from {node}; delete {id} from gameplay-defaults.toml and read it from the pack",
            line.node
        ));
    }
    if !fits(p.unit) {
        return Err(format!("{}'s {key} is in {}; the engine reads it in {as_}", line.node, p.unit));
    }
    Ok((p.unit.to_si(p.value), p.tier))
}

/// [`carried_point`] for a point in the listed `unit`.
fn carried_quantity(
    line: &pack::Revenue,
    key: &str,
    node: &str,
    unit: Unit,
    defaults: &ChoicesFile,
    id: &str,
) -> Result<(f64, Tier), String> {
    carried_point(line, key, node, |u| u == pack::PointUnit::Quantity(unit), unit.symbol(), defaults, id)
}

/// [`carried_point`] for a part of, portion of or cap on `line`'s rate, in the rate's own unit,
/// dollars per dollar of assessed value.
fn carried_rate_part(line: &pack::Revenue, key: &str, node: &str, defaults: &ChoicesFile, id: &str) -> Result<(f64, Tier), String> {
    let per = line.unit.per;
    carried_point(line, key, node, |u| matches!(u, pack::PointUnit::Rate(r) if r.per == per), "the rate's unit", defaults, id)
}

/// Fort Worth's pay-as-you-go portion of its property tax rate and the most that portion could
/// put on a lane-mile of street, as comparators for what the city's budget spends on its streets
/// beside its levy: the levied rate as civic-infrastructure's pack exports it and the PAYGo
/// portion dedicated to street maintenance and other capital needs (the rate line's design point
/// `paygo`, read from [`PROPERTY_TAX_RATE_NODE`], a gameplay default, `street-paygo-rate`, until
/// the pack carried it from 6024615), each as dollars per dollar of assessed value; what the
/// portion could spend on a lane-mile a year at most, dollars, reached only if all of it went to
/// streets (gameplay default `street-paygo-per-lane-mile`, read around the pack from the same
/// node: the pack carries the lane-miles it is spread over, `lane_miles_maintained`, but not the
/// taxable value it is reckoned on, nor the ceiling); the node and the lower of the portion's and
/// the ceiling's tiers. Read by nothing in play, and refused the day the pack carries more than
/// one ad-valorem rate or the ceiling as a point in money a lane-mile.
#[derive(Debug, Clone, PartialEq)]
pub struct StreetRevenueRates {
    pub levy: f64,
    pub paygo: f64,
    pub per_lane_mile: f64,
    pub node: String,
    pub tier: Tier,
}

impl StreetRevenueRates {
    /// The PAYGo portion's share of the levied rate.
    pub fn paygo_share(&self) -> f64 {
        self.paygo / self.levy
    }

    /// The ceiling a lane-metre a year, dollars.
    pub fn per_lane_metre(&self) -> f64 {
        self.per_lane_mile / Unit::Mile.to_si(1.0)
    }
}

/// Fort Worth's PAYGo portion, its ceiling a lane-mile and the lane-miles, from
/// civic-infrastructure's pack: the pack's one ad-valorem rate, which must be
/// [`PROPERTY_TAX_RATE_NODE`]'s, its `paygo` point, in the rate's unit and below the rate, and
/// the ceiling's gameplay default, a
/// gap of kind unexported on that node with its span and tier, in thousands of dollars and above
/// nothing. Refused the day the pack carries more than one ad-valorem rate, the portion then
/// being the pack's to export as a line, or while `street-paygo-rate` stands beside its point.
pub fn game_street_revenue(civic: &Pack, defaults: &ChoicesFile) -> Result<StreetRevenueRates, String> {
    let (rate, levy) = the_ad_valorem_rate(civic, "the portion and its ceiling")?;
    let (paygo, paygo_tier) = carried_rate_part(rate, "paygo", PROPERTY_TAX_RATE_NODE, defaults, "street-paygo-rate")?;
    if paygo <= 0.0 || paygo >= levy {
        return Err(format!("{}'s paygo must be a portion of its {:.4} per $100, above nothing", rate.node, 100.0 * levy));
    }
    let (ceiling, ceiling_tier) = read_around_where(
        civic,
        defaults,
        "street-paygo-per-lane-mile",
        PROPERTY_TAX_RATE_NODE,
        Unit::Thousands,
        "thousands, of dollars a lane-mile a year",
        |p| matches!(p.unit, pack::PointUnit::Money(m) if m.per == Per::LaneMile),
    )?;
    let per_lane_mile = ceiling
        .as_f64()
        .map(|v| Unit::Thousands.to_si(v))
        .filter(|v| *v > 0.0)
        .ok_or_else(|| "street-paygo-per-lane-mile must be above nothing".to_owned())?;
    Ok(StreetRevenueRates { levy, paygo, per_lane_mile, node: rate.node.clone(), tier: paygo_tier.max(ceiling_tier) })
}

/// The value a dwelling, in dollars of its year, of the line of urban-land-markets' pack whose
/// label gameplay default `id` names, which must be per dwelling, with that year and its node.
fn dwelling_value(land: &Pack, defaults: &ChoicesFile, id: &str) -> Result<(f64, u16, String), String> {
    dwelling_value_line(land, choice_str(defaults, id)?, id)
}

/// The pack's value labelled `label`, required to be per dwelling, in dollars of its year with
/// that year and its node; `named_by` says who asked for it in the error. Reads no gameplay
/// default, so a probe may measure a line the game does not apply.
pub fn dwelling_value_line(land: &Pack, label: &str, named_by: &str) -> Result<(f64, u16, String), String> {
    let value = land.values.iter().find(|v| v.label == label).ok_or_else(|| {
        let labels: Vec<&str> = land.values.iter().map(|v| v.label.as_str()).collect();
        format!("{named_by} {label:?} is none of the pack's values: {labels:?}")
    })?;
    if value.unit.per != Per::Dwelling {
        return Err(format!("{named_by} names {}, in {}; the game reads a value per dwelling", value.node, value.unit));
    }
    let v = value.value.ok_or_else(|| format!("{} has no single value", value.node))?;
    Ok((value.unit.to_si(v), value.unit.year, value.node.clone()))
}

/// The values the game taxes floor for work on: the lines of urban-land-markets' pack whose
/// labels gameplay defaults `office-floor-value` and `retail-floor-value` name, each per square
/// foot of floor, in dollars of one year a square metre. Returns the office value and its node,
/// the retail value and its node, and their year, which must be the same, the game booking
/// floor for work on one line.
pub fn game_work_floor_values(land: &Pack, defaults: &ChoicesFile) -> Result<(f64, String, f64, String, u16), String> {
    let (office, office_year, office_node) = floor_value(land, defaults, "office-floor-value")?;
    let (retail, retail_year, retail_node) = floor_value(land, defaults, "retail-floor-value")?;
    if office_year != retail_year {
        return Err(format!(
            "office-floor-value is in {office_year} dollars and retail-floor-value in {retail_year}; the game books floor for work in one year's"
        ));
    }
    Ok((office, office_node, retail, retail_node, office_year))
}

/// The value a square metre of floor, in dollars of its year, of the line of urban-land-markets'
/// pack whose label gameplay default `id` names, which must be per square foot, with that year
/// and its node.
fn floor_value(land: &Pack, defaults: &ChoicesFile, id: &str) -> Result<(f64, u16, String), String> {
    floor_value_line(land, choice_str(defaults, id)?, id)
}

/// The pack's value labelled `label`, required to be priced a square foot of floor, as dollars a
/// square metre with its price year and node; `named_by` says who asked for it in the error.
/// Reads no gameplay default, so a probe may measure a line the game does not apply.
pub fn floor_value_line(land: &Pack, label: &str, named_by: &str) -> Result<(f64, u16, String), String> {
    let value = land.values.iter().find(|v| v.label == label).ok_or_else(|| {
        let labels: Vec<&str> = land.values.iter().map(|v| v.label.as_str()).collect();
        format!("{named_by} {label:?} is none of the pack's values: {labels:?}")
    })?;
    if value.unit.per != Per::SquareFoot {
        return Err(format!("{named_by} names {}, in {}; the game reads a value per square foot of floor", value.node, value.unit));
    }
    let v = value.value.ok_or_else(|| format!("{} has no single value", value.node))?;
    Ok((value.unit.to_si(v), value.unit.year, value.node.clone()))
}

/// What the game's development levy is charged on: what building a dwelling costs, the single
/// value of the cost line of urban-land-markets' pack that gameplay default `levy-dwelling-cost`
/// names, which must be per dwelling, in dollars of its year, with that year and its node.
pub fn game_levy_cost(land: &Pack, defaults: &ChoicesFile) -> Result<(f64, u16, String), String> {
    let id = "levy-dwelling-cost";
    let label = choice_str(defaults, id)?;
    let cost = land.costs.iter().find(|c| c.label == label).ok_or_else(|| {
        let labels: Vec<&str> = land.costs.iter().map(|c| c.label.as_str()).collect();
        format!("{id} {label:?} is none of the pack's costs: {labels:?}")
    })?;
    if cost.unit.per != Per::Dwelling {
        return Err(format!("{id} names {}, in {}; the game reads a cost per dwelling", cost.node, cost.unit));
    }
    let v = cost.value.ok_or_else(|| format!("{} has no single value", cost.node))?;
    Ok((cost.unit.to_si(v), cost.unit.year, cost.node.clone()))
}

/// The price index series of civic-infrastructure's pack that gameplay default
/// `ledger-price-index` names to carry the ledger's dollars between price years, which must be
/// annual averages in unit index. The series is the pack's; carrying a dollar by it is the
/// game's step, never the corpus's.
pub fn game_ledger_index(civic: &Pack, defaults: &ChoicesFile) -> Result<pack::PriceIndex, String> {
    let id = "ledger-price-index";
    let node = choice_str(defaults, id)?;
    let series = civic.price_indices.iter().find(|i| i.node == node).ok_or_else(|| {
        let nodes: Vec<&str> = civic.price_indices.iter().map(|i| i.node.as_str()).collect();
        format!("{id} {node:?} is none of the pack's price indices: {nodes:?}")
    })?;
    if series.period != pack::IndexPeriod::AnnualAverage || series.unit != Unit::Index {
        return Err(format!(
            "{id} names {}, a {:?} series in {}; the game reads annual averages",
            series.node,
            series.period,
            series.unit.symbol()
        ));
    }
    Ok(series.clone())
}

/// How the game reads a year from a price index series that prints quarters, gameplay default
/// `quarterly-index-year`: the mean of the quarters the series prints for the year. The corpus
/// holds such a series as printed and computes no year from it, saying which quarter, or which
/// mean of quarters, stands for a year is the reader's step; this is the game's, read by nothing
/// in play.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QuarterlyYear {
    Mean,
}

/// The gameplay default `quarterly-index-year`, which must be `mean`.
pub fn game_quarterly_index_year(defaults: &ChoicesFile) -> Result<QuarterlyYear, String> {
    let id = "quarterly-index-year";
    match choice_str(defaults, id)? {
        "mean" => Ok(QuarterlyYear::Mean),
        other => Err(format!("{id} is {other}; the game reads a year from a quarterly series as the mean of its printed quarters")),
    }
}

/// Webster's rule for a signal's cycle, from the model's one set, with the set's id: its
/// lost-time multiplier, unit 1, and added constant, s. How the game turns the rule into a plan
/// is the gameplay defaults': its phases share the cycle in proportion to their critical flow
/// ratios (`webster-green-split`), and the flows are each phase's busiest approach's in the hour
/// where the ratios sum highest (`webster-design-flows`). The coefficients are the pack's; the lost time
/// and saturation flows the rule needs are the engine's own reckoning, since the pack exports
/// neither.
pub fn game_webster(pack: &Pack, defaults: &ChoicesFile) -> Result<(String, Webster), String> {
    let model = pack.models.iter().find(|m| m.node == WEBSTER_NODE).ok_or("pack has no Webster optimum cycle length")?;
    let [set] = model.parameter_sets.as_slice() else {
        return Err(format!("Webster's rule has {} parameter sets; the game reads one", model.parameter_sets.len()));
    };
    for (name, unit) in [("lost_time_coefficient", Unit::Dimensionless), ("constant", Unit::Second)] {
        let p = set.get(name).ok_or_else(|| format!("parameter set {} has no {name}", set.id))?;
        if p.unit != unit {
            return Err(format!("{}/{name} must be in {}, not {}", set.id, unit.symbol(), p.unit.symbol()));
        }
    }
    let id = "webster-green-split";
    match choice_str(defaults, id)? {
        "proportional" => {}
        other => return Err(format!("{id} is {other}; the game splits a Webster cycle only in proportion to flow ratios")),
    }
    let id = "webster-design-flows";
    match choice_str(defaults, id)? {
        "critical-hour-busiest-approach" => {}
        other => return Err(format!("{id} is {other}; the game times a plan only by the critical hour's busiest approach in each phase")),
    }
    Ok((set.id.clone(), Webster { lost_time_coefficient: si(set, "lost_time_coefficient")?, constant: si(set, "constant")? }))
}

/// How a walker crosses where no signal stops traffic, with the id of the set read and the
/// walking speed Sp in m/s: the HCM critical gap's start-up time and walking speed from the
/// traffic-design set `midblock-crossing-gap-set` names, and a walker's wait for that gap
/// Adams' delay (`midblock-crossing-wait`). Nothing in the loop crosses so.
pub fn game_pedestrian_gap(pack: &Pack, defaults: &ChoicesFile) -> Result<(String, PedestrianGap, f64), String> {
    let model = pack.models.iter().find(|m| m.node == PEDESTRIAN_GAP_NODE).ok_or("pack has no HCM pedestrian critical gap")?;
    let id = "midblock-crossing-gap-set";
    let chosen = choice_str(defaults, id)?;
    let set = model
        .parameter_sets
        .iter()
        .find(|s| s.id == chosen)
        .ok_or_else(|| format!("{id} is {chosen}; the pedestrian critical gap has no such set"))?;
    for (name, unit) in [("start_up_time", Unit::Second), ("walking_speed", Unit::MetrePerSecond)] {
        let p = set.get(name).ok_or_else(|| format!("parameter set {} has no {name}", set.id))?;
        if p.unit != unit {
            return Err(format!("{}/{name} must be in {}, not {}", set.id, unit.symbol(), p.unit.symbol()));
        }
    }
    let id = "midblock-crossing-wait";
    match choice_str(defaults, id)? {
        "adams-lone-walker" => {}
        other => return Err(format!("{id} is {other}; the game times a walker's wait for a gap only by Adams' delay")),
    }
    Ok((set.id.clone(), PedestrianGap { start_up: si(set, "start_up_time")? }, si(set, "walking_speed")?))
}

/// Walkers under the time-to-collision power law, with the ids of the law's set and of the
/// social force set whose relaxation time drives them: disc radius, τ0 and preferred speeds
/// from traffic-design's one set, k from `ttc-interaction-strength`, which its pack omits, the
/// relaxation time from the social force set `ttc-driving-relaxation` names, and each pair's
/// push capped at a walker's drive from rest at the mean preferred speed (`ttc-push-cap`).
/// Nothing in the loop walks so.
pub fn game_ttc(pack: &Pack, defaults: &ChoicesFile) -> Result<([String; 2], Ttc, DesiredSpeed), String> {
    let model = pack.models.iter().find(|m| m.node == TTC_NODE).ok_or("pack has no time-to-collision power law")?;
    let [set] = model.parameter_sets.as_slice() else {
        return Err(format!("the time-to-collision power law has {} parameter sets; the game reads one", model.parameter_sets.len()));
    };
    let v = set.get("preferred_speed").ok_or_else(|| format!("parameter set {} has no preferred_speed", set.id))?;
    let speed = match &v.distribution {
        Some(d) if d.kind == DistributionKind::Normal => DesiredSpeed {
            mean: v.unit.to_si(d.mean.ok_or("preferred_speed's normal distribution has no mean")?),
            sd: v.unit.to_si(d.sd.ok_or("preferred_speed's normal distribution has no sd")?),
        },
        _ => return Err(format!("{}/preferred_speed is not a normal distribution; the game draws preferred speeds from one", set.id)),
    };
    let id = "ttc-driving-relaxation";
    let choice = choice_str(defaults, id)?;
    let drive_id = choice
        .strip_prefix("social-force/")
        .ok_or_else(|| format!("{id} is {choice}; the game drives walkers only by a social force set's τ"))?;
    let sf = pack.models.iter().find(|m| m.node == SOCIAL_FORCE_NODE).ok_or("pack has no social force model")?;
    let drive = sf.parameter_set(drive_id).ok_or_else(|| format!("the social force model has no parameter set {drive_id}"))?;
    let relaxation = si(drive, "tau")?;
    let id = "ttc-push-cap";
    match choice_str(defaults, id)? {
        "drive-from-rest" => {}
        other => return Err(format!("{id} is {other}; the game caps a pair's push only at a walker's drive from rest")),
    }
    let p = Ttc {
        k: unexported(defaults, "ttc-interaction-strength", set, "k")?,
        tau0: si(set, "tau0")?,
        radius: si(set, "disc_radius")?,
        relaxation,
        cap: speed.mean / relaxation,
    };
    Ok(([set.id.clone(), drive_id.to_owned()], p, speed))
}

/// What the Ciccone–Hall set's context says a model like the engine's, summing the relation
/// zone by zone with no capital to move, reads.
pub const CICCONE_HALL_ZONE_RULE: &str = "zone by zone, with no capital to move, reads gamma";

/// Ciccone and Hall's density production function as the engine reads it, from
/// urban-land-markets' one set: γ, θ's estimate and standard error, and the elasticity the game
/// sums the relation by, γ, as the set's context says a model summing it zone by zone reads.
#[derive(Debug, Clone, PartialEq)]
pub struct Agglomeration {
    pub set: String,
    pub gamma: f64,
    pub theta: (f64, f64),
    pub production: DensityProduction,
}

/// The density production function. γ is the relation's own elasticity, county by county; θ
/// is the one estimated on the summed density index, which the node puts slightly above γ.
/// Nothing in the loop has employment to sum it over.
pub fn game_density_production(pack: &Pack) -> Result<Agglomeration, String> {
    let model = pack.models.iter().find(|m| m.node == CICCONE_HALL_NODE).ok_or("pack has no Ciccone–Hall density production function")?;
    let [set] = model.parameter_sets.as_slice() else {
        return Err(format!("the density production function has {} parameter sets; the game reads one", model.parameter_sets.len()));
    };
    for name in ["gamma", "theta"] {
        let p = set.get(name).ok_or_else(|| format!("parameter set {} has no {name}", set.id))?;
        if p.unit != Unit::Dimensionless {
            return Err(format!("{}/{name} must be in 1, not {}", set.id, p.unit.symbol()));
        }
    }
    let t = set.get("theta").expect("checked above");
    let theta = match &t.distribution {
        Some(d) if d.kind == DistributionKind::Normal => {
            (d.mean.ok_or("theta's normal distribution has no mean")?, d.sd.ok_or("theta's normal distribution has no sd")?)
        }
        _ => return Err(format!("{}/theta is not a normal distribution; the game reads its estimate and standard error", set.id)),
    };
    if !set.context.as_deref().is_some_and(|c| c.contains(CICCONE_HALL_ZONE_RULE)) {
        return Err(format!("{}'s context no longer says \"{CICCONE_HALL_ZONE_RULE}\"", set.id));
    }
    let gamma = si(set, "gamma")?;
    Ok(Agglomeration { set: set.id.clone(), gamma, theta, production: DensityProduction { elasticity: gamma } })
}

/// What the context of the quantitative city's set the authors run their counterfactuals on
/// begins with.
pub const ARSW_AUTHORS_SET: &str = "The set the authors use";

/// Ahlfeldt, Redding, Sturm and Wolf's quantitative city as the engine reads it from
/// urban-land-markets' pack: the one parameter set whose context says the authors use it
/// ([`ARSW_AUTHORS_SET`]), its six estimates at their means
/// and its three Cobb-Douglas shares. The rates come per minute of travel time and are read per
/// second. Whether a block's own density counts in the spillovers around it is the gameplay
/// default `arsw-own-block-spillover`, as the pack does not say.
pub fn game_quantitative_city(pack: &Pack, defaults: &ChoicesFile) -> Result<(String, Arsw), String> {
    let model = pack.models.iter().find(|m| m.node == ARSW_NODE).ok_or("pack has no quantitative city")?;
    let named: Vec<_> =
        model.parameter_sets.iter().filter(|s| s.context.as_deref().is_some_and(|c| c.starts_with(ARSW_AUTHORS_SET))).collect();
    let [set] = named.as_slice() else {
        return Err(format!("{} of the quantitative city's sets say \"{ARSW_AUTHORS_SET}\"; the game reads one", named.len()));
    };
    let estimate = |name: &str| -> Result<f64, String> {
        let p = set.get(name).ok_or_else(|| format!("parameter set {} has no {name}", set.id))?;
        match &p.distribution {
            Some(d) if d.kind == DistributionKind::Normal => {
                d.mean.map(|m| p.unit.to_si(m)).ok_or_else(|| format!("{}/{name}'s normal distribution has no mean", set.id))
            }
            _ => Err(format!("{}/{name} is not a normal distribution; the game reads its estimate", set.id)),
        }
    };
    let arsw = Arsw {
        epsilon: estimate("epsilon")?,
        nu: estimate("nu")?,
        lambda: estimate("lambda")?,
        delta: estimate("delta")?,
        eta: estimate("eta")?,
        rho: estimate("rho")?,
        alpha: 1.0 - si(set, "one_minus_alpha")?,
        beta: 1.0 - si(set, "one_minus_beta")?,
        mu: 1.0 - si(set, "one_minus_mu")?,
        own_in_spillovers: game_own_block_in_spillovers(defaults)?,
    };
    Ok((set.id.clone(), arsw))
}

/// The one set of `model` that carries every parameter in `names`.
fn carrying<'a>(model: &'a pack::Model, names: &[&str]) -> Result<&'a ParameterSet, String> {
    let found: Vec<_> = model.parameter_sets.iter().filter(|s| names.iter().all(|n| s.get(n).is_some())).collect();
    match found.as_slice() {
        [set] => Ok(*set),
        _ => Err(format!("{} of {}'s sets carry {}; the game reads one", found.len(), model.node, names.join(" and "))),
    }
}

/// The value of gameplay default `id`, a selection, SI, checked to lie within the band
/// `set`'s `parameter` exports.
fn within(defaults: &ChoicesFile, id: &str, set: &ParameterSet, parameter: &str) -> Result<f64, String> {
    let c = defaults.get(id).ok_or_else(|| format!("gameplay-defaults.toml has no {id}"))?;
    if c.gap_kind != pack::defaults::GapKind::Selection {
        return Err(format!("{id} must be a gap of kind Selection"));
    }
    let (v, unit) = c.as_f64().zip(c.unit).ok_or_else(|| format!("{id} must give a number and its unit"))?;
    let v = unit.to_si(v);
    let p = set.get(parameter).ok_or_else(|| format!("parameter set {} has no {parameter}", set.id))?;
    let (lo, hi) = match &p.distribution {
        Some(d) if d.kind == DistributionKind::ObservedRange => d.min.zip(d.max).map(|(a, b)| (p.unit.to_si(a), p.unit.to_si(b))),
        _ => None,
    }
    .ok_or_else(|| format!("{}/{parameter} is not a band; {id} picks within one", set.id))?;
    if !(lo..=hi).contains(&v) {
        return Err(format!("{id} is {v}, outside {}/{parameter}'s band of {lo} to {hi}", set.id));
    }
    Ok(v)
}

/// The residual land value pro forma as the engine reads it from urban-land-markets' pack: the
/// developer's profit and the professional fees from the set gameplay default
/// `pro-forma-profit-and-fees` names, which must give each a single value; the mean floor's
/// value over cost from the set that carries it, NAHB's 2024 sale price less its lot over
/// construction cost; and the finance rate, the build period and the cost timing picked within
/// the bands the sets carrying them export (`pro-forma-finance-rate`, `pro-forma-build-period`,
/// `pro-forma-cost-timing`). As the ratio is net of the lot, the residual is what new floor
/// leaves beyond a lot priced as NAHB's sample priced it. The landowner's premium and the
/// existing-use value the pack also exports go unused, as a round adds floor to a standing block
/// and demolishes nothing. No levy is charged: one is the player's to set.
pub fn game_pro_forma(pack: &Pack, defaults: &ChoicesFile) -> Result<ProForma, String> {
    let model = pack.models.iter().find(|m| m.node == PRO_FORMA_NODE).ok_or("pack has no residual land value pro forma")?;
    let id = "pro-forma-profit-and-fees";
    let chosen = choice_str(defaults, id)?;
    let set = model.parameter_set(chosen).ok_or_else(|| format!("{id} is {chosen}; the pro forma has no such set"))?;
    let single = |name: &str| -> Result<f64, String> {
        let p = set.get(name).ok_or_else(|| format!("parameter set {} has no {name}", set.id))?;
        p.si()
            .filter(|_| p.distribution.is_none())
            .ok_or_else(|| format!("{}/{name} is not a single value; {id} names a set giving one", set.id))
    };
    let ratio = carrying(model, &["value_over_cost"])?;
    let p = ratio.get("value_over_cost").expect("checked above");
    if p.unit != Unit::Dimensionless {
        return Err(format!("{}/value_over_cost must be in 1, not {}", ratio.id, p.unit.symbol()));
    }
    let pick = |name: &str| -> Result<f64, String> {
        let parameter = name.replace('-', "_");
        within(defaults, &format!("pro-forma-{name}"), carrying(model, &[&parameter])?, &parameter)
    };
    Ok(ProForma {
        value_over_cost: si(ratio, "value_over_cost")?,
        profit: single("developer_profit")?,
        fees: single("professional_fees")?,
        levy: 0.0,
        finance_rate: pick("finance-rate")?,
        build_period: pick("build-period")?,
        cost_timing: pick("cost-timing")?,
    })
}

/// The stages around the pro forma's build period urban-land-markets' pack exports, s, which
/// play prices none of ([`sim_core::proforma::Stages`]): the approval period's band across
/// communities, from application to decision, and the months after completion by which half and
/// nine-tenths of new apartments let, which describe floor for living only. Each is read from
/// the one set carrying it, at its tier, with nothing chosen from gameplay defaults.
#[derive(Debug, Clone, PartialEq)]
pub struct ProFormaStages {
    /// The approval period's band, its low and high end, s.
    pub approval: (f64, f64),
    /// The months, as s, by which half of new apartments let.
    pub lease_up_to_half: f64,
    /// The months, as s, by which nine-tenths of new apartments let.
    pub lease_up_to_nine_tenths: f64,
    /// The node, span and tier each was read from, in the order above.
    pub sources: Vec<(String, String, Tier)>,
}

/// The stages around the pro forma's build period as the engine reads them from
/// urban-land-markets' pack ([`ProFormaStages`]); a measurement, never played by.
pub fn game_pro_forma_stages(pack: &Pack) -> Result<ProFormaStages, String> {
    let model = pack.models.iter().find(|m| m.node == PRO_FORMA_NODE).ok_or("pack has no residual land value pro forma")?;
    let mut sources = Vec::new();
    let mut read = |name: &str| -> Result<&pack::Parameter, String> {
        let p = carrying(model, &[name])?.get(name).expect("checked above");
        if p.unit != Unit::Month {
            return Err(format!("{name} must be in mo, not {}", p.unit.symbol()));
        }
        sources.push((p.source.node.clone(), p.source.span.clone(), p.tier));
        Ok(p)
    };
    let a = read("approval_period")?;
    let approval = match &a.distribution {
        Some(d) if d.kind == DistributionKind::ObservedRange => d.min.zip(d.max).map(|(lo, hi)| (a.unit.to_si(lo), a.unit.to_si(hi))),
        _ => None,
    }
    .ok_or("approval_period is not a band; the engine reads its two ends")?;
    let point = |p: &pack::Parameter| p.si().filter(|_| p.distribution.is_none()).ok_or(format!("{} is not a single value", p.name));
    let half = point(read("lease_up_to_half")?)?;
    let nine = point(read("lease_up_to_nine_tenths")?)?;
    Ok(ProFormaStages { approval, lease_up_to_half: half, lease_up_to_nine_tenths: nine, sources })
}

/// The pace of development as the engine reads it: the length of a round, s, from gameplay
/// default `development-round-years`, as no corpus says how long a player's round is, and the
/// elasticity by which a block's floor answers its price over break-even in a round, the mean of
/// the floor supply elasticity urban-land-markets' pack exports, a decade's response, spread
/// evenly over the years gameplay default `floor-supply-years` reads around the pack, the first
/// and last of the floorspace growth it is measured on. Returns the round, the elasticity a round
/// and the set the elasticity came from.
pub fn game_development_pace(pack: &Pack, defaults: &ChoicesFile) -> Result<(f64, f64, String), String> {
    let model = pack.models.iter().find(|m| m.node == PRO_FORMA_NODE).ok_or("pack has no residual land value pro forma")?;
    let set = carrying(model, &["floor_supply_elasticity"])?;
    let p = set.get("floor_supply_elasticity").expect("checked above");
    let elasticity = match &p.distribution {
        Some(d) if d.kind == DistributionKind::Normal && p.unit == Unit::Dimensionless => {
            d.mean.ok_or_else(|| format!("{}/floor_supply_elasticity's normal distribution has no mean", set.id))?
        }
        _ => return Err(format!("{}/floor_supply_elasticity is not a normal distribution in 1; the game reads its mean", set.id)),
    };
    let id = "floor-supply-years";
    if set.get("horizon").is_some() {
        return Err(format!("the pack's set {} now carries horizon; delete gameplay default {id} and read the pack's", set.id));
    }
    let c = defaults.get(id).ok_or_else(|| format!("gameplay-defaults.toml has no {id}"))?;
    let years: Vec<i64> = c.value.as_array().into_iter().flatten().filter_map(|v| v.as_integer()).collect();
    let horizon = match years[..] {
        [from, to] if to > from => Unit::Year.to_si((to - from) as f64),
        _ => return Err(format!("{id} must give the first year and a later last year")),
    };
    let round = game_round(defaults)?;
    Ok((round, elasticity * round / horizon, set.id.clone()))
}

/// The length of a round of development, s, from gameplay default `development-round-years`.
fn game_round(defaults: &ChoicesFile) -> Result<f64, String> {
    let id = "development-round-years";
    let c = defaults.get(id).ok_or_else(|| format!("gameplay-defaults.toml has no {id}"))?;
    if c.gap_kind != pack::defaults::GapKind::Absent {
        return Err(format!("{id} must be a gap of kind Absent"));
    }
    match (c.as_f64(), c.unit) {
        (Some(v), Some(Unit::Year)) if v > 0.0 => Ok(Unit::Year.to_si(v)),
        _ => Err(format!("{id} must be positive in yr")),
    }
}

/// The share a round of development adds to the city's workers against those it held the
/// round before: the regional growth picked within the band the quantitative city's set that
/// carries it exports (`regional-growth`), compounded a year at a time over the round
/// [`game_development_pace`] reads. The quantitative city itself takes regional growth as given.
pub fn game_regional_growth(pack: &Pack, defaults: &ChoicesFile) -> Result<f64, String> {
    let model = pack.models.iter().find(|m| m.node == ARSW_NODE).ok_or("pack has no quantitative city")?;
    let a_year = within(defaults, "regional-growth", carrying(model, &["regional_growth"])?, "regional_growth")? * Unit::Year.to_si(1.0);
    Ok((1.0 + a_year).powf(game_round(defaults)? / Unit::Year.to_si(1.0)) - 1.0)
}

/// Whether the quantitative city weights the times between two of the game's blocks by mode
/// share, by the gameplay default `arsw-travel-time`: `mode-share`, the game's, or `walking`,
/// offered for a trial.
pub fn game_block_by_mode_share(defaults: &ChoicesFile) -> Result<bool, String> {
    let id = "arsw-travel-time";
    match defaults.get(id).and_then(|c| c.as_str()) {
        Some("mode-share") => Ok(true),
        Some("walking") => Ok(false),
        other => Err(format!("{id} is {other:?}; the game's blocks are apart by mode-share or walking only")),
    }
}

/// Whether a block's own workers and residents count in the densities around it in the
/// quantitative city, by the gameplay default `arsw-own-block-spillover`: `out`, the game's, or
/// `in`, at the time [`game_own_block_time`] reads from the pack, offered for a trial.
pub fn game_own_block_in_spillovers(defaults: &ChoicesFile) -> Result<bool, String> {
    let id = "arsw-own-block-spillover";
    match defaults.get(id).and_then(|c| c.as_str()) {
        Some("out") => Ok(false),
        Some("in") => Ok(true),
        other => Err(format!("{id} is {other:?}; a block's own density is in its spillovers or out")),
    }
}

/// The time a commute within a block takes in the quantitative city, s, and by which its own
/// density discounts itself if that counts: the single value of `own_block_travel_time` in the
/// quantitative city's one set that carries it, Berlin's median time from a block to itself.
pub fn game_own_block_time(pack: &Pack) -> Result<f64, String> {
    let model = pack.models.iter().find(|m| m.node == ARSW_NODE).ok_or("pack has no quantitative city")?;
    let set = carrying(model, &["own_block_travel_time"])?;
    let p = set.get("own_block_travel_time").expect("checked above");
    if p.unit != Unit::Minute {
        return Err(format!("{}/own_block_travel_time must be in min, not {}", set.id, p.unit.symbol()));
    }
    si(set, "own_block_travel_time")
}

/// One use's ITE peak-hour rate, as [`game_internal_capture`] reads it.
#[derive(Debug, Clone, PartialEq)]
pub struct PeakRate {
    pub land_use: Use,
    /// The `<set>/<parameter>` the rate came from.
    pub pick: String,
    /// The ITE land-use code.
    pub code: String,
    pub intensity: Intensity,
    /// Vehicle trip ends in the peak hour per unit of `intensity`, SI.
    pub hourly: f64,
    /// The share of them that enter.
    pub entering: f64,
    /// The `<set>/<parameter>` the share is read from.
    pub entering_pick: String,
}

/// NCHRP 684's internal capture estimator as the engine reads it.
#[derive(Debug, Clone, PartialEq)]
pub struct InternalCapture {
    pub set: String,
    pub am: CaptureRates,
    pub pm: CaptureRates,
    pub proximity: Proximity,
    pub screen: Screen,
    /// The PM peak rates the gameplay default `nchrp-684-pm-peak-rates` picks, one a use.
    pub pm_rates: Vec<PeakRate>,
}

/// NCHRP 684's estimator from its one parameter set: both peaks' capture rates, the PM
/// proximity lines and the screen, and the ITE PM peak rates of the uses the gameplay default
/// `nchrp-684-pm-peak-rates` picks, each as `<use>=<set>/<parameter>`, with the share of each
/// that enters, `e_<code>_weekday_pm_peak`, from the rate's set if it gives one and otherwise
/// from the one ITE set that does. Every value is the pack's; taking a share from another
/// jurisdiction's set than the rate's is the engine's choice. That a use's shares past one are
/// scaled down together (`nchrp-684-use-cap`), that the
/// PM factor is the lower of a pair's lines held between the floor and one
/// (`nchrp-684-proximity-form`), and that trips are counted in vehicles throughout
/// (`nchrp-684-trip-basis`) are the engine's readings; the second is checked against the
/// distances the pack gives for full capture and for the floor.
pub fn game_internal_capture(pack: &Pack, defaults: &ChoicesFile) -> Result<InternalCapture, String> {
    let model = pack.models.iter().find(|m| m.node == NCHRP_684_NODE).ok_or("pack has no NCHRP 684 internal capture estimator")?;
    let [set] = model.parameter_sets.as_slice() else {
        return Err(format!("the NCHRP 684 estimator has {} parameter sets; the game reads one", model.parameter_sets.len()));
    };
    for (id, want) in [
        ("nchrp-684-use-cap", "scale-pro-rata"),
        ("nchrp-684-proximity-form", "lower-line-clamped"),
        ("nchrp-684-trip-basis", "vehicle-trips"),
    ] {
        let got = choice_str(defaults, id)?;
        if got != want {
            return Err(format!("{id} is {got}; the game reads only {want}"));
        }
    }
    let (mut am, mut pm) = (CaptureRates::default(), CaptureRates::default());
    let use_named = |n: &str| Use::from_name(n).ok_or_else(|| format!("{}: {n} is not one of NCHRP 684's six uses", set.id));
    for p in set.parameters.iter().filter(|p| p.name.starts_with("r_")) {
        let (dir, rest) = p.name[2..].split_once('_').ok_or_else(|| format!("{}/{} is not a capture rate", set.id, p.name))?;
        let (peak, pair) = rest.split_once('_').ok_or_else(|| format!("{}/{} is not a capture rate", set.id, p.name))?;
        let rates = match peak {
            "am" => &mut am,
            "pm" => &mut pm,
            _ => return Err(format!("{}/{} is for neither peak", set.id, p.name)),
        };
        let v = si(set, &p.name)?;
        match dir {
            "exit" => {
                let (a, b) = pair.split_once("_to_").ok_or_else(|| format!("{}/{} names no destination", set.id, p.name))?;
                rates.exit[use_named(a)? as usize][use_named(b)? as usize] = v;
            }
            "enter" => {
                let (a, b) = pair.split_once("_from_").ok_or_else(|| format!("{}/{} names no origin", set.id, p.name))?;
                rates.enter[use_named(a)? as usize][use_named(b)? as usize] = v;
            }
            _ => return Err(format!("{}/{} is neither an exit nor an entry rate", set.id, p.name)),
        }
    }
    let line = |pre: &str| -> Result<Line, String> {
        Ok(Line { intercept: si(set, &format!("{pre}_intercept"))?, slope: si(set, &format!("{pre}_slope"))? })
    };
    let rr = "prox_office_residential_to_retail_restaurant";
    let proximity = Proximity {
        floor: si(set, "prox_factor_floor")?,
        to_retail_restaurant: [line(&format!("{rr}_near"))?, line(&format!("{rr}_far"))?],
        to_residential: line("prox_to_residential")?,
    };
    // The lower line held between the floor and one is the engine's reading of the lines; it
    // must give full capture and the floor where the pack says they start.
    let [near, far] = proximity.to_retail_restaurant;
    let lower = |d: f64| near.at(d).min(far.at(d));
    let to_residential = |d: f64| proximity.to_residential.at(d);
    for (pre, f) in [(rr, &lower as &dyn Fn(f64) -> f64), ("prox_to_residential", &to_residential)] {
        for (end, want) in [("full_below_ft", 1.0), ("floor_above_ft", proximity.floor)] {
            let got = f(si(set, &format!("{pre}_{end}"))?);
            if (got - want).abs() > 0.01 {
                return Err(format!("{}/{pre}_{end}: the lower line gives {got:.3} there, not {want}", set.id));
            }
        }
    }
    let screen = Screen {
        max_site_area: si(set, "screen_max_site_area")?,
        min_floor_area: si(set, "screen_min_floor_area")?,
        min_uses: si(set, "screen_min_uses")? as usize,
    };
    let id = "nchrp-684-pm-peak-rates";
    let picks = defaults.get(id).and_then(|c| c.value.as_array()).ok_or_else(|| format!("gameplay-defaults.toml has no {id} list"))?;
    let ite = pack.models.iter().find(|m| m.node == ITE_NODE).ok_or("pack has no ITE average-rate method")?;
    let mut pm_rates: Vec<PeakRate> = Vec::new();
    for pick in picks {
        let pick = pick.as_str().ok_or_else(|| format!("{id} lists <use>=<set>/<parameter> strings"))?;
        let (land_use, rest) = pick.split_once('=').ok_or_else(|| format!("{id}: {pick} must be <use>=<set>/<parameter>"))?;
        let land_use = use_named(land_use)?;
        let (sid, name) = rest.split_once('/').ok_or_else(|| format!("{id}: {pick} must be <use>=<set>/<parameter>"))?;
        let ps = ite.parameter_set(sid).ok_or_else(|| format!("the ITE average-rate method has no parameter set {sid}"))?;
        let code = name
            .strip_prefix("r_")
            .and_then(|n| n.strip_suffix("_weekday_pm_peak"))
            .ok_or_else(|| format!("{name} is not a weekday PM peak rate, r_<land use>_weekday_pm_peak"))?;
        if pm_rates.iter().any(|r| r.land_use == land_use) {
            return Err(format!("{id} picks two rates for {}", land_use.name()));
        }
        let share = format!("e_{code}_weekday_pm_peak");
        let share_set = if ps.get(&share).is_some() {
            ps
        } else {
            match ite.parameter_sets.iter().filter(|s| s.get(&share).is_some()).collect::<Vec<_>>()[..] {
                [s] => s,
                [] => return Err(format!("no ITE set gives {share}")),
                _ => return Err(format!("several ITE sets give {share}, and {sid} none; the game reads one")),
            }
        };
        let entering = si(share_set, &share)?;
        if !(0.0..=1.0).contains(&entering) {
            return Err(format!("{}/{share} is not a share: {entering}", share_set.id));
        }
        pm_rates.push(PeakRate {
            land_use,
            pick: rest.to_owned(),
            code: code.to_owned(),
            intensity: intensity(ps, name)?,
            hourly: si(ps, name)?,
            entering,
            entering_pick: format!("{}/{share}", share_set.id),
        });
    }
    Ok(InternalCapture { set: set.id.clone(), am, pm, proximity, screen, pm_rates })
}

/// How the game's distribution transformers age, with the ids of the two C57.91 sets read: the
/// aging set's B, normal life, exponents m and n, reference hottest-spot and reference ambient,
/// and the rated set's top-oil and hottest-spot rises and its observed range for the loss ratio
/// R, which each transformer draws over uniformly (`transformer-loss-ratio-draw`), and the oil
/// and winding time constants, the oil's an observed range each transformer draws over
/// uniformly (`transformer-oil-time-constant-draw`). Each runs at the reference ambient, rated
/// for the founding city's weekday trip ends it serves at one peak load
/// (`transformer-load-per-unit`, or its own draw from DOE's triangle under
/// `transformer-peak-load-draw`), loaded by those it serves now (`transformer-load-share`), and
/// over the day either steady at that load or shaped by its block's trip ends hour by hour
/// (`transformer-load-cycle`).
/// That the reference ambient is the ambient a transformer runs in, and that a steady load or a
/// block's trip ends stand for a day's load, are the engine's readings; the values are the
/// pack's but the load. DOE's triangle, its per-unit load range, Dominion's measured peak
/// mode and its modes by bank type, KUA's homes on a 25 kVA unit and Central Hudson's sizing of
/// a new unit are read around the pack from [`TRANSFORMER_PEAK_LOAD_NODE`] as gaps of kind
/// Unexported, and refused the day a C57.91 set carries any parameter read from that node.
pub fn game_transformers(pack: &Pack, defaults: &ChoicesFile) -> Result<Transformers, String> {
    let model = pack.models.iter().find(|m| m.node == C57_91_NODE).ok_or("pack has no IEEE C57.91 aging model")?;
    let find = |name: &str| {
        let sets: Vec<_> = model.parameter_sets.iter().filter(|s| s.get(name).is_some()).collect();
        match sets.as_slice() {
            [set] => Ok(*set),
            _ => Err(format!("the C57.91 model has {} sets with {name}; the game reads one", sets.len())),
        }
    };
    let (aging, rated) = (find("b")?, find("delta_theta_to_r")?);
    if let Some(p) = model.parameter_sets.iter().flat_map(|s| s.parameters.iter()).find(|p| p.source.node == TRANSFORMER_PEAK_LOAD_NODE) {
        return Err(format!(
            "the pack now exports {} from {TRANSFORMER_PEAK_LOAD_NODE}; delete the transformer gameplay defaults read around it and read the pack",
            p.name
        ));
    }
    let observed = |name: &str, unit: Unit| -> Result<(f64, f64), String> {
        let p = rated.get(name).ok_or_else(|| format!("parameter set {} has no {name}", rated.id))?;
        let range = match &p.distribution {
            Some(d) if d.kind == DistributionKind::ObservedRange => d.min.zip(d.max),
            _ => None,
        };
        let (lo, hi) = range.ok_or_else(|| format!("{}/{name} must be an observed range with a min and a max", rated.id))?;
        if p.unit != unit || !(0.0 < lo && lo <= hi) {
            return Err(format!("{}/{name} must be a positive range in {}: {lo} to {hi} {}", rated.id, unit.symbol(), p.unit.symbol()));
        }
        Ok((unit.to_si(lo), unit.to_si(hi)))
    };
    let (lo, hi) = observed("r", Unit::Dimensionless)?;
    let tau_oil = observed("tau_to", Unit::Minute)?;
    for (set, name, unit) in [
        (aging, "b", Unit::Kelvin),
        (aging, "theta_h_ref", Unit::DegreeCelsius),
        (aging, "theta_a_ref", Unit::DegreeCelsius),
        (rated, "delta_theta_to_r", Unit::DegreeCelsius),
        (rated, "delta_theta_h_r", Unit::DegreeCelsius),
        (rated, "tau_w", Unit::Minute),
    ] {
        let p = set.get(name).ok_or_else(|| format!("parameter set {} has no {name}", set.id))?;
        if p.unit != unit {
            return Err(format!("{}/{name} must be in {}, not {}", set.id, unit.symbol(), p.unit.symbol()));
        }
    }
    let thermal = Thermal {
        ambient: si(aging, "theta_a_ref")?,
        top_oil_rise: si(rated, "delta_theta_to_r")?,
        hot_spot_rise: si(rated, "delta_theta_h_r")?,
        n: si(aging, "n")?,
        m: si(aging, "m")?,
    };
    let life = Aging { b: si(aging, "b")?, reference: si(aging, "theta_h_ref")?, life: si(aging, "l_normal")? };
    let tau_winding = si(rated, "tau_w")?;
    if tau_winding <= 0.0 {
        return Err(format!("{}/tau_w must be positive", rated.id));
    }
    let id = "transformer-loss-ratio-draw";
    match choice_str(defaults, id)? {
        "uniform" => {}
        other => return Err(format!("{id} is {other}; the game draws a transformer's R only uniformly")),
    }
    let id = "transformer-oil-time-constant-draw";
    match choice_str(defaults, id)? {
        "uniform" => {}
        other => return Err(format!("{id} is {other}; the game draws a transformer's oil time constant only uniformly")),
    }
    let id = "transformer-load-cycle";
    let c = defaults.get(id).ok_or_else(|| format!("gameplay-defaults.toml has no {id}"))?;
    if c.gap_kind != pack::defaults::GapKind::Absent {
        return Err(format!("{id} must be a gap of kind Absent: the pack holds no load shape over the day"));
    }
    let cycle = match c.as_str() {
        Some("steady") => LoadCycle::Steady,
        Some("trip-ends-by-hour") => LoadCycle::TripEndsByHour,
        other => return Err(format!("{id} is {other:?}; a transformer's day runs steady or by trip-ends-by-hour only")),
    };
    let id = "transformer-peak-load-draw";
    let c = defaults.get(id).ok_or_else(|| format!("gameplay-defaults.toml has no {id}"))?;
    if c.gap_kind != pack::defaults::GapKind::Selection {
        return Err(format!("{id} must be a gap of kind Selection: the node holds the distribution and no rule for one unit"));
    }
    let peak_draw = match c.as_str() {
        Some("median") => PeakDraw::Median,
        Some("doe-triangle") => PeakDraw::DoeTriangle,
        other => return Err(format!("{id} is {other:?}; a transformer's founding peak is the median or a doe-triangle draw only")),
    };
    let node = TRANSFORMER_PEAK_LOAD_NODE;
    let read = |id: &str, unit: Unit| -> Result<(&pack::defaults::Choice, Tier), String> {
        let c = defaults.get(id).ok_or_else(|| format!("gameplay-defaults.toml has no {id}"))?;
        if c.gap_kind != pack::defaults::GapKind::Unexported || c.omitted_node.as_deref() != Some(node) {
            return Err(format!("{id} must be a gap of kind Unexported on {node}"));
        }
        let (Some(_), Some(tier)) = (&c.span, c.tier) else {
            return Err(format!("{id} must quote the span it is read from, with its tier"));
        };
        if c.unit != Some(unit) {
            return Err(format!("{id} must be in {}", unit.symbol()));
        }
        Ok((c, tier))
    };
    let (tri, tri_tier) = read("transformer-initial-peak-load-triangle", Unit::Percent)?;
    let triangle: [f64; 3] = match tri.as_f64s().as_deref() {
        Some(&[lo, apex, hi]) if 0.0 < lo && lo <= apex && apex <= hi && lo < hi => [lo, apex, hi].map(|v| Unit::Percent.to_si(v)),
        _ => return Err(format!("{} must give a triangle's minimum, apex and maximum, in order and positive", tri.id)),
    };
    let (pul, pul_tier) = read("transformer-per-unit-load-range", Unit::Dimensionless)?;
    let per_unit_load = match pul.as_f64s().as_deref() {
        Some(&[lo, hi]) if 0.0 < lo && lo <= hi => (lo, hi),
        _ => return Err(format!("{} must give a positive range's ends in order", pul.id)),
    };
    let (mode, mode_tier) = read("transformer-measured-peak-mode", Unit::Dimensionless)?;
    let measured_peak_mode = mode.as_f64().filter(|v| *v > 0.0).ok_or_else(|| format!("{} must give a positive ratio", mode.id))?;
    let (bank, bank_tier) = read("transformer-measured-peak-mode-by-bank", Unit::Dimensionless)?;
    let mode_by_bank = match bank.as_f64s().as_deref() {
        Some(&[residential, mixed, commercial]) if [residential, mixed, commercial].iter().all(|v| *v > 0.0) => {
            BankModes { residential, mixed, commercial }
        }
        _ => return Err(format!("{} must give three positive modes: residential, mixed, commercial", bank.id)),
    };
    let (homes, homes_tier) = read("transformer-homes-per-unit", Unit::Dimensionless)?;
    let homes_per_unit = match homes.as_f64s().as_deref() {
        Some(&[lo, hi]) if 0.0 < lo && lo <= hi => (lo, hi),
        _ => return Err(format!("{} must give a positive range's ends in order", homes.id)),
    };
    let (sizing, sizing_tier) = read("transformer-new-unit-sizing", Unit::Percent)?;
    let new_unit_sizing = sizing
        .as_f64()
        .filter(|v| *v > 0.0)
        .map(|v| Unit::Percent.to_si(v))
        .ok_or_else(|| format!("{} must give a positive percent", sizing.id))?;
    let id = "transformer-load-share";
    match choice_str(defaults, id)? {
        "founding-trip-ends" => {}
        other => return Err(format!("{id} is {other}; the game loads a transformer only by founding-trip-ends")),
    }
    let id = "transformer-load-per-unit";
    let c = defaults.get(id).ok_or_else(|| format!("gameplay-defaults.toml has no {id}"))?;
    let load = match (c.as_f64(), c.unit) {
        (Some(v), Some(Unit::Dimensionless)) if v > 0.0 => v,
        _ => return Err(format!("{id} must be a positive load per unit of rating, unit 1")),
    };
    Ok(Transformers {
        sets: [aging.id.clone(), rated.id.clone()],
        thermal,
        aging: life,
        r: (lo, hi),
        tau_oil,
        tau_winding,
        load,
        cycle,
        peak_draw,
        triangle,
        per_unit_load,
        measured_peak_mode,
        mode_by_bank,
        homes_per_unit,
        new_unit_sizing,
        node: node.to_string(),
        tier: tri_tier.max(pul_tier).max(mode_tier).max(bank_tier).max(homes_tier).max(sizing_tier),
    })
}

/// The ESALs a car and a heavy vehicle each bring to a street they drive along, from the
/// design-ESAL model's truck factors, with the `<set>/<parameter>` of each: the heavy vehicle's
/// the factor the gameplay default `pavement-esal-heavy-factor` names, and a car's its set's one
/// factor for light vehicles or passenger cars. The pick is the engine's; the factors are the
/// pack's.
pub fn game_esals_per_vehicle(pack: &Pack, defaults: &ChoicesFile) -> Result<(Picked, Picked), String> {
    let id = "pavement-esal-heavy-factor";
    let pick = defaults.get(id).and_then(|c| c.as_str()).ok_or_else(|| format!("gameplay-defaults.toml has no {id}"))?;
    let (set, heavy) = pick.split_once('/').ok_or_else(|| format!("{id}: {pick} must be <set>/<parameter>"))?;
    let model = pack.models.iter().find(|m| m.node == DESIGN_ESAL_NODE).ok_or("pack has no design-ESAL model")?;
    let ps = model.parameter_set(set).ok_or_else(|| format!("the design-ESAL model has no parameter set {set}"))?;
    let car = ["tf_light_vehicles", "tf_passenger_car"]
        .into_iter()
        .find(|n| ps.get(n).is_some())
        .ok_or_else(|| format!("the design-ESAL set {set} has no factor for a car"))?;
    let (car_esals, heavy_esals) = (si(ps, car)?, si(ps, heavy)?);
    if !(car_esals >= 0.0 && heavy_esals > car_esals) {
        return Err(format!("a heavy vehicle brings more ESALs ({heavy_esals}) than a car ({car_esals}), and a car none or some"));
    }
    Ok(((format!("{set}/{car}"), car_esals), (format!("{set}/{heavy}"), heavy_esals)))
}

/// How a left turn gives way on a permissive green: Fambro, Messer and Andersen's critical
/// gap and turn headway, from the set for an approach with a left-turn lane or without one.
/// The geometry picks the set, not a gameplay default. That a macro capacity model's two
/// headways serve as micro's and meso's rule is the engine's reading; the values come from the
/// pack.
pub fn left_turn_gap(pack: &Pack, with_left_turn_lane: bool) -> Result<(String, GapAcceptance), String> {
    let model = pack.models.iter().find(|m| m.node == FAMBRO_NODE).ok_or("pack has no Fambro permitted left-turn model")?;
    let (id, headway) = if with_left_turn_lane {
        ("with-left-turn-lane", "turn_headway_with_lane")
    } else {
        ("without-left-turn-lane", "turn_headway_without_lane")
    };
    let set = model.parameter_set(id).ok_or_else(|| format!("Fambro has no parameter set {id}"))?;
    Ok((id.to_owned(), GapAcceptance { critical_gap: si(set, "critical_gap")?, turn_headway: si(set, headway)? }))
}

/// The cell transmission model the game's meso tier runs, Daganzo's, which the pack must export
/// at meso. Its formulation's sending and receiving functions are sim-core's demand and supply.
pub fn meso_model(pack: &Pack) -> Result<&pack::Model, String> {
    let model = pack.models.iter().find(|m| m.node == CTM_NODE).ok_or("pack has no cell transmission model")?;
    if !model.fidelity.contains(&pack::Fidelity::Meso) {
        return Err(format!("{CTM_NODE} is not exported at meso"));
    }
    Ok(model)
}

/// How, by the gameplay default `meso-merge-shares`, a link that several movements feed shares
/// what its first cell can take: `in-proportion-to-offers`, each movement's p_k in Daganzo's
/// merge its share of what all offer. The pack's merge leaves p_k free; sim-core runs only this.
pub fn game_meso_merge_shares(defaults: &ChoicesFile) -> Result<String, String> {
    let (id, runs) = ("meso-merge-shares", "in-proportion-to-offers");
    let choice = defaults.get(id).and_then(|c| c.as_str()).ok_or_else(|| format!("gameplay-defaults.toml has no {id}"))?;
    if choice != runs {
        return Err(format!("{id} is {choice}; sim-core's meso merges only {runs}"));
    }
    Ok(choice.to_owned())
}

/// How, by the gameplay default `meso-lane-group-diverge`, a link's last cell sends to its
/// movements: `lane-group-share`, each group on its own and a held movement holding the others
/// in its group back by its share of that demand, where the pack's diverge holds the whole cell.
/// sim-core runs only this.
pub fn game_meso_lane_group_diverge(defaults: &ChoicesFile) -> Result<String, String> {
    let (id, runs) = ("meso-lane-group-diverge", "lane-group-share");
    let choice = defaults.get(id).and_then(|c| c.as_str()).ok_or_else(|| format!("gameplay-defaults.toml has no {id}"))?;
    if choice != runs {
        return Err(format!("{id} is {choice}; sim-core's meso diverges only by {runs}"));
    }
    Ok(choice.to_owned())
}

/// The flow–density curve the game's meso tier loads links with. The pack's cell transmission
/// model gives a wave-speed ratio and no free-flow speed, capacity or jam density, so that the
/// curve is the uniform equilibrium of the micro IDM set, not Daganzo's trapezoid, is the
/// gameplay default `meso-vehicle-flow-density`, not a corpus claim; the IDM values come from
/// the pack, through `micro-idm-parameter-set`, its v0 the speed drivers choose under `limit`
/// if one is given.
pub fn game_meso_flow_density(pack: &Pack, defaults: &ChoicesFile, limit: Option<SpeedLimit>) -> Result<(String, FlowDensity), String> {
    let id = "meso-vehicle-flow-density";
    let choice = defaults.get(id).and_then(|c| c.as_str()).ok_or_else(|| format!("gameplay-defaults.toml has no {id}"))?;
    if choice != "micro-idm-equilibrium" {
        return Err(format!("{id} is {choice}; sim-core builds a meso curve only from the micro IDM equilibrium"));
    }
    let (set, p) = game_micro_idm_under(pack, defaults, limit)?;
    Ok((set, FlowDensity::from_idm(&p)))
}

/// How the game's meso tier treats the amber: as micro's vehicles do, by the stop decision the
/// gameplay default `micro-stop-decision-set` names, so those too near the line to stop when it
/// comes on go through. That meso follows micro here is the gameplay default `meso-amber`, not
/// a corpus claim; δ and a come from the pack.
pub fn game_meso_amber(pack: &Pack, defaults: &ChoicesFile) -> Result<(String, StopDecision), String> {
    let id = "meso-amber";
    let choice = defaults.get(id).and_then(|c| c.as_str()).ok_or_else(|| format!("gameplay-defaults.toml has no {id}"))?;
    if choice != "micro-stop-decision" {
        return Err(format!("{id} is {choice}; sim-core's meso uses the amber only by the micro stop decision"));
    }
    game_stop_decision(pack, defaults)
}

/// What the game's meso tier charges a vehicle crossing into a link for reaching speed: the
/// seconds the micro IDM set loses accelerating on an empty road, as the gameplay default
/// `meso-start-up` names, not a corpus claim. `micro-idm-free-acceleration` accelerates by the
/// set's a; `micro-idm-free-start-acceleration` by its free-start a, as micro's queue heads
/// move off; `micro-idm-free-acceleration-with-slowing` by the set's a, and charges too what
/// the set loses slowing from v0 to the speed the vehicle leaves at behind a stand. The IDM
/// values come from the pack, through `micro-idm-parameter-set`, its v0 the speed drivers
/// choose under `limit` if one is given.
pub fn game_meso_start_up(pack: &Pack, defaults: &ChoicesFile, limit: Option<SpeedLimit>) -> Result<(String, StartUp), String> {
    let id = "meso-start-up";
    let choice = defaults.get(id).and_then(|c| c.as_str()).ok_or_else(|| format!("gameplay-defaults.toml has no {id}"))?;
    let (set, p) = game_micro_idm_under(pack, defaults, limit)?;
    match choice {
        "micro-idm-free-acceleration" => Ok((set, StartUp::from_idm(&p))),
        "micro-idm-free-acceleration-with-slowing" => Ok((set, StartUp::from_idm(&p).with_slowing(&p))),
        "micro-idm-free-start-acceleration" => {
            let (a, _) = game_micro_free_start(pack, defaults)?.ok_or_else(|| format!("{id} is {choice}, but IDM set {set} has no free-start a"))?;
            Ok((set, StartUp::from_idm(&IdmParams { a, ..p })))
        }
        _ => Err(format!(
            "{id} is {choice}; sim-core's meso charges a start only by the micro IDM set's free acceleration, from its a or its free-start a, the first with its slowing"
        )),
    }
}

/// What the game's meso tier charges a queue that stood at a red line for its head moving off
/// slower than the cars behind it, as the gameplay default `meso-head-lag` names, not a corpus
/// claim: `micro-idm-free-start-head` holds it back as a released queue of the micro IDM set
/// falls behind when its head moves off by the set's free-start a;
/// `micro-idm-free-start-head-against-capacity` as that queue falls behind one leaving at the
/// capacity of the curve `meso-vehicle-flow-density` names, carried past capacity as it falls;
/// `none` charges nothing. The IDM values come from the pack, through `micro-idm-parameter-set`,
/// its v0 the speed drivers choose under `limit` if one is given.
pub fn game_meso_head_lag(pack: &Pack, defaults: &ChoicesFile, limit: Option<SpeedLimit>) -> Result<Option<(String, HeadLag)>, String> {
    let id = "meso-head-lag";
    let choice = defaults.get(id).and_then(|c| c.as_str()).ok_or_else(|| format!("gameplay-defaults.toml has no {id}"))?;
    match choice {
        "none" => Ok(None),
        "micro-idm-free-start-head" => {
            let (set, p) = game_micro_idm_under(pack, defaults, limit)?;
            let (a, _) =
                game_micro_free_start(pack, defaults)?.ok_or_else(|| format!("{id} is {choice}, but IDM set {set} has no free-start a"))?;
            Ok(Some((set, HeadLag::from_idm(&p, a))))
        }
        "micro-idm-free-start-head-against-capacity" => {
            let (set, p) = game_micro_idm_under(pack, defaults, limit)?;
            let (a, _) =
                game_micro_free_start(pack, defaults)?.ok_or_else(|| format!("{id} is {choice}, but IDM set {set} has no free-start a"))?;
            let (_, fd) = game_meso_flow_density(pack, defaults, limit)?;
            Ok(Some((set, HeadLag::against_capacity(&p, a, fd.capacity()))))
        }
        _ => {
            Err(format!("{id} is {choice}; sim-core's meso holds a queue back only for the micro IDM set's free-start head, against its set's a or the curve's capacity, or not at all"))
        }
    }
}

/// What the game's meso tier charges each vehicle that stood queued at a red line, beside its
/// start, as the gameplay default `meso-stood-slowing` names, not a corpus claim:
/// `micro-idm-slowing-to-a-stand` charges what the micro IDM set loses slowing from v0 to a
/// stand on an empty road, as `StartUp::slowing_to_a_stand` reckons it; `none` charges nothing.
/// The IDM values come from the pack, through `micro-idm-parameter-set`, its v0 the speed
/// drivers choose under `limit` if one is given.
pub fn game_meso_stood_slowing(pack: &Pack, defaults: &ChoicesFile, limit: Option<SpeedLimit>) -> Result<Option<(String, f64)>, String> {
    let id = "meso-stood-slowing";
    let choice = defaults.get(id).and_then(|c| c.as_str()).ok_or_else(|| format!("gameplay-defaults.toml has no {id}"))?;
    match choice {
        "none" => Ok(None),
        "micro-idm-slowing-to-a-stand" => {
            let (set, p) = game_micro_idm_under(pack, defaults, limit)?;
            Ok(Some((set, StartUp::slowing_to_a_stand(&p))))
        }
        _ => {
            Err(format!("{id} is {choice}; sim-core's meso charges a stood queue only the micro IDM set's slowing to a stand, or nothing"))
        }
    }
}

/// The IDM set whose slowing behind a queue the game's meso tier charges each vehicle crossing
/// onto a link while a queue stands in its cells ahead of the first, as the gameplay default
/// `meso-approach-slowing` names, not a corpus claim: `micro-idm-slowing-back-from-a-stand`
/// charges what the micro IDM set loses slowing from v0 to a stand on an empty road until it is
/// within one of the link's cells of the stand, as `MesoSim::set_approach_slowing` reckons it;
/// `none` charges nothing. The IDM values come from the pack, through `micro-idm-parameter-set`,
/// its v0 the speed drivers choose under `limit` if one is given.
pub fn game_meso_approach_slowing(
    pack: &Pack,
    defaults: &ChoicesFile,
    limit: Option<SpeedLimit>,
) -> Result<Option<(String, IdmParams)>, String> {
    let id = "meso-approach-slowing";
    let choice = defaults.get(id).and_then(|c| c.as_str()).ok_or_else(|| format!("gameplay-defaults.toml has no {id}"))?;
    match choice {
        "none" => Ok(None),
        "micro-idm-slowing-back-from-a-stand" => game_micro_idm_under(pack, defaults, limit).map(Some),
        _ => Err(format!(
            "{id} is {choice}; sim-core's meso charges a slowing behind a queue only from the micro IDM set's slowing back from a stand, or nothing"
        )),
    }
}

/// Whether the game's meso tier charges a vehicle crossing on a movement that gives way the
/// wait for its gap, as the gameplay default `meso-giving-way-delay` names, not a corpus claim:
/// `adams-lone-driver` charges Adams' delay for a driver with no one queued ahead at the flow it
/// gives way to, by the movement's own critical gap; `none` charges nothing below capacity. The
/// assignment over meso's movements charges what meso does.
pub fn game_meso_giving_way_delay(defaults: &ChoicesFile) -> Result<bool, String> {
    let id = "meso-giving-way-delay";
    let choice = defaults.get(id).and_then(|c| c.as_str()).ok_or_else(|| format!("gameplay-defaults.toml has no {id}"))?;
    match choice {
        "none" => Ok(false),
        "adams-lone-driver" => Ok(true),
        _ => Err(format!("{id} is {choice}; sim-core's meso charges a vehicle giving way only Adams' delay for a lone driver, or nothing")),
    }
}

/// How the game's macro tier routes trips: to user equilibrium, as the gameplay default
/// `macro-assignment` names, on BPR arcs whose capacity is meso's for each movement's lanes and
/// green, as `macro-movement-capacity` names. Both are the engine's; a and b come from the pack's
/// one BPR set. What an arc with a line is charged for it is [`game_control_delay`]'s.
pub fn game_assignment(pack: &Pack, defaults: &ChoicesFile) -> Result<(String, Bpr), String> {
    for (id, runs) in [("macro-assignment", "user-equilibrium"), ("macro-movement-capacity", "meso-curve-while-open")] {
        let choice = defaults.get(id).and_then(|c| c.as_str()).ok_or_else(|| format!("gameplay-defaults.toml has no {id}"))?;
        if choice != runs {
            return Err(format!("{id} is {choice}; sim-core runs only {runs}"));
        }
    }
    let model = pack.models.iter().find(|m| m.node == BPR_NODE).ok_or("pack has no BPR model")?;
    let [set] = &model.parameter_sets[..] else {
        return Err(format!("BPR has {} parameter sets; a gameplay default must pick one", model.parameter_sets.len()));
    };
    Ok((set.id.clone(), bpr(set)?))
}

/// What the game's macro tier charges an arc with a line for it, as the gameplay default
/// `macro-red-wait` names: `lone-driver-uniform-arrival` a lone driver's mean wait at its red on
/// top of its BPR time, and none here; `hcm-control-delay` the HCM 2000 control delay at the
/// arc's own flow in place of BPR's slowing, with k, I and T from the pack's arrival-type-3 set,
/// k for a pretimed signal and I for an isolated one. The pick is the engine's. Either way the
/// uniform term is sim-core's with a1 ½ and a progression factor of 1, the lone driver's wait at
/// no flow, so the binding refuses a pack whose arrival-type-3 set gives other values.
pub fn game_control_delay(pack: &Pack, defaults: &ChoicesFile) -> Result<Option<(String, ControlDelay)>, String> {
    let id = "macro-red-wait";
    let choice = defaults.get(id).and_then(|c| c.as_str()).ok_or_else(|| format!("gameplay-defaults.toml has no {id}"))?;
    let hcm = pack.models.iter().find(|m| m.node == HCM_CONTROL_DELAY_NODE).ok_or("pack has no HCM control delay model")?;
    let set = hcm.parameter_set("arrival-type-3").ok_or("the HCM control delay has no arrival-type-3 set")?;
    let (a1, f_pa, r_p) = (si(set, "uniform_delay_coefficient")?, si(set, "f_pa_at_3")?, si(set, "platoon_ratio_at_3")?);
    if (a1, f_pa, r_p) != (0.5, 1.0, 1.0) {
        return Err(format!(
            "the HCM control delay's arrival-type-3 set gives a1 {a1}, f_PA {f_pa} and R_p {r_p}; sim-core's red wait charges a1 ½ and a progression factor of 1"
        ));
    }
    match choice {
        "lone-driver-uniform-arrival" => Ok(None),
        "hcm-control-delay" => Ok(Some((
            set.id.clone(),
            ControlDelay {
                k: si(set, "k_pretimed")?,
                filtering: si(set, "upstream_filtering_isolated")?,
                period: si(set, "analysis_period")?,
            },
        ))),
        _ => Err(format!("{id} is {choice}; sim-core charges at a line only a lone driver's wait or the HCM control delay")),
    }
}

/// How the game's macro tier prices a signalled movement across a crosswalk, as the gameplay
/// default `macro-pedestrian-turns` names: `hcm-2000` scales its capacity by the HCM 2000
/// pedestrian adjustment for permitted turns, with the pack's `hcm-2000` set; `none` takes nothing
/// for pedestrians. The game has no bicycles, so the set's bicycle values are not read. The pick,
/// and how a movement's walkers and shares are reckoned, are the engine's.
pub fn game_pedestrian_turns(pack: &Pack, defaults: &ChoicesFile) -> Result<Option<(String, PedestrianTurns)>, String> {
    let id = "macro-pedestrian-turns";
    let choice = defaults.get(id).and_then(|c| c.as_str()).ok_or_else(|| format!("gameplay-defaults.toml has no {id}"))?;
    match choice {
        "none" => Ok(None),
        "hcm-2000" => {
            let model =
                pack.models.iter().find(|m| m.node == HCM_PEDESTRIAN_TURN_NODE).ok_or("pack has no HCM pedestrian turn adjustment")?;
            let set = model.parameter_set("hcm-2000").ok_or("the HCM pedestrian turn adjustment has no hcm-2000 set")?;
            Ok(Some((
                set.id.clone(),
                PedestrianTurns {
                    occupancy_time_low: si(set, "occupancy_time_low")?,
                    occupancy_time_high: si(set, "occupancy_time_high")?,
                    occupancy_intercept_high: si(set, "occupancy_intercept_high")?,
                    flow_break: si(set, "pedestrian_flow_break")?,
                    flow_cap: si(set, "pedestrian_flow_cap")?,
                    queue_weight: si(set, "queue_weight")?,
                    receiving_lane_factor: si(set, "receiving_lane_factor")?,
                    screening_time: si(set, "screening_time")?,
                    floor_right: si(set, "floor_right")?,
                    floor_left: si(set, "floor_left")?,
                },
            )))
        }
        _ => Err(format!("{id} is {choice}; sim-core prices a turn across a crosswalk only by hcm-2000 or not at all")),
    }
}

/// Where the game's trips go, as [`game_trip_distribution`] reads it: the `<set>/<purpose>` of
/// NCHRP 365's gamma friction factor it picks, its b and its c per second, and the share of the
/// busiest hour's block-to-block trips a pass of the feedback with assignment must move less than
/// for the times to have settled, and whether the table is then balanced to what each end
/// draws too, the doubly constrained form, or left holding what each end sends alone.
#[derive(Debug, Clone, PartialEq)]
pub struct TripDistribution {
    pub picked: String,
    pub b: f64,
    pub c: f64,
    pub settled: f64,
    pub doubly: bool,
}

/// Where the game's trips go: NCHRP 365's gravity model, singly constrained, its gamma friction
/// factor that of the trip purpose the gameplay default `macro-trip-distribution` picks from the
/// set travel-demand's pack exports, and the times it reads fed back from assignment until a pass
/// moves less than the share gameplay default `trip-distribution-feedback` gives. The form is
/// gameplay default `macro-trip-distribution-form`'s: singly constrained, each end's trips
/// holding what it sends, or doubly constrained, the table then balanced to what each end
/// attracts as NCHRP 365 balances it, by the Fratar method ([`sim_core::trips::balance`]).
/// Refuses any other form.
pub fn game_trip_distribution(td: &Pack, defaults: &ChoicesFile) -> Result<TripDistribution, String> {
    let get = |id: &str| defaults.get(id).ok_or_else(|| format!("gameplay-defaults.toml has no {id}"));
    let id = "macro-trip-distribution-form";
    let doubly = match get(id)?.as_str() {
        Some("singly-constrained") => false,
        Some("doubly-constrained") => true,
        other => return Err(format!("{id} is {other:?}; sim-core runs singly-constrained and doubly-constrained")),
    };
    let id = "macro-trip-distribution";
    let c = get(id)?;
    if c.gap_kind != pack::defaults::GapKind::Selection {
        return Err(format!("{id} must be a gap of kind Selection"));
    }
    let purpose = match c.as_str() {
        Some("home-based-work") => "hbw",
        Some("home-based-other") => "hbo",
        Some("non-home-based") => "nhb",
        other => return Err(format!("{id} is {other:?}; NCHRP 365 gives home-based-work, home-based-other and non-home-based")),
    };
    let model = td.models.iter().find(|m| m.node == NCHRP_365_GRAVITY_NODE).ok_or("pack has no NCHRP 365 gravity model")?;
    let (b, cc) = (format!("{purpose}_b"), format!("{purpose}_c"));
    let set = carrying(model, &[&b, &cc])?;
    let id = "trip-distribution-feedback";
    let settled = match get(id)?.as_f64() {
        Some(v) if v > 0.0 && v < 1.0 => v,
        _ => return Err(format!("{id} must be a share between 0 and 1")),
    };
    Ok(TripDistribution { picked: format!("{}/{purpose}", set.id), b: si(set, &b)?, c: si(set, &cc)?, settled, doubly })
}

/// When the trips of each of `land_uses`, by ITE code, start: the hourly shares in the set of
/// ITE's vehicle time-of-day model that the gameplay default `macro-demand-profile` names, and
/// for a land use that set has no shares for, the start-time distribution's set and purpose
/// that `macro-demand-profile-without-ite-shares` names, as `<set>/<purpose>`. The picks are
/// the engine's; the shares come from land-use-activity's pack. The id says which land uses
/// took which.
pub fn game_demand_profiles(
    pack: &Pack,
    defaults: &ChoicesFile,
    land_uses: &[&str],
) -> Result<(String, Vec<(String, StartTimeProfile)>), String> {
    let pick = |id: &str| defaults.get(id).and_then(|c| c.as_str()).ok_or_else(|| format!("gameplay-defaults.toml has no {id}"));
    let set = pick("macro-demand-profile")?;
    let model = pack.models.iter().find(|m| m.node == ITE_TIME_OF_DAY_NODE).ok_or("pack has no ITE vehicle time-of-day model")?;
    let ite = model.parameter_set(set).ok_or_else(|| format!("the ITE vehicle time-of-day model has no parameter set {set}"))?;
    let other = pick("macro-demand-profile-without-ite-shares")?;
    let (other_set, purpose) = other.split_once('/').ok_or("macro-demand-profile-without-ite-shares must be <set>/<purpose>")?;
    let (mut with, mut without, mut profiles) = (Vec::new(), Vec::new(), Vec::new());
    for &code in land_uses {
        let profile = if ite.get(&format!("s_{code}_h00")).is_some() {
            with.push(code);
            start_time_profile(ite, code)?
        } else {
            let model = pack.models.iter().find(|m| m.node == START_TIME_NODE).ok_or("pack has no start-time distribution")?;
            let ps =
                model.parameter_set(other_set).ok_or_else(|| format!("the start-time distribution has no parameter set {other_set}"))?;
            without.push(code);
            start_time_profile(ps, purpose)?
        };
        profiles.push((code.to_owned(), profile));
    }
    let mut id = format!("{set} for {}", with.join(", "));
    if !without.is_empty() {
        id += &format!("; {other} for {}", without.join(", "));
    }
    Ok((id, profiles))
}

/// A weekday-daily ITE rate, `r_<land use>_weekday_daily`, as the land use's code and its rate.
/// The intensity is the rate's unit's: dwellings, or m² of gross floor or leasable area.
pub fn ite_daily_rate(set: &ParameterSet, name: &str) -> Result<(String, TripRate), String> {
    let code = name
        .strip_prefix("r_")
        .and_then(|n| n.strip_suffix("_weekday_daily"))
        .ok_or_else(|| format!("{name} is not a weekday-daily rate, r_<land use>_weekday_daily"))?;
    Ok((code.to_owned(), TripRate { intensity: intensity(set, name)?, daily: si(set, name)? }))
}

/// What an ITE rate counts a site's size in, by its unit.
fn intensity(set: &ParameterSet, name: &str) -> Result<Intensity, String> {
    let p = set.get(name).ok_or_else(|| format!("parameter set {} has no {name}", set.id))?;
    match p.unit {
        Unit::PerDwellingUnit => Ok(Intensity::Dwellings),
        Unit::PerThousandSquareFeetGfa => Ok(Intensity::FloorArea),
        Unit::PerThousandSquareFeetGla => Ok(Intensity::LeasableArea),
        u => Err(format!("{}/{name} is per {u:?}, not per dwelling or area", set.id)),
    }
}

/// How a block's trips divide among its kerbs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum KerbSplit {
    /// An equal share on each kerb, a quarter on a whole grid block: a city's until the game
    /// sets the split, and the game's until the kerb-split probe measured frontage.
    #[default]
    Equal,
    /// Each kerb its length's share of the sum of the block's kerbs: the game's.
    Frontage,
}

/// How the game divides a block's trips among its kerbs, by the gameplay default `kerb-split`:
/// `frontage`, the game's, or `equal`, kept for comparison. No corpus says where a use's
/// vehicles meet the street, so the entry must be a gap of kind Absent.
pub fn game_kerb_split(defaults: &ChoicesFile) -> Result<KerbSplit, String> {
    let id = "kerb-split";
    let c = defaults.get(id).ok_or_else(|| format!("gameplay-defaults.toml has no {id}"))?;
    if c.gap_kind != pack::defaults::GapKind::Absent {
        return Err(format!("{id} must be a gap of kind Absent"));
    }
    match c.as_str() {
        Some("equal") => Ok(KerbSplit::Equal),
        Some("frontage") => Ok(KerbSplit::Frontage),
        other => Err(format!("{id} is {other:?}; a block's trips divide among its kerbs by equal or frontage only")),
    }
}

/// How many trips the game's sites make: the ITE weekday-daily rates the gameplay default
/// `macro-trip-generation-rates` names, each as `<set>/<parameter>`, by land use. The picks
/// are the engine's; the rates come from land-use-activity's pack. Two picks for one land use
/// are refused.
pub fn game_trip_generation(pack: &Pack, defaults: &ChoicesFile) -> Result<(String, Vec<(String, TripRate)>), String> {
    let id = "macro-trip-generation-rates";
    let picks = defaults.get(id).and_then(|c| c.value.as_array()).ok_or_else(|| format!("gameplay-defaults.toml has no {id} list"))?;
    let model = pack.models.iter().find(|m| m.node == ITE_NODE).ok_or("pack has no ITE average-rate method")?;
    let mut names = Vec::new();
    let mut rates: Vec<(String, TripRate)> = Vec::new();
    for pick in picks {
        let pick = pick.as_str().ok_or_else(|| format!("{id} lists <set>/<parameter> strings"))?;
        let (set, name) = pick.split_once('/').ok_or_else(|| format!("{id}: {pick} must be <set>/<parameter>"))?;
        let ps = model.parameter_set(set).ok_or_else(|| format!("the ITE average-rate method has no parameter set {set}"))?;
        let (code, rate) = ite_daily_rate(ps, name)?;
        if rates.iter().any(|(c, _)| *c == code) {
            return Err(format!("{id} picks two rates for land use {code}"));
        }
        names.push(pick);
        rates.push((code, rate));
    }
    Ok((names.join(", "), rates))
}
