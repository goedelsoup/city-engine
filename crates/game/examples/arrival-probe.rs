//! When in the cycle each tier's vehicles come on to a movement's link, in the starter city from
//! empty at the busiest hour over `minutes` of game time (default 60): the lens with walkers and
//! meso alone held for the crossings it has in use, stepped as the link probe steps them. For each
//! signalled movement out of a link from a gate to a signal or between signals, micro's vehicles
//! first seen on the link bound for it, their next leg on to the link it goes to, and meso's
//! vehicles newly bound for it on the link, the change in its vehicles there and those it sent on
//! in the step, are counted by the seconds since the movement's line last turned green, in 5 s
//! bins over the cycle; and each micro vehicle that leaves by the movement gives its seconds on
//! the link to the bin it came on in. It prints, by the kind of link and the way the movement
//! turns, each tier's arrivals in each bin a green and micro's mean seconds on the link by the
//! bin it came on in. Meso's vehicles still reaching speed are bound for no movement and come on
//! to it only once they have. A probe; output is evidence about the engine, never about cities.
//!
//!     cargo run --release -p game --example arrival-probe -- [minutes]

use std::collections::HashMap;

use game::{
    busiest_hour, meso_city, Game, MacroDefaults, MesoDefaults, MicroDefaults, PedestrianDefaults, StarterCity, LENS_MAX_SPEED, MICRO_STEP,
};
use sim_core::micro::Route;
use sim_core::network::{LaneGraph, LinkId};

const BIN: f64 = 5.0;
const BINS: usize = 18;
const KINDS: [&str; 2] = ["from a gate to a signal", "between signals"];
const TURNS: [&str; 3] = ["left", "straight on", "right"];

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

/// A micro vehicle's entry on to a watched movement's link: the movement, when it came on and its
/// bin.
type Entry = Option<(usize, f64, usize)>;

/// The bin of `t` seconds after a green's start, if it has had one.
fn bin(t: f64, start: Option<f64>) -> Option<usize> {
    start.map(|s| (((t - s).max(0.0) / BIN) as usize).min(BINS - 1))
}

/// By link kind and turn: greens, each tier's arrivals by bin, and micro's seconds on the link
/// and vehicles leaving by the bin they came on in.
#[derive(Default)]
struct Tally {
    greens: [[usize; 3]; 2],
    micro: [[[f64; BINS]; 3]; 2],
    meso: [[[f64; BINS]; 3]; 2],
    secs: [[[f64; BINS]; 3]; 2],
    left: [[[f64; BINS]; 3]; 2],
}

