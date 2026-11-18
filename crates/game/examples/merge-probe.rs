//! How often micro reads a vehicle at a junction as following one that came onto the lane after
//! from another approach, and what that reading asks. Two lanes into one exit lane merge there;
//! a vehicle at its line whose exit lane holds one just arrived from another approach reads it
//! as its leader at the lane's start, and the IDM, with no bound on deceleration, asks of it
//! whatever a gap near zero at its speed makes: the braking peak the heavy-driver probe prints
//! under the semitrailer.
//!
//! Three readings of the starter city from its busiest hour for some minutes, with the game's
//! walkers, under each heavy driver the heavy-driver probe reads. First, a census of the
//! streets: every pair of lanes from different links that enter one exit lane, by control,
//! whether one gives way to the other, and whether both may enter in one green — the pairs with
//! no rule between them are where a merge is read as following. Second, each step's
//! across-approach leaders: how many, how far the vehicle was from its line, under what control
//! and movements, standing or moving, the gap read, the deceleration the IDM asks at that gap
//! against the deceleration the step applied, and how long a vehicle stands with such a leader.
//! Third, the merges themselves: each entry onto a lane within some seconds of the last entry
//! onto it from another link, with the time from the first's rear clearing the lane's start to
//! the second's front crossing it, by control and movements — a post-encroachment time at the
//! merge, which the builder names no conflict point for at a signal.
//!
//! A leader is read as from another approach by the lane its front last crossed, which a lane
//! change on the exit link does not reset: a reading far from the line is mostly of a vehicle
//! that entered on a neighbouring lane and changed over, and only those at the line are the
//! merge the peak comes from.
//!
//! A probe; output is evidence about the engine, never about cities. Nothing here changes what
//! the game plays by.
//!
//!     cargo run --release -p game --example merge-probe -- [minutes]

use std::collections::{BTreeMap, BTreeSet, HashMap};

use game::{
    busiest_hour, FleetDefaults, Game, HeavyComparatorDefaults, MacroDefaults, MesoDefaults, MicroDefaults, PedestrianDefaults,
    StarterCity, LENS_MAX_SPEED, MICRO_STEP,
};
use sim_core::idm::IdmParams;
use sim_core::micro::{Hardest, MicroSim};
use sim_core::network::{LaneGraph, LaneId, LinkId};

/// Two entries onto one lane within this of each other are read as one merge, s.
const MERGE_WINDOW: f64 = 5.0;
/// Standing, m/s.
const STANDING: f64 = 0.5;
/// A vehicle within this of its lane's end is at its line, m: about a jam distance.
const AT_LINE: f64 = 3.0;
/// MOBIL's safe braking in the game's default and twice it, m/s², and a reading far past any
/// physical one.
const B_SAFE: f64 = 4.0;
const HARD: f64 = 8.0;
const ABSURD: f64 = 100.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Turn {
    Through,
    Left,
    Right,
}

impl Turn {
    fn name(self) -> &'static str {
        match self {
            Turn::Through => "through",
            Turn::Left => "left",
            Turn::Right => "right",
        }
    }
}

/// `a`, radians, wrapped into (−π, π].
fn wrap(a: f64) -> f64 {
    use std::f64::consts::{PI, TAU};
    let a = a.rem_euclid(TAU);
    if a > PI {
        a - TAU
    } else {
        a
    }
}

/// The bearing of `link`, radians anticlockwise from east.
fn bearing(g: &LaneGraph, link: LinkId) -> f64 {
    let (a, b) = (g.junction(g.link(link).from).position, g.junction(g.link(link).to).position);
    (b[1] - a[1]).atan2(b[0] - a[0])
}

/// The turn from lane `from` onto lane `to`, as the city's builder reads one: within 45° of
/// straight on is through, further anticlockwise left, further clockwise right.
fn turn(g: &LaneGraph, from: LaneId, to: LaneId) -> Turn {
    let d = wrap(bearing(g, g.lane(to).link) - bearing(g, g.lane(from).link));
    if d.abs() < std::f64::consts::FRAC_PI_4 - 1e-9 {
        Turn::Through
    } else if d > 0.0 {
        Turn::Left
    } else {
        Turn::Right
    }
}

/// Whether the lines of lanes `a` and `b` are ever green together, read at tenths of a second
/// over the longer cycle; true where either has no line.
fn green_together(m: &MicroSim, a: LaneId, b: LaneId) -> bool {
    match (m.stop_line(a), m.stop_line(b)) {
        (Some(x), Some(y)) => {
            let cycle = x.cycle.max(y.cycle);
            (0..(cycle * 10.0) as usize).any(|i| {
                let t = i as f64 / 10.0;
                x.is_green(t) && y.is_green(t)
            })
        }
        _ => true,
    }
}

