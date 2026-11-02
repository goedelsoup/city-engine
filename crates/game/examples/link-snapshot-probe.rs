//! A link's vehicles second by second, in the starter city from empty at the busiest hour with
//! walkers, as the link probe runs the lens, from `from` to `until` seconds of game time (default
//! 2200 to 2300, around the right-turn green on link 4 the green-run probe found micro sent none
//! on). For each second it prints, on the link (default 4), each lane's line, green, amber or red,
//! and whether the crossings over the link's end and over the start of each link a lane leads on to
//! are in use; then each vehicle on each lane, kerb lane first, from the line back, by its id's last
//! three digits, metres from the lane's end, speed and the way it turns next, with the lanes it
//! leads on to as link and lane, kerb lane 0; and the vehicles within 30 m of the start of each
//! link the link's lanes lead on to, by lane. A probe; output is evidence
//! about the engine, never about cities.
//!
//!     cargo run --release -p game --example link-snapshot-probe -- [from] [until] [link]

use std::collections::BTreeSet;

use game::{busiest_hour, Game, MacroDefaults, MesoDefaults, MicroDefaults, PedestrianDefaults, StarterCity, LENS_MAX_SPEED, MICRO_STEP};
use sim_core::micro::{MicroSim, Route};
use sim_core::network::{LaneGraph, LinkId};

const NEAR_START: f64 = 30.0;

/// How a vehicle turns from `from` onto `to`, as the link probe numbers them: 0 left, 1 straight
/// on, 2 right.
fn turn(g: &LaneGraph, from: LinkId, to: LinkId) -> usize {
    let dir = |l: LinkId| {
        let (a, b) = (g.junction(g.link(l).from).position, g.junction(g.link(l).to).position);
        [b[0] - a[0], b[1] - a[1]]
    };
    let (d, e) = (dir(from), dir(to));
    let cross = d[0] * e[1] - d[1] * e[0];
    let dot = d[0] * e[0] + d[1] * e[1];
    if cross.abs() < 1e-6 * dot.abs() && dot > 0.0 {
        1
    } else if cross > 0.0 {
        0
    } else {
        2
    }
}

fn snapshot(m: &MicroSim, link: LinkId) {
    let g = m.graph();
    let t = m.time();
    let lanes = &g.link(link).lanes;
    let onward: BTreeSet<usize> = lanes.iter().flat_map(|&l| g.successors(l).iter().map(|&x| g.lane(x).link.0)).collect();
    let state = |lane| match m.stop_line(lane) {
        Some(s) if s.is_green(t) => "G",
        Some(s) if s.is_amber(t) => "A",
        Some(_) => "R",
        None => "-",
    };
    let walked: Vec<String> =
        onward.iter().map(|&o| format!("{o}{}", if m.crossing_walked(LinkId(o), false) { "W" } else { "." })).collect();
    let lines: String = lanes.iter().map(|&l| state(l)).collect();
    println!("{t:7.1} lines {lines} end {} onward {}", if m.crossing_walked(link, true) { "W" } else { "." }, walked.join(" "));
    for (i, &lane) in lanes.iter().enumerate() {
        let mut on: Vec<_> = m.vehicles().iter().filter(|v| v.lane == lane).collect();
        on.sort_by(|a, b| b.s.total_cmp(&a.s));
        let row: Vec<String> = on
            .iter()
            .map(|v| {
                let way = match v.route() {
                    Route::Path(p) => p.get(v.leg() + 1).map_or("-", |&x| ["L", "S", "R"][turn(g, link, g.lane(x).link)]),
                    Route::Follow => "?",
                };
                format!("{:03}:{:.0}m:{:.1}:{way}", v.id % 1000, g.lane_length(lane) - v.s, v.v)
            })
            .collect();
        let leads: Vec<String> = g
            .successors(lane)
            .iter()
            .map(|&x| {
                let o = g.lane(x).link;
                format!("{}.{}", o.0, g.link(o).lanes.iter().position(|&l| l == x).unwrap_or(0))
            })
            .collect();
        println!("    lane {i} (to {}): {}", leads.join(" "), row.join(" "));
    }
    for &o in &onward {
        let near: Vec<String> = m
            .vehicles()
            .iter()
            .filter(|v| g.lane(v.lane).link.0 == o && v.s <= NEAR_START)
            .map(|v| {
                format!(
                    "{:03}:lane {}:{:.0}m:{:.1}",
                    v.id % 1000,
                    g.link(LinkId(o)).lanes.iter().position(|&l| l == v.lane).unwrap_or(0),
                    v.s,
                    v.v
                )
            })
            .collect();
        if !near.is_empty() {
            println!("    onto {o} ({}): {}", ["L", "S", "R"][turn(g, link, LinkId(o))], near.join(" "));
        }
    }
}

fn main() -> Result<(), String> {
    let mut args = std::env::args().skip(1);
    let mut next = |d: f64| args.next().map_or(Ok(d), |a| a.parse::<f64>().map_err(|e| format!("{a}: {e}")));
    let (from, until, link) = (next(2200.0)?, next(2300.0)?, next(4.0)? as usize);
    let root = pack::repo_root()?;
    let text = std::fs::read_to_string(root.join("starter-city.toml")).map_err(|e| e.to_string())?;
    let mut city = StarterCity::parse(&text)?;
    let (micro_d, meso_d, macro_d) = (MicroDefaults::load(&root)?, MesoDefaults::load(&root)?, MacroDefaults::load(&root)?);
    let peak = busiest_hour(&city, &macro_d);
    city.demand.starts_at = peak as f64;
    let mut g = Game::new(&city, micro_d, &meso_d, &macro_d);
    g.set_walkers(&PedestrianDefaults::load(&root)?)?;
    g.set_speed(LENS_MAX_SPEED);
    if link >= g.lens().micro().graph().link_count() {
        return Err(format!("no link {link}"));
    }
    let mut shown = from.ceil();
    while g.lens().time() < until - 1e-9 {
        g.frame(MICRO_STEP / LENS_MAX_SPEED);
        if g.lens().time() + 1e-9 >= shown && shown <= until {
            snapshot(g.lens().micro(), LinkId(link));
            shown += 1.0;
        }
    }
    Ok(())
}
