//! How micro's right turns go when their way opens, in the starter city over its first `minutes`
//! of game time (default 60), on the game's defaults at the lens's top speed, beside the same
//! city with no walkers, run alongside. A right turn, from a lane with a line onto a link turned
//! into to the right, is open while its line is green and neither crossing it drives over is in
//! use: the one over its lane's link's end, or over the start of the link it turns into. Each
//! spell it is open is counted by how it opened, at the green's start or as walkers cleared
//! with the line already green, and whether a right-turner bound for it then stood within 10 m
//! of its lane's end. For spells opening on a standing right-turner, it prints the right turns
//! made per second the turn was open, by whole seconds since the spell opened, against what
//! meso lets through a lane over the same second: its curve's capacity, less the game's head
//! lag after a green's start and none after walkers clear, as meso charges them. Then the
//! spells and their lengths, by how they opened, and the right turns made in all, by whether
//! the turn was open. SEED, if set, draws the lens's routes, in both cities, from another seed
//! than the game's; the walkers keep theirs. A probe; output is evidence about the engine,
//! never about cities.
//!
//!     cargo run --release -p game --example turn-release-probe -- [minutes]

use game::{Game, MacroDefaults, MesoDefaults, MicroDefaults, PedestrianDefaults, StarterCity, LENS_MAX_SPEED, MICRO_STEP};
use sim_core::micro::MicroSim;
use sim_core::network::{LaneGraph, LaneId, LinkId};

const STANDING: f64 = 0.1;
const NEAR: f64 = 10.0;
const BINS: usize = 20;
const KINDS: [&str; 2] = ["at the green's start", "as walkers cleared"];

/// The unit step a link takes across the plan, from its start to its end.
fn heading(g: &LaneGraph, link: LinkId) -> [f64; 2] {
    let l = g.link(link);
    let (a, b) = (g.junction(l.from).position, g.junction(l.to).position);
    let d = ((b[0] - a[0]).powi(2) + (b[1] - a[1]).powi(2)).sqrt();
    [(b[0] - a[0]) / d, (b[1] - a[1]) / d]
}

fn right(g: &LaneGraph, from: LinkId, to: LinkId) -> bool {
    let (a, b) = (heading(g, from), heading(g, to));
    a[0] * b[1] - a[1] * b[0] < -0.5
}

/// One right turn and what has been seen of it: whether it was open the step before, the
/// spell it is in (how it opened, when, and whether on a standing right-turner).
struct Turn {
    lane: LaneId,
    to: LinkId,
    was_open: bool,
    spell: Option<(usize, f64, bool)>,
}

#[derive(Default)]
struct Tally {
    /// By kind, then by whether on a standing right-turner: spells, open seconds, by whole
    /// second since opening the open seconds and the turns made.
    spells: [[usize; 2]; 2],
    open: [[f64; 2]; 2],
    open_at: [[f64; BINS]; 2],
    turned_at: [[f64; BINS]; 2],
    /// Right turns made while open and while not.
    turned: [usize; 2],
    crossings_seen: usize,
}

fn turns(m: &MicroSim) -> Vec<Turn> {
    let g = m.graph();
    let mut out = Vec::new();
    for l in 0..g.lane_count() {
        let lane = LaneId(l);
        if m.stop_line(lane).is_none() {
            continue;
        }
        let from = g.lane(lane).link;
        let mut tos: Vec<LinkId> = g.successors(lane).iter().map(|&n| g.lane(n).link).filter(|&to| right(g, from, to)).collect();
        tos.dedup();
        out.extend(tos.into_iter().map(|to| Turn { lane, to, was_open: false, spell: None }));
    }
    out
}

fn watch(m: &MicroSim, turns: &mut [Turn], tally: &mut Tally) {
    let (g, t) = (m.graph(), m.time());
    // Right turns made this step: crossings off a watched lane by a vehicle now on the link it
    // turns into.
    let log = &m.log().crossings;
    for c in &log[tally.crossings_seen..] {
        let Some(v) = m.vehicle(c.vehicle) else { continue };
        let Some(turn) = turns.iter().find(|tr| tr.lane == c.lane && g.lane(v.lane).link == tr.to) else { continue };
        tally.turned[usize::from(turn.was_open)] += 1;
        if let (true, Some((kind, since, queued))) = (turn.was_open, turn.spell) {
            if queued {
                let b = ((c.t - MICRO_STEP - since) as usize).min(BINS - 1);
                tally.turned_at[kind][b] += 1.0;
            }
        }
    }
    tally.crossings_seen = log.len();
    for turn in turns.iter_mut() {
        let link = g.lane(turn.lane).link;
        let green = m.stop_line(turn.lane).is_some_and(|s| s.is_green(t));
        let open = green && !m.crossing_walked(link, true) && !m.crossing_walked(turn.to, false);
        if open && !turn.was_open {
            let len = g.lane_length(turn.lane);
            let was_green = m.stop_line(turn.lane).is_some_and(|s| s.is_green(t - MICRO_STEP));
            let kind = usize::from(was_green);
            let head = m.vehicles().iter().filter(|v| v.lane == turn.lane).max_by(|a, b| a.s.total_cmp(&b.s));
            let queued = head.is_some_and(|v| {
                v.v < STANDING
                    && len - v.s <= NEAR
                    && match v.route() {
                        sim_core::micro::Route::Path(p) => p.get(v.leg() + 1).is_some_and(|&n| g.lane(n).link == turn.to),
                        sim_core::micro::Route::Follow => false,
                    }
            });
            tally.spells[kind][usize::from(queued)] += 1;
            turn.spell = Some((kind, t, queued));
        }
        if open {
            if let Some((kind, since, queued)) = turn.spell {
                tally.open[kind][usize::from(queued)] += MICRO_STEP;
                if queued {
                    tally.open_at[kind][((t - MICRO_STEP - since).max(0.0) as usize).min(BINS - 1)] += MICRO_STEP;
                }
            }
        } else {
            turn.spell = None;
        }
        turn.was_open = open;
    }
}