fn control(m: &MicroSim, lane: LaneId) -> &'static str {
    if m.stop_line(lane).is_some() {
        "signal"
    } else {
        "give-way"
    }
}

fn controls(m: &MicroSim, a: LaneId, b: LaneId) -> String {
    let (ca, cb) = (control(m, a), control(m, b));
    if ca == cb {
        ca.to_string()
    } else {
        "mixed".to_string()
    }
}

/// Whether `a` gives way to `b`'s lane, by the yields set on it.
fn yields(m: &MicroSim, a: LaneId, b: LaneId) -> bool {
    m.yields_to(a).is_some_and(|(to, _)| to.contains(&b))
}

/// The rule between a vehicle's lane `own` and the lane `other` its leader came from.
fn rule(m: &MicroSim, own: LaneId, other: LaneId) -> &'static str {
    if yields(m, own, other) {
        "gives way"
    } else if yields(m, other, own) {
        "given way to"
    } else {
        "none"
    }
}

/// One pairing of lanes from different links, as the tables sort them.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
struct PairKind {
    control: String,
    movements: String,
    rule: &'static str,
}

fn census(m: &MicroSim) -> BTreeMap<PairKind, usize> {
    let g = m.graph();
    let mut into: Vec<Vec<LaneId>> = vec![Vec::new(); g.lane_count()];
    for i in 0..g.lane_count() {
        for &s in g.successors(LaneId(i)) {
            into[s.0].push(LaneId(i));
        }
    }
    let mut out = BTreeMap::new();
    for (exit, ins) in into.iter().enumerate() {
        let exit = LaneId(exit);
        for (i, &a) in ins.iter().enumerate() {
            for &b in &ins[i + 1..] {
                if g.lane(a).link == g.lane(b).link {
                    continue;
                }
                let mut moves = [turn(g, a, exit), turn(g, b, exit)];
                moves.sort();
                let movements = format!("{} + {}", moves[0].name(), moves[1].name());
                let rule = if yields(m, a, b) || yields(m, b, a) {
                    "one gives way"
                } else if !green_together(m, a, b) {
                    "never green together"
                } else {
                    "none"
                };
                *out.entry(PairKind { control: controls(m, a, b), movements, rule }).or_insert(0) += 1;
            }
        }
    }
    out
}

/// What one across-approach reading asked and got.
struct Reading {
    kind: PairKind,
    /// How far the vehicle's front was from its lane's end when it read, m.
    dist: f64,
    standing: bool,
    gap: f64,
    asked: f64,
    applied: f64,
    heavy: bool,
    t: f64,
}

/// One merge: the second entry onto a lane after the first from another link.
struct Merge {
    kind: PairKind,
    /// Time between entries, s, and when the second entered.
    between: f64,
    at: f64,
    /// From the first's rear clearing the lane's start to the second's front crossing it, s;
    /// at or under zero where the second entered under the first's hanging rear.
    pet: Option<f64>,
}

/// One gap under the follower's s0, as micro records them, by where the leader was: on the
/// follower's own lane; gone on from it with its rear hanging back over the junction; come onto
/// the lane after from another approach; or elsewhere.
struct CloseGap {
    class: &'static str,
    gap: f64,
    asked: f64,
    applied: f64,
    standing: bool,
    dist: f64,
    heavy: bool,
    t: f64,
}

/// One step's hardest asked braking, with the time, how far the vehicle was from its lane's
/// end at the step's start, whether it is heavy, and what ends its lane as that step started:
/// "red", "green", "give-way" or "none".
struct Hard {
    t: f64,
    dist: f64,
    h: Hardest,
    heavy: bool,
    line: &'static str,
}

/// What one run read.
struct Drove {
    readings: Vec<Reading>,
    close: Vec<CloseGap>,
    /// Each step's hardest asked braking.
    hardest: Vec<Hard>,
    /// Readings with the leader more than one lane on, not kept.
    beyond: usize,
    /// Spells standing with an across leader, s.
    stood: Vec<f64>,
    merges: Vec<Merge>,
    max_braking: f64,
    max_braking_applied: f64,
    min_gap: f64,
    /// Passes of the builder's conflict points, the least PET, and the passes under 5 s.
    conflicts: (usize, f64, usize),
}

