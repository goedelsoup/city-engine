//! Sets the trips the game gives a site in ITE's peak hours beside ITE's own peak-hour rates.
//! For each land use the game rates, it takes the weekday-daily rate per unit and the share of
//! a day's trips the game's start-time shares for that land use put in each hour from 07:00 to
//! 09:00 and from 16:00 to 18:00, the windows ITE's AM and PM peak hours of adjacent street
//! traffic fall in, and prints the busier hour of each window against the pack's AM and PM
//! peak-hour rate for the same land use, with their ratio. It does the same on the start-time
//! distribution's NTS 2025 all-purposes shares, which the game once spread every site's trips
//! by, and its NHTS 2022 set, whose three-hour bins it spreads evenly over their hours, an
//! assumption of the probe's. Nothing is fitted. A probe; output is evidence about the engine, never about
//! cities.
//!
//!     cargo run --release -p game --example peak-probe

use game::MacroDefaults;
use pack::Pack;

const AM: [usize; 2] = [7, 8];
const PM: [usize; 2] = [16, 17];

/// A peak-hour rate for `code` from whichever ITE set holds it, with the set's id.
fn peak_rate(lua: &Pack, code: &str, period: &str) -> Option<(String, f64)> {
    let model = lua.models.iter().find(|m| m.node == binding::ITE_NODE)?;
    let name = format!("r_{code}_weekday_{period}_peak");
    model.parameter_sets.iter().find_map(|s| s.get(&name).map(|_| (s.id.clone(), binding::si(s, &name).unwrap())))
}

/// NHTS 2022's share of a day's trips in `hour`, its bin's share spread evenly over the bin.
fn nhts_share(lua: &Pack, hour: usize) -> f64 {
    let model = lua.models.iter().find(|m| m.node == binding::START_TIME_NODE).unwrap();
    let set = model.parameter_set("fhwa-nhts-2022").unwrap();
    let bins = [(6, 9), (9, 13), (13, 16), (16, 19), (19, 22)];
    bins.iter()
        .find(|(a, b)| (*a..*b).contains(&hour))
        .map(|&(a, b)| binding::si(set, &format!("s_us_all_purposes_{a:02}_{b:02}")).unwrap() / (b - a) as f64)
        .unwrap_or(f64::NAN)
}

fn main() {
    let root = pack::repo_root().unwrap();
    let macro_ = MacroDefaults::load(&root).unwrap();
    let lua = pack::load(&root.join("packs/land-use-activity.json")).unwrap();
    let model = lua.models.iter().find(|m| m.node == binding::START_TIME_NODE).unwrap();
    let nts = binding::start_time_profile(model.parameter_set("dft-nts-2025").unwrap(), "all_purposes").unwrap();
    println!("shares {}; rates {}", macro_.demand.0, macro_.generation.0);
    for h in AM.iter().chain(&PM) {
        let game: Vec<String> = macro_.demand.1.iter().map(|(code, p)| format!("{code} {:.3}", p.share(*h))).collect();
        println!("  {h:02}:00  {}  NTS {:.3}  NHTS {:.4}", game.join("  "), nts.share(*h), nhts_share(&lua, *h));
    }
    println!();
    println!(
        "{:<5} {:>6} {:>4} {:>14} {:>7} {:>7} {:>6} {:>7} {:>6} {:>7} {:>6}",
        "LU", "daily", "peak", "ITE set", "ITE", "game", "ratio", "NTS", "ratio", "NHTS", "ratio"
    );
    for (code, rate) in &macro_.generation.1 {
        for (period, hours) in [("am", AM), ("pm", PM)] {
            let Some((set, ite)) = peak_rate(&lua, code, period) else {
                println!("{code:<5} {:>6.2} {period:>4} {:>14}", rate.daily, "none");
                continue;
            };
            let busier = |share: &dyn Fn(usize) -> f64| hours.iter().map(|&h| rate.daily * share(h)).fold(0.0, f64::max);
            let shares = macro_.profile(code).unwrap();
            let (g, n, u) = (busier(&|h| shares.share(h)), busier(&|h| nts.share(h)), busier(&|h| nhts_share(&lua, h)));
            // Per dwelling, or per 1,000 sq ft for an area rate, as the pack prints them.
            let k = if matches!(rate.intensity, sim_core::trips::Intensity::Dwellings) { 1.0 } else { 1000.0 * 0.3048 * 0.3048 };
            println!(
                "{code:<5} {:>6.2} {period:>4} {set:>14} {:>7.3} {:>7.3} {:>6.2} {:>7.3} {:>6.2} {:>7.3} {:>6.2}",
                rate.daily * k,
                ite * k,
                g * k,
                g / ite,
                n * k,
                n / ite,
                u * k,
                u / ite
            );
        }
    }
}