fn main() -> Result<(), String> {
    let minutes: f64 = std::env::args().nth(1).map_or(Ok(60.0), |a| a.parse().map_err(|e| format!("{a}: {e}")))?;
    let root = pack::repo_root()?;
    let text = std::fs::read_to_string(root.join("starter-city.toml")).map_err(|e| e.to_string())?;
    let mut city = StarterCity::parse(&text)?;
    let (micro_d, meso_d, macro_d) = (MicroDefaults::load(&root)?, MesoDefaults::load(&root)?, MacroDefaults::load(&root)?);
    let peak = busiest_hour(&city, &macro_d);
    city.demand.starts_at = peak as f64;
    let mut g = Game::new(&city, micro_d, &meso_d, &macro_d);
    let p = PedestrianDefaults::load(&root)?;
    if !p.meso_holds {
        return Err("meso-walker-holds does not hand meso the crossings".into());
    }
    g.set_walkers(&p)?;
    g.set_speed(LENS_MAX_SPEED);
    let mut meso = meso_city(&city, &meso_d, &macro_d, peak);
    let n = meso.graph().link_count();
    let gr = meso.graph().clone();
    let edge = |j| {
        let q = gr.junction(j).position;
        q[0].min(q[1]) < city.grid.edge - 1e-6
            || q[0].max(q[1]) > city.grid.edge + (city.grid.columns.max(city.grid.rows) - 1) as f64 * city.grid.block + 1e-6
    };
    let mut tally = Tally::default();
    // Each signalled movement out of a link from a gate or between signals: its link, index, the
    // link it goes to, its line, kind and turn.
    let mut watched = Vec::new();
    for l in 0..n {
        let link = gr.link(LinkId(l));
        if edge(link.to) {
            continue;
        }
        let k = usize::from(!edge(link.from));
        for (mi, mv) in meso.movements(LinkId(l)).iter().enumerate() {
            if let Some(line) = mv.signal {
                watched.push((l, mi, mv.to, line, k, turn(&gr, LinkId(l), mv.to)));
            }
        }
    }
    let by_pair: HashMap<(usize, usize), usize> = watched.iter().enumerate().map(|(w, x)| ((x.0, x.2 .0), w)).collect();
    let mut start: Vec<Option<f64>> = vec![None; watched.len()];
    let mut was_green: Vec<Option<bool>> = vec![None; watched.len()];
    // Each micro vehicle's link, and its entry if it is bound for a watched movement.
    let mut on: HashMap<u64, (LinkId, Entry)> = HashMap::new();
    let mut sent: Vec<f64> = vec![0.0; watched.len()];
    for minute in 1..=minutes as usize {
        let t = minute as f64 * 60.0;
        while g.lens().time() + 1e-9 < t || meso.time() + 1e-9 < t {
            if g.lens().time() + 1e-9 < t && g.lens().time() <= meso.time() + 1e-9 {
                g.frame(MICRO_STEP / LENS_MAX_SPEED);
                let m = g.lens().micro();
                let mg = m.graph();
                let now = m.time();
                for (w, &(_, _, _, line, k, r)) in watched.iter().enumerate() {
                    let green = line.is_green(now);
                    if was_green[w] == Some(false) && green {
                        start[w] = Some(now);
                        tally.greens[k][r] += 1;
                    }
                    was_green[w] = Some(green);
                }
                let mut next = HashMap::new();
                for v in m.vehicles() {
                    let l = mg.lane(v.lane).link;
                    let before = on.get(&v.id).copied();
                    if let Some((from, Some((w, came, b)))) = before {
                        if from != l && watched[w].2 == l {
                            let (k, r) = (watched[w].4, watched[w].5);
                            tally.secs[k][r][b] += now - came;
                            tally.left[k][r][b] += 1.0;
                        }
                    }
                    let entry = match before {
                        Some((from, e)) if from == l => e,
                        _ => {
                            let to = match v.route() {
                                Route::Path(p) => p.get(v.leg() + 1).map(|&x| mg.lane(x).link),
                                Route::Follow => None,
                            };
                            to.and_then(|to| by_pair.get(&(l.0, to.0))).and_then(|&w| {
                                let (k, r) = (watched[w].4, watched[w].5);
                                let b = bin(now, start[w])?;
                                tally.micro[k][r][b] += 1.0;
                                Some((w, now, b))
                            })
                        }
                    };
                    next.insert(v.id, (l, entry));
                }
                on = next;
                continue;
            }
            let m = g.lens().micro();
            for l in 0..n {
                for at_end in [false, true] {
                    meso.set_crossing_in_use(LinkId(l), at_end, m.crossing_walked(LinkId(l), at_end));
                }
            }
            let now = meso.time();
            let held: Vec<f64> = watched.iter().map(|&(l, mi, ..)| meso.movement_vehicles(LinkId(l))[mi]).collect();
            meso.step();
            for (w, &(l, mi, _, _, k, r)) in watched.iter().enumerate() {
                let s = meso.log().movement_sent[l][mi];
                let came = meso.movement_vehicles(LinkId(l))[mi] - held[w] + s - sent[w];
                if let Some(b) = bin(now, start[w]) {
                    tally.meso[k][r][b] += came;
                }
                sent[w] = s;
            }
        }
    }
    println!("{minutes} min; each tier's vehicles coming on to a movement's link a green, by seconds since its line turned green, in {BIN} s bins, and micro's seconds on the link by the bin it came on in:");
    for (k, kn) in KINDS.iter().enumerate() {
        for (r, rn) in TURNS.iter().enumerate() {
            let greens = tally.greens[k][r];
            if greens == 0 {
                continue;
            }
            let c = greens as f64;
            let row = |x: &[f64; BINS]| x.iter().map(|v| format!("{:.3}", v / c)).collect::<Vec<_>>().join(" ");
            let secs: Vec<String> = (0..BINS)
                .map(|b| if tally.left[k][r][b] > 0.0 { format!("{:.1}", tally.secs[k][r][b] / tally.left[k][r][b]) } else { "—".into() })
                .collect();
            let all = |x: &[f64; BINS]| x.iter().sum::<f64>();
            println!(
                "  {kn}, {rn}: {greens} greens; micro {:.3} and meso {:.3} a green; micro {:.1} s on the link each",
                all(&tally.micro[k][r]) / c,
                all(&tally.meso[k][r]) / c,
                all(&tally.secs[k][r]) / all(&tally.left[k][r])
            );
            println!("    micro {}", row(&tally.micro[k][r]));
            println!("    meso  {}", row(&tally.meso[k][r]));
            println!("    secs  {}", secs.join(" "));
        }
    }
    Ok(())
}