fn quantile(xs: &mut [f64], q: f64) -> f64 {
    if xs.is_empty() {
        return f64::NAN;
    }
    xs.sort_by(|a, b| a.total_cmp(b));
    xs[((xs.len() - 1) as f64 * q).round() as usize]
}

fn max_of(xs: impl Iterator<Item = f64>) -> f64 {
    xs.fold(f64::NEG_INFINITY, f64::max)
}

fn min_of(xs: impl Iterator<Item = f64>) -> f64 {
    xs.fold(f64::INFINITY, f64::min)
}

fn drive(root: &std::path::Path, city: &StarterCity, fleet: Option<&FleetDefaults>, minutes: f64) -> Result<Drove, String> {
    let (micro_d, meso_d, macro_d) = (MicroDefaults::load(root)?, MesoDefaults::load(root)?, MacroDefaults::load(root)?);
    let mut g = Game::new(city, micro_d, &meso_d, &macro_d);
    if let Some(fleet) = fleet {
        g.set_fleet(fleet, &macro_d);
    }
    g.set_walkers(&PedestrianDefaults::load(root)?)?;
    g.set_speed(LENS_MAX_SPEED);
    let dt = MICRO_STEP;
    let steps = (minutes * 60.0 / dt).round() as usize;
    // Per vehicle: its speed, lane and position at the last step end, so a reading made at this
    // step's start is judged where and at the speed it was read.
    let mut prev: HashMap<u64, (f64, LaneId, f64)> = HashMap::new();
    let mut readings: Vec<Reading> = Vec::new();
    let mut close: Vec<CloseGap> = Vec::new();
    let mut hardest: Vec<Hard> = Vec::new();
    let mut beyond = 0usize;
    let mut standing_since: HashMap<u64, f64> = HashMap::new();
    let mut stood: Vec<f64> = Vec::new();
    // Per lane, the last entry onto it: time, vehicle, lane it came from, and when its rear
    // cleared the start, once known.
    let mut last_entry: HashMap<LaneId, (f64, u64, LaneId, Option<f64>)> = HashMap::new();
    let mut pending_clear: Vec<(u64, LaneId)> = Vec::new();
    let mut merges: Vec<(Merge, Option<(u64, LaneId)>)> = Vec::new();
    for _ in 1..=steps {
        g.frame(dt / LENS_MAX_SPEED);
        let m = g.lens().micro();
        let graph = m.graph();
        let t = m.time();
        let now: HashMap<u64, (f64, LaneId, f64)> = m.vehicles().iter().map(|v| (v.id, (v.v, v.lane, v.s))).collect();
        let mut seen_standing: Vec<u64> = Vec::new();
        for &(id, lid, gap, k) in m.across_leaders() {
            if k > 0 {
                beyond += 1;
                continue;
            }
            let (Some(v), Some(l)) = (m.vehicle(id), m.vehicle(lid)) else { continue };
            let (v0, lane, s0) = prev.get(&id).copied().unwrap_or((v.v, v.lane, v.s));
            let (l0, ..) = prev.get(&lid).copied().unwrap_or((l.v, l.lane, l.s));
            let Some(lfrom) = l.from() else { continue };
            let (own, leader) = (turn(graph, lane, l.lane), turn(graph, lfrom, l.lane));
            let kind = PairKind {
                control: controls(m, lane, lfrom),
                movements: format!("{} after {}", own.name(), leader.name()),
                rule: rule(m, lane, lfrom),
            };
            let asked = -v.driver().acceleration(v0, gap.max(1e-3), l0);
            let applied = (v0 - v.v) / dt;
            let standing = v0 < STANDING;
            if standing {
                seen_standing.push(id);
                standing_since.entry(id).or_insert(t - dt);
            }
            let dist = graph.lane_length(lane) - s0;
            readings.push(Reading { kind, dist, standing, gap, asked, applied, heavy: v.heavy(), t });
        }
        if let Some(h) = m.hardest_asked() {
            let (dist, line) = prev.get(&h.vehicle).map_or((f64::NAN, "none"), |&(_, lane, s0)| {
                let line = match m.stop_line(lane) {
                    Some(l) if l.is_green(t - dt) => "green",
                    Some(_) => "red",
                    None if m.yields_to(lane).is_some() => "give-way",
                    None => "none",
                };
                (graph.lane_length(lane) - s0, line)
            });
            let heavy = m.vehicle(h.vehicle).is_some_and(|v| v.heavy());
            hardest.push(Hard { t, dist, h, heavy, line });
        }
        for &(id, lid, gap) in m.close_gaps() {
            let (Some(v), Some(l)) = (m.vehicle(id), m.vehicle(lid)) else { continue };
            let (v0, lane, s0) = prev.get(&id).copied().unwrap_or((v.v, v.lane, v.s));
            let (l0, llane, _) = prev.get(&lid).copied().unwrap_or((l.v, l.lane, l.s));
            let class = if m.across_leaders().iter().any(|&(a, b, _, _)| a == id && b == lid) {
                "across approach"
            } else if llane == lane {
                "same lane"
            } else if l.from() == Some(lane) {
                "hanging rear from own lane"
            } else {
                "other"
            };
            close.push(CloseGap {
                class,
                gap,
                asked: -v.driver().acceleration(v0, gap.max(1e-3), l0),
                applied: (v0 - v.v) / dt,
                standing: v0 < STANDING,
                dist: graph.lane_length(lane) - s0,
                heavy: v.heavy(),
                t,
            });
        }
        standing_since.retain(|id, since| {
            if seen_standing.contains(id) {
                true
            } else {
                stood.push(t - dt - *since);
                false
            }
        });
        // Rears clearing a lane's start, and entries onto a lane from another link.
        pending_clear.retain(|&(id, lane)| match m.vehicle(id) {
            Some(v) if v.lane == lane && v.s - v.driver().length < 0.0 => true,
            _ => {
                if let Some(e) = last_entry.get_mut(&lane).filter(|e| e.1 == id) {
                    e.3 = Some(t);
                }
                for (merge, first) in merges.iter_mut() {
                    if *first == Some((id, lane)) {
                        merge.pet = Some(merge.at - t);
                        *first = None;
                    }
                }
                false
            }
        });
        for v in m.vehicles() {
            let Some(&(_, before, _)) = prev.get(&v.id) else { continue };
            if before == v.lane || graph.lane(before).link == graph.lane(v.lane).link {
                continue;
            }
            if let Some(&(t1, id1, from1, cleared)) = last_entry.get(&v.lane) {
                if graph.lane(from1).link != graph.lane(before).link && t - t1 <= MERGE_WINDOW {
                    let (second, first) = (turn(graph, before, v.lane), turn(graph, from1, v.lane));
                    let kind = PairKind {
                        control: controls(m, before, from1),
                        movements: format!("{} after {}", second.name(), first.name()),
                        rule: rule(m, before, from1),
                    };
                    let between = t - t1;
                    match cleared {
                        Some(c) => merges.push((Merge { kind, between, at: t, pet: Some(t - c) }, None)),
                        None => merges.push((Merge { kind, between, at: t, pet: None }, Some((id1, v.lane)))),
                    }
                }
            }
            last_entry.insert(v.lane, (t, v.id, before, None));
            pending_clear.push((v.id, v.lane));
        }
        prev = now;
    }
    let log = g.lens().micro().log();
    stood.extend(standing_since.values().map(|&since| minutes * 60.0 - since));
    let pets: Vec<f64> = log.conflicts.iter().map(|c| c.pet).collect();
    Ok(Drove {
        readings,
        close,
        hardest,
        beyond,
        stood,
        merges: merges.into_iter().map(|(m, _)| m).collect(),
        max_braking: log.max_braking,
        max_braking_applied: log.max_braking_applied,
        min_gap: log.min_gap,
        conflicts: (pets.len(), min_of(pets.iter().cloned()), pets.iter().filter(|&&p| p < 5.0).count()),
    })
}

