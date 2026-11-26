//! What the game's share of a transformer's load by trip ends (`transformer-load-share`) decides,
//! against the three figures on what loads a unit that civic-infrastructure's peak-load node holds
//! and its pack does not export: Dominion's modes of peak load by bank type, KUA's design standard
//! of 2 to 3 homes on a 25 kVA unit, and Central Hudson's sizing of a new unit at 80% of
//! nameplate. No corpus holds a demand per dwelling or per square metre, so the probe compares
//! counts and ratios and fits nothing.
//!
//! Each unit serves one block of street, and its homes and work floor are its two links' shares
//! of the blocks whose kerbs they are, shared as the trips are. A unit is a home unit when it
//! serves homes only, a work unit when it serves work floor only, and mixed when both: the
//! engine's reading of Dominion's residential, commercial and mixed banks.
//!
//! The probe prints the city as founded, then rounds of development as the viewer's `B` grows
//! the city, each unit's load under the trip-end share beside a size share: a home or work unit
//! carrying its founding load times its homes, or work floor, now over then.
//! A probe; output is evidence about the engine, never about cities.
//!
//!     cargo run --release -p game --example transformer-share-probe -- [rounds]

use game::{DevelopmentDefaults, FleetDefaults, Game, MacroDefaults, MicroDefaults, Place, PowerDefaults, Transformer};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Kind {
    Homes,
    Work,
    Mixed,
}

/// Each link's homes and work floor, m²: its share of each block whose kerb it is.
fn sizes(game: &Game) -> Vec<(f64, f64)> {
    let city = game.city();
    let links = game.trip_ends().len();
    let mut out = vec![(0.0, 0.0); links];
    for end in city.ends() {
        let Place::Block(c, r, part) = end.place else { continue };
        let (mut homes, mut work) = (0.0, 0.0);
        for b in city.demand.blocks.iter().filter(|b| b.column == c && b.row == r && b.part == part) {
            homes += b.dwellings.unwrap_or(0.0);
            work += b.floor_area.unwrap_or(0.0) + b.leasable_area.unwrap_or(0.0);
        }
        for (l, s) in end.on.iter().zip(&end.share) {
            out[l.0].0 += homes * s;
            out[l.0].1 += work * s;
        }
    }
    out
}

fn unit_size(sizes: &[(f64, f64)], t: &Transformer) -> (f64, f64) {
    let (a, b) = (sizes[t.links[0].0], sizes[t.links[1].0]);
    (a.0 + b.0, a.1 + b.1)
}

fn kind(homes: f64, work: f64) -> Option<Kind> {
    match (homes > 0.0, work > 0.0) {
        (true, false) => Some(Kind::Homes),
        (false, true) => Some(Kind::Work),
        (true, true) => Some(Kind::Mixed),
        (false, false) => None,
    }
}

fn lost(ts: &[Transformer]) -> f64 {
    ts.iter().map(|t| 1.0 / t.life_years()).sum()
}

fn at(t: &Transformer, load: f64) -> Transformer {
    Transformer { load, ..t.clone() }
}