fn main() -> Result<(), String> {
    let minutes: f64 = std::env::args().nth(1).map_or(Ok(60.0), |a| a.parse().map_err(|e| format!("{a}: {e}")))?;
    let root = pack::repo_root()?;
    let seed = match std::env::var("SEED") {
        Ok(s) => Some(s.parse::<u64>().map_err(|_| format!("not a seed: {s}"))?),
        Err(_) => None,
    };
    let meso_d = MesoDefaults::load(&root)?;
    let build = |city: &StarterCity| -> Result<Game, String> {
        let (micro, macro_) = (MicroDefaults::load(&root)?, MacroDefaults::load(&root)?);
        Ok(match seed {
            Some(s) => Game::with_seed(city, micro, &meso_d, &macro_, s),
            None => Game::new(city, micro, &meso_d, &macro_),
        })
    };
    let mut g = match seed {
        Some(_) => {
            let text = std::fs::read_to_string(root.join("starter-city.toml")).map_err(|e| e.to_string())?;
            let mut g = build(&StarterCity::parse(&text)?)?;
            g.set_walkers(&PedestrianDefaults::load(&root)?)?;
            g
        }
        None => Game::load(&root)?,
    };
    g.set_speed(LENS_MAX_SPEED);
    let mut alone = build(g.city())?;
    alone.set_speed(LENS_MAX_SPEED);
    let (mut tw, mut ta) = (turns(g.lens().micro()), turns(alone.lens().micro()));
    let (mut with, mut without) = (Tally::default(), Tally::default());
    while g.lens().time() < minutes * 60.0 - 1e-9 {
        g.frame(MICRO_STEP / LENS_MAX_SPEED);
        alone.frame(MICRO_STEP / LENS_MAX_SPEED);
        watch(g.lens().micro(), &mut tw, &mut with);
        watch(alone.lens().micro(), &mut ta, &mut without);
    }
    let cap = meso_d.flow_density.1.capacity();
    let lag = meso_d.head_lag.as_ref().map(|h| &h.1);
    println!("{} right turns watched; meso's capacity {cap:.4} veh/s a lane", tw.len());
    println!("{minutes} min, right turns a second open, by whole seconds since the spell opened on a standing right-turner:");
    for (name, tally) in [("with walkers", &with), ("with none", &without)] {
        for (kind, k) in KINDS.iter().enumerate() {
            if tally.spells[kind][1] == 0 {
                continue;
            }
            let cells: Vec<String> = (0..BINS)
                .map(|b| {
                    let o = tally.open_at[kind][b];
                    if o > 0.0 {
                        format!("{:.3}", tally.turned_at[kind][b] / o)
                    } else {
                        "-".into()
                    }
                })
                .collect();
            println!("  micro {name}, {k}: {}", cells.join(" "));
        }
    }
    for (kind, k) in KINDS.iter().enumerate() {
        let cells: Vec<String> = (0..BINS)
            .map(|b| {
                let held = |x: f64| if kind == 0 { lag.map_or(0.0, |h| h.held_by(x)) } else { 0.0 };
                let (a, z) = (b as f64, b as f64 + 1.0);
                format!("{:.3}", cap * ((z - held(z)) - (a - held(a))))
            })
            .collect();
        println!("  meso as it charges, {k}: {}", cells.join(" "));
    }
    for (name, tally) in [("with walkers", &with), ("with none", &without)] {
        println!("micro {name}:");
        for (kind, k) in KINDS.iter().enumerate() {
            for (q, qn) in ["with no right-turner standing", "on a standing right-turner"].iter().enumerate() {
                let n = tally.spells[kind][q];
                if n > 0 {
                    println!(
                        "  spells opening {k} {qn}: {n}, open {:.0} s, a mean {:.2} s",
                        tally.open[kind][q],
                        tally.open[kind][q] / n as f64
                    );
                }
            }
        }
        println!("  right turns made while open {}, while not {}", tally.turned[1], tally.turned[0]);
    }
    Ok(())
}