/// The by-kind table of some readings, and their distribution.
fn detail(d: &Drove, at_line: bool) {
    let rs: Vec<&Reading> = d.readings.iter().filter(|r| !at_line || r.dist <= AT_LINE).collect();
    let mut by_kind: BTreeMap<PairKind, Vec<&Reading>> = BTreeMap::new();
    for r in &rs {
        by_kind.entry(r.kind.clone()).or_default().push(r);
    }
    println!(
        "{:<10} {:<22} {:<13} {:>8} {:>8} {:>8} {:>9} {:>9} {:>7} {:>5} {:>5} {:>8}",
        "control", "movements", "rule", "readings", "standing", "gap min", "asked med", "asked max", ">b_safe", ">8", ">100", "appl max"
    );
    for (k, rs) in &by_kind {
        let mut asked: Vec<f64> = rs.iter().map(|r| r.asked).collect();
        println!(
            "{:<10} {:<22} {:<13} {:>8} {:>8} {:>8.3} {:>9.3} {:>9.3e} {:>7} {:>5} {:>5} {:>8.3}",
            k.control,
            k.movements,
            k.rule,
            rs.len(),
            rs.iter().filter(|r| r.standing).count(),
            min_of(rs.iter().map(|r| r.gap)),
            quantile(&mut asked, 0.5),
            max_of(asked.iter().cloned()),
            asked.iter().filter(|&&a| a > B_SAFE).count(),
            asked.iter().filter(|&&a| a > HARD).count(),
            asked.iter().filter(|&&a| a > ABSURD).count(),
            max_of(rs.iter().map(|r| r.applied)),
        );
    }
    let mut asked: Vec<f64> = rs.iter().map(|r| r.asked).collect();
    let mut applied: Vec<f64> = rs.iter().map(|r| r.applied).collect();
    let mut gaps: Vec<f64> = rs.iter().map(|r| r.gap).collect();
    println!(
        "  {} readings, {} standing; gap median {:.3} min {:.3}; asked median {:.3} p90 {:.3} p99 {:.3} max {:.3e}; applied median {:.3} p90 {:.3} p99 {:.3} max {:.3}, over b_safe {}, over 8 {}",
        rs.len(),
        rs.iter().filter(|r| r.standing).count(),
        quantile(&mut gaps, 0.5),
        gaps.first().copied().unwrap_or(f64::NAN),
        quantile(&mut asked, 0.5),
        quantile(&mut asked, 0.9),
        quantile(&mut asked, 0.99),
        asked.last().copied().unwrap_or(f64::NAN),
        quantile(&mut applied, 0.5),
        quantile(&mut applied, 0.9),
        quantile(&mut applied, 0.99),
        applied.last().copied().unwrap_or(f64::NAN),
        applied.iter().filter(|&&a| a > B_SAFE).count(),
        applied.iter().filter(|&&a| a > HARD).count(),
    );
    if let Some(peak) = rs.iter().max_by(|a, b| a.asked.total_cmp(&b.asked)) {
        println!(
            "  hardest asked: {:.3e} m/s² at t {:.2} s, {} {} ({}), {:.3} m from its line, gap {:.4} m, {}{}, applied {:.3}",
            peak.asked,
            peak.t,
            peak.kind.control,
            peak.kind.movements,
            peak.kind.rule,
            peak.dist,
            peak.gap,
            if peak.standing { "standing" } else { "moving" },
            if peak.heavy { ", heavy" } else { "" },
            peak.applied
        );
    }
}