fn main() -> Result<(), String> {
    let rounds: usize = std::env::args().nth(1).map_or(Ok(12), |a| a.parse().map_err(|_| format!("not a count: {a}")))?;
    let root = pack::repo_root()?;
    let p = PowerDefaults::load(&root)?;
    let d = DevelopmentDefaults::load(&root)?;
    let macro_ = MacroDefaults::load(&root)?;
    let fleet = FleetDefaults::load(&root, &MicroDefaults::load(&root)?)?;
    let mut game = Game::load(&root)?;
    let m = p.mode_by_bank;
    println!(
        "read around the pack from {} at {:?}: Dominion's modes residential {} mixed {} commercial {}; KUA {} to {} homes on a 25 kVA unit; Central Hudson sizes new units at {}",
        p.node, p.tier, m.residential, m.mixed, m.commercial, p.homes_per_unit.0, p.homes_per_unit.1, p.new_unit_sizing
    );
    println!(
        "the game founds every unit serving trip ends at {} of rating, steady, by the trip ends it serves (transformer-load-share)",
        p.load
    );

    // The city as founded.
    let founded = game.transformers(&p);
    let s0 = sizes(&game);
    let served: Vec<(&Transformer, Option<Kind>, (f64, f64))> =
        founded.iter().filter(|t| t.load > 0.0).map(|t| (t, kind(unit_size(&s0, t).0, unit_size(&s0, t).1), unit_size(&s0, t))).collect();
    let count = |k: Option<Kind>| served.iter().filter(|(_, x, _)| *x == k).count();
    println!(
        "\nfounded: {} units, {} serving trip ends: {} home, {} work, {} mixed, {} with trip ends and no homes or floor",
        founded.len(),
        served.len(),
        count(Some(Kind::Homes)),
        count(Some(Kind::Work)),
        count(Some(Kind::Mixed)),
        count(None)
    );

    // Dominion's modes by kind, and Central Hudson's sizing, against the flat founding load.
    let ts: Vec<Transformer> = served.iter().map(|(t, _, _)| (*t).clone()).collect();
    let by_kind: Vec<Transformer> = served
        .iter()
        .map(|(t, k, _)| {
            at(
                t,
                match k {
                    Some(Kind::Homes) => m.residential,
                    Some(Kind::Work) => m.commercial,
                    Some(Kind::Mixed) | None => m.mixed,
                },
            )
        })
        .collect();
    let flat = |load: f64| -> Vec<Transformer> { ts.iter().map(|t| at(t, load)).collect() };
    println!("founding load            hottest °C  least life yr  units lost a year");
    for (label, set) in [
        (format!("game {}", p.load), ts.clone()),
        (format!("Central Hudson {}", p.new_unit_sizing), flat(p.new_unit_sizing)),
        (format!("Dominion mode {}", p.measured_peak_mode), flat(p.measured_peak_mode)),
        ("Dominion by kind".to_string(), by_kind),
    ] {
        let hottest = set.iter().map(Transformer::hot_spot).fold(f64::NEG_INFINITY, f64::max);
        let least = set.iter().map(Transformer::life_years).fold(f64::INFINITY, f64::min);
        println!("{label:<24} {hottest:>10.1}  {least:>13.1}  {:>17.5}", lost(&set));
    }

    // KUA's homes on a unit, against the game's one unit to a block of street.
    let homes: f64 = s0.iter().map(|s| s.0).sum();
    let mut per_unit: Vec<f64> = served.iter().filter(|(_, _, s)| s.0 > 0.0).map(|(_, _, s)| s.0).collect();
    per_unit.sort_by(f64::total_cmp);
    let (lo, hi) = p.homes_per_unit;
    if !per_unit.is_empty() {
        println!(
            "\nhomes: {homes:.0} in the city on {} units serving homes, {:.1} to {:.1} a unit, median {:.1}; KUA's standard puts them on {:.0} to {:.0} units",
            per_unit.len(),
            per_unit[0],
            per_unit[per_unit.len() - 1],
            per_unit[per_unit.len() / 2],
            homes / hi,
            homes / lo
        );
        let over = per_unit.iter().filter(|h| **h > hi).count();
        println!("{over} of {} units serving homes serve more than {hi} homes, the most KUA puts on one", per_unit.len());
        // The units lost a year scale with the units: the game's home units, each at its own
        // life, against as many as KUA's standard would set, each at the home units' mean life.
        let home_units: Vec<Transformer> = served.iter().filter(|(_, _, s)| s.0 > 0.0).map(|(t, _, _)| (*t).clone()).collect();
        let mean = lost(&home_units) / home_units.len() as f64;
        println!(
            "units serving homes lost a year at the game's load: {:.4} on the game's {}; {:.2} to {:.2} on KUA's count",
            lost(&home_units),
            home_units.len(),
            mean * homes / hi,
            mean * homes / lo
        );
    }

    // Development: the trip-end share beside the size share.
    println!("\nround  dwellings  work floor m²  units  home-units off >1%  most off  work-units off >1%  most off  mixed  lost a yr (trips)  lost a yr (size)");
    let founding: Vec<(f64, f64)> = founded.iter().map(|t| unit_size(&s0, t)).collect();
    for round in 0..=rounds {
        if round > 0 {
            let (demand, grown) = d.develop(game.city())?;
            if grown.is_empty() {
                println!("round {round}: new floor pays nowhere; nothing grew");
                break;
            }
            game.set_demand(demand, &macro_, Some(&fleet))?;
        }
        let now = game.transformers(&p);
        let s = sizes(&game);
        let (mut home_off, mut home_most, mut work_off, mut work_most, mut mixed) = (0, 0.0_f64, 0, 0.0_f64, 0);
        let (mut by_trips, mut by_size) = (Vec::new(), Vec::new());
        for (i, t) in now.iter().enumerate() {
            if t.load <= 0.0 || i >= founding.len() {
                continue;
            }
            let (h0, w0) = founding[i];
            let (h, w) = unit_size(&s, t);
            let size_load = match kind(h0, w0) {
                Some(Kind::Homes) if w == 0.0 => Some(p.load * h / h0),
                Some(Kind::Work) if h == 0.0 => Some(p.load * w / w0),
                _ => None,
            };
            let Some(size_load) = size_load else {
                mixed += 1;
                continue;
            };
            let off = (t.load / size_load - 1.0).abs();
            if kind(h0, w0) == Some(Kind::Homes) {
                home_off += usize::from(off > 0.01);
                home_most = home_most.max(off);
            } else {
                work_off += usize::from(off > 0.01);
                work_most = work_most.max(off);
            }
            by_trips.push(t.clone());
            by_size.push(at(t, size_load));
        }
        let (homes, work) = s.iter().fold((0.0, 0.0), |a, x| (a.0 + x.0, a.1 + x.1));
        println!(
            "{round:>5}  {homes:>9.0}  {work:>13.0}  {:>5}  {home_off:>18}  {:>7.1}%  {work_off:>18}  {:>7.1}%  {mixed:>5}  {:>17.5}  {:>16.5}",
            by_trips.len() + mixed,
            home_most * 100.0,
            work_most * 100.0,
            lost(&by_trips),
            lost(&by_size)
        );
    }
    Ok(())
}