/// The gaps under s0 by where the leader was, and the hardest asked.
fn close_table(d: &Drove) {
    let mut by_class: BTreeMap<&str, Vec<&CloseGap>> = BTreeMap::new();
    for c in &d.close {
        by_class.entry(c.class).or_default().push(c);
    }
    println!(
        "{:<28} {:>8} {:>8} {:>8} {:>9} {:>9} {:>7} {:>5} {:>5} {:>8}",
        "leader", "gaps<s0", "standing", "gap min", "asked med", "asked max", ">b_safe", ">8", ">100", "appl max"
    );
    for (class, cs) in &by_class {
        let mut asked: Vec<f64> = cs.iter().map(|c| c.asked).collect();
        println!(
            "{:<28} {:>8} {:>8} {:>8.3} {:>9.3} {:>9.3e} {:>7} {:>5} {:>5} {:>8.3}",
            class,
            cs.len(),
            cs.iter().filter(|c| c.standing).count(),
            min_of(cs.iter().map(|c| c.gap)),
            quantile(&mut asked, 0.5),
            max_of(asked.iter().cloned()),
            asked.iter().filter(|&&a| a > B_SAFE).count(),
            asked.iter().filter(|&&a| a > HARD).count(),
            asked.iter().filter(|&&a| a > ABSURD).count(),
            max_of(cs.iter().map(|c| c.applied)),
        );
    }
    if let Some(peak) = d.close.iter().max_by(|a, b| a.asked.total_cmp(&b.asked)) {
        println!(
            "  hardest asked: {:.3e} m/s² at t {:.2} s, leader {}, {:.3} m from its line, gap {:.4} m, {}{}, applied {:.3}",
            peak.asked,
            peak.t,
            peak.class,
            peak.dist,
            peak.gap,
            if peak.standing { "standing" } else { "moving" },
            if peak.heavy { ", heavy" } else { "" },
            peak.applied
        );
    }
}

/// The steps over `HARD` among `hs`: how many distinct vehicles, how many heavy, the longest
/// unbroken spell of one vehicle in seconds, and the lines they stood at.
fn spells(hs: &[&Hard], dt: f64) -> (usize, usize, f64, String) {
    let over: Vec<&&Hard> = hs.iter().filter(|h| h.h.asked > HARD).collect();
    let vehicles: BTreeSet<u64> = over.iter().map(|h| h.h.vehicle).collect();
    let heavy: BTreeSet<u64> = over.iter().filter(|h| h.heavy).map(|h| h.h.vehicle).collect();
    let (mut longest, mut run, mut last): (f64, f64, Option<(u64, f64)>) = (0.0, 0.0, None);
    for h in &over {
        run = match last {
            Some((v, t)) if v == h.h.vehicle && (h.t - t - dt).abs() < dt / 2.0 => run + dt,
            _ => dt,
        };
        longest = longest.max(run);
        last = Some((h.h.vehicle, h.t));
    }
    let mut lines: BTreeMap<&str, usize> = BTreeMap::new();
    for h in &over {
        *lines.entry(h.line).or_default() += 1;
    }
    let lines = lines.iter().map(|(l, n)| format!("{l} {n}")).collect::<Vec<_>>().join(", ");
    (vehicles.len(), heavy.len(), longest, lines)
}

/// Each step's hardest asked braking by the term that asked it, and the run's hardest.
fn hardest_table(d: &Drove, dt: f64) {
    let mut by_term: BTreeMap<String, Vec<&Hard>> = BTreeMap::new();
    for h in &d.hardest {
        by_term.entry(format!("{:?}", h.h.by)).or_default().push(h);
    }
    println!(
        "{:<18} {:>8} {:>8} {:>9} {:>9} {:>7} {:>5} {:>5} {:>11} {:>8} {:>6} {:>7} {:>8}  {}",
        "asked by",
        "steps",
        "standing",
        "asked med",
        "asked max",
        ">b_safe",
        ">8",
        ">100",
        "measure min",
        "v at >8",
        "veh>8",
        "heavy",
        "spell s",
        "at >8"
    );
    for (term, hs) in &by_term {
        let mut asked: Vec<f64> = hs.iter().map(|h| h.h.asked).collect();
        let over: Vec<&&Hard> = hs.iter().filter(|h| h.h.asked > HARD).collect();
        let (vehicles, heavy, longest, lines) = spells(hs, dt);
        println!(
            "{:<18} {:>8} {:>8} {:>9.3} {:>9.3e} {:>7} {:>5} {:>5} {:>11.4} {:>8.3} {:>6} {:>7} {:>7.2}  {}",
            term,
            hs.len(),
            hs.iter().filter(|h| h.h.v < STANDING).count(),
            quantile(&mut asked, 0.5),
            max_of(asked.iter().cloned()),
            asked.iter().filter(|&&a| a > B_SAFE).count(),
            over.len(),
            asked.iter().filter(|&&a| a > ABSURD).count(),
            min_of(hs.iter().map(|h| h.h.measure)),
            max_of(over.iter().map(|h| h.h.v)),
            vehicles,
            heavy,
            longest,
            lines,
        );
    }
    if let Some(h) = d.hardest.iter().max_by(|a, b| a.h.asked.total_cmp(&b.h.asked)) {
        println!(
            "  the run's hardest: {:.3e} m/s² at t {:.2} s, asked by {:?} reading {:.4} m, at {:.3} m/s, {:.3} m from its lane's end, {}, line {}",
            h.h.asked,
            h.t,
            h.h.by,
            h.h.measure,
            h.h.v,
            h.dist,
            if h.heavy { "heavy" } else { "a car" },
            h.line
        );
    }
}

fn merges_table(d: &Drove) {
    let mut by_kind: BTreeMap<PairKind, Vec<&Merge>> = BTreeMap::new();
    for m in &d.merges {
        by_kind.entry(m.kind.clone()).or_default().push(m);
    }
    println!(
        "{:<10} {:<22} {:<13} {:>7} {:>10} {:>6} {:>6} {:>8} {:>8} {:>8}",
        "control", "movements", "rule", "merges", "under rear", "pet<1", "pet<5", "pet min", "pet med", "betw med"
    );
    for (k, ms) in &by_kind {
        let mut pets: Vec<f64> = ms.iter().filter_map(|m| m.pet).collect();
        let mut between: Vec<f64> = ms.iter().map(|m| m.between).collect();
        println!(
            "{:<10} {:<22} {:<13} {:>7} {:>10} {:>6} {:>6} {:>8.2} {:>8.2} {:>8.2}",
            k.control,
            k.movements,
            k.rule,
            ms.len(),
            pets.iter().filter(|&&p| p <= 0.0).count(),
            pets.iter().filter(|&&p| p < 1.0).count(),
            pets.iter().filter(|&&p| p < 5.0).count(),
            min_of(pets.iter().cloned()),
            quantile(&mut pets, 0.5),
            quantile(&mut between, 0.5),
        );
    }
}

fn main() -> Result<(), String> {
    let minutes: f64 = std::env::args().nth(1).map_or(Ok(20.0), |a| a.parse().map_err(|e| format!("{a}: {e}")))?;
    let root = pack::repo_root()?;
    let micro = MicroDefaults::load(&root)?;
    let car = micro.idm.1;
    let fleet = FleetDefaults::load(&root, &micro)?;
    let c = HeavyComparatorDefaults::load(&root)?.comparators;
    let game = fleet.heavy;
    let configs: [(&str, Option<IdmParams>); 7] = [
        ("cars only", None),
        ("A game: car set, 12 m, v0 x 0.667", Some(game)),
        ("B errata freeway column, 12 m", Some(c.freeway_truck(car, game.length))),
        ("C simulator rule: T x 1.1, a x 0.8, 10 m", Some(c.simulator_truck(car))),
        ("D car set with T 2 s, 12 m", Some(c.order_truck(car, game.length))),
        ("E semitrailer: column, 19.8 m, a 0.57", Some(c.semitrailer(car))),
        ("F game's driving, 19.8 m", Some(IdmParams { length: c.semitrailer_length, ..game })),
    ];
    let text = std::fs::read_to_string(root.join("starter-city.toml")).map_err(|e| e.to_string())?;
    let mut city = StarterCity::parse(&text)?;
    let macro_d = MacroDefaults::load(&root)?;
    let peak = busiest_hour(&city, &macro_d);
    city.demand.starts_at = peak as f64;
    println!("merge probe — the starter city from hour {peak} for {minutes} minutes under each heavy driver; a vehicle is at its line within {AT_LINE} m of its lane's end");
    println!();

    println!("1. the starter city's streets: pairs of lanes from different links into one exit lane");
    {
        let g = Game::new(&city, MicroDefaults::load(&root)?, &MesoDefaults::load(&root)?, &macro_d);
        println!("{:<10} {:<18} {:<20} {:>6}", "control", "movements", "rule between them", "pairs");
        let mut unguarded = 0;
        for (k, n) in census(g.lens().micro()) {
            println!("{:<10} {:<18} {:<20} {:>6}", k.control, k.movements, k.rule, n);
            if k.rule == "none" {
                unguarded += n;
            }
        }
        println!("pairs with no rule between them: {unguarded}");
    }
    println!();

    println!("2. across-approach leaders: a vehicle whose leader came onto the lane after from another approach, read at that lane's start; and 3. merges: an entry onto a lane within {MERGE_WINDOW} s of the last entry onto it from another link");
    println!(
        "{:<44} {:>8} {:>7} {:>7} {:>8} {:>9} {:>5} {:>5} {:>8} {:>8} {:>7} {:>6} {:>8} {:>8} {:>7}",
        "driver",
        "readings",
        "at line",
        "standng",
        "gap min",
        "asked max",
        ">8",
        ">100",
        "appl max",
        "stood s",
        "merges",
        "u.rear",
        "pet min",
        "brake",
        "applied"
    );
    let mut runs = Vec::new();
    let mut hardest_close: Vec<(&str, &str, f64, f64, usize, usize)> = Vec::new();
    for (name, heavy) in &configs {
        let f = heavy.map(|heavy| FleetDefaults { ends: fleet.ends, heavy });
        let d = drive(&root, &city, f.as_ref(), minutes)?;
        let at: Vec<&Reading> = d.readings.iter().filter(|r| r.dist <= AT_LINE).collect();
        println!(
            "{:<44} {:>8} {:>7} {:>7} {:>8.3} {:>9.3e} {:>5} {:>5} {:>8.3} {:>8.1} {:>7} {:>6} {:>8.2} {:>8.3e} {:>7.2}",
            name,
            d.readings.len(),
            at.len(),
            at.iter().filter(|r| r.standing).count(),
            min_of(at.iter().map(|r| r.gap)),
            max_of(at.iter().map(|r| r.asked)),
            at.iter().filter(|r| r.asked > HARD).count(),
            at.iter().filter(|r| r.asked > ABSURD).count(),
            max_of(at.iter().map(|r| r.applied)),
            d.stood.iter().sum::<f64>(),
            d.merges.len(),
            d.merges.iter().filter(|m| m.pet.is_some_and(|p| p <= 0.0)).count(),
            min_of(d.merges.iter().filter_map(|m| m.pet)),
            d.max_braking,
            d.max_braking_applied,
        );
        if let Some(c) = d.close.iter().max_by(|a, b| a.asked.total_cmp(&b.asked)) {
            hardest_close.push((name, c.class, c.asked, c.gap, d.close.len(), d.close.iter().filter(|c| c.asked > ABSURD).count()));
        }
        runs.push((name, d));
    }
    println!("   readings: all across-approach leaders read; at line: those within {AT_LINE} m of the line, which the rest of the columns read; stood: time standing with such a leader; u.rear: merges under the first's rear; brake: the run's hardest braking asked anywhere; applied: the hardest any vehicle applied over a step");
    println!();
    println!("gaps under s0 over the run, and the hardest braking any asked, by where its leader was");
    println!("{:<44} {:>8} {:>5} {:>10} {:>8}  {}", "driver", "gaps<s0", ">100", "asked max", "gap m", "leader");
    for (name, class, asked, gap, n, absurd) in &hardest_close {
        println!("{:<44} {:>8} {:>5} {:>10.3e} {:>8.4}  {}", name, n, absurd, asked, gap, class);
    }
    println!();
    println!("the run's hardest asked braking, by the term that asked it; steps >8: steps whose hardest was over 8 m/s², and at a stand");
    println!(
        "{:<44} {:>10} {:>9} {:>8} {:>8} {:>8} {:>8} {:>6} {:>5} {:>7}  {}",
        "driver",
        "asked max",
        "measure",
        "v m/s",
        "to end",
        "steps>8",
        "standing",
        "veh>8",
        "heavy",
        "spell s",
        "asked by, vehicle, lines at the >8 steps"
    );
    for (name, d) in &runs {
        if let Some(h) = d.hardest.iter().max_by(|a, b| a.h.asked.total_cmp(&b.h.asked)) {
            let over: Vec<&Hard> = d.hardest.iter().filter(|h| h.h.asked > HARD).collect();
            let all: Vec<&Hard> = d.hardest.iter().collect();
            let (vehicles, heavy, longest, lines) = spells(&all, MICRO_STEP);
            println!(
                "{:<44} {:>10.3e} {:>9.4} {:>8.3} {:>8.3} {:>8} {:>8} {:>6} {:>5} {:>7.2}  {:?}, {}, at {}",
                name,
                h.h.asked,
                h.h.measure,
                h.h.v,
                h.dist,
                over.len(),
                over.iter().filter(|h| h.h.v < STANDING).count(),
                vehicles,
                heavy,
                longest,
                h.h.by,
                if h.heavy { "heavy" } else { "a car" },
                lines
            );
        }
    }
    println!();
    for (name, d) in &runs {
        println!("{name}: each step's hardest asked braking");
        hardest_table(d, MICRO_STEP);
    }
    println!();

    let hardest = runs
        .iter()
        .max_by(|a, b| max_of(a.1.hardest.iter().map(|h| h.h.asked)).total_cmp(&max_of(b.1.hardest.iter().map(|h| h.h.asked))))
        .map(|r| -> &str { r.0 });
    for (name, d) in &runs {
        let name: &str = name;
        if name != configs[1].0 && Some(name) != hardest {
            continue;
        }
        println!("{name}: readings at the line");
        detail(d, true);
        println!("{name}: all readings ({} more with the leader further on, not counted)", d.beyond);
        detail(d, false);
        let mut stood = d.stood.clone();
        println!(
            "  standing with an across leader: {} spells, median {:.2} s, p90 {:.2} s, max {:.2} s; the run's hardest braking {:.3e}, closest gap {:.3}; the builder's conflict points {} passes, PET least {:.2} s, under 5 s {}",
            stood.len(),
            quantile(&mut stood, 0.5),
            quantile(&mut stood, 0.9),
            stood.last().copied().unwrap_or(f64::NAN),
            d.max_braking,
            d.min_gap,
            d.conflicts.0,
            d.conflicts.1,
            d.conflicts.2
        );
        println!("{name}: gaps under s0");
        close_table(d);
        println!("{name}: merges");
        merges_table(d);
        println!(
            "  merges {}, {} with the first's rear still over the start at the run's end",
            d.merges.len(),
            d.merges.iter().filter(|m| m.pet.is_none()).count()
        );
        println!();
    }
    Ok(())
}
