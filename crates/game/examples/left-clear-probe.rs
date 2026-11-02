//! What each tier sends on in a left green after the walkers last hold it, in the starter city from
//! empty at the busiest hour over `minutes` of game time (default 60): the lens with walkers and
//! meso alone held for the crossings it has in use, stepped as the link probe steps them. For each
//! signalled left movement that gives way, out of a link from a gate to a signal or between
//! signals, a green runs while its line is green, amber left out; it is clear from the last step in
//! it on which a crossing over its turn, the one over its link's end or over the start of the link
//! it goes to, is in use, or from its start if none is. Each tier counts its vehicles sent on by
//! the movement before and after the green is clear, and those sent after by the movements it gives
//! way to, by the way they turn, micro's as they cross on to the link they go to and meso's from
//! its log; each tier judges the crossings by its own state on its step, meso's set from micro's.
//! It prints, by the kind of link and by the seconds of the green left once clear, each tier's
//! greens, its mean seconds held and clear, and these counts a green. A probe; output is evidence
//! about the engine, never about cities.
//!
//!     cargo run --release -p game --example left-clear-probe -- [minutes]

use std::collections::HashMap;

use game::{
    busiest_hour, meso_city, Game, MacroDefaults, MesoDefaults, MicroDefaults, PedestrianDefaults, StarterCity, LENS_MAX_SPEED, MICRO_STEP,
};
use sim_core::network::{LaneGraph, LinkId};

const KINDS: [&str; 2] = ["from a gate to a signal", "between signals"];
const CLEAR: [&str; 5] = ["none", "under 5 s", "5 to 10 s", "10 to 20 s", "20 s or more"];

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

/// The bin of a green's seconds left once clear.
fn clear_bin(s: f64) -> usize {
    match s {
        s if s < 1e-9 => 0,
        s if s < 5.0 => 1,
        s if s < 10.0 => 2,
        s if s < 20.0 => 3,
        _ => 4,
    }
}

/// One tier's current green of a left movement: seconds green, seconds held, seconds since a
/// crossing last held it, its vehicles sent in the green and since it was last held, and those
/// sent since by the movements it gives way to, straight on and right.
#[derive(Default, Clone, Copy)]
struct Green {
    secs: f64,
    held: f64,
    clear: f64,
    sent: f64,
    after: f64,
    opposing: [f64; 2],
}

/// By link kind and bin of seconds clear, for one tier: greens, and their summed seconds held
/// and clear, left-turners sent before and after clear, and the opposing sent after clear.
#[derive(Default, Clone, Copy)]
struct Row {
    greens: usize,
    held: f64,
    clear: f64,
    before: f64,
    after: f64,
    opposing: [f64; 2],
}

impl Row {
    fn add(&mut self, g: &Green) {
        self.greens += 1;
        self.held += g.held;
        self.clear += g.clear;
        self.before += g.sent - g.after;
        self.after += g.after;
        self.opposing[0] += g.opposing[0];
        self.opposing[1] += g.opposing[1];
    }
}

/// Advances one tier's green of each left movement by a step of `dt` s at `now`, given each
/// watched movement's vehicles sent in the step and whether each left movement is held by a
/// crossing, and files each green that ends.
fn advance(lefts: &[Left], greens: &mut [Option<Green>], rows: &mut [[Row; 5]; 2], now: f64, dt: f64, sent: &[f64], held: &[bool]) {
    for (i, x) in lefts.iter().enumerate() {
        if x.line.is_green(now) {
            let g = greens[i].get_or_insert_with(Green::default);
            g.secs += dt;
            if held[i] {
                g.held += dt;
                g.clear = 0.0;
                g.after = 0.0;
                g.opposing = [0.0; 2];
            } else {
                g.clear += dt;
            }
            g.sent += sent[x.watched];
            if !held[i] {
                g.after += sent[x.watched];
                for &(w, r) in &x.opposing {
                    g.opposing[r - 1] += sent[w];
                }
            }
        } else if let Some(g) = greens[i].take() {
            rows[x.kind][clear_bin(g.clear)].add(&g);
        }
    }
}

/// A left movement watched: its link, the link it goes to, its line, kind, its index among the
/// watched movements and those of the movements it gives way to, with their turns.
struct Left {
    link: LinkId,
    to: LinkId,
    line: sim_core::micro::StopLine,
    kind: usize,
    watched: usize,
    opposing: Vec<(usize, usize)>,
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
    // Every movement, as (link, index, link it goes to), and the left movements watched.
    let mut all = Vec::new();
    for l in 0..n {
        for (mi, mv) in meso.movements(LinkId(l)).iter().enumerate() {
            all.push((l, mi, mv.to.0));
        }
    }
    let by_pair: HashMap<(usize, usize), usize> = all.iter().enumerate().map(|(w, x)| ((x.0, x.2), w)).collect();
    let mut lefts = Vec::new();
    for l in 0..n {
        let link = gr.link(LinkId(l));
        if edge(link.to) {
            continue;
        }
        for mv in meso.movements(LinkId(l)) {
            let (Some(line), Some(y)) = (mv.signal, &mv.yields) else { continue };
            if turn(&gr, LinkId(l), mv.to) != 0 {
                continue;
            }
            let opposing = y.to.iter().map(|&(a, b)| (by_pair[&(a.0, b.0)], turn(&gr, a, b))).filter(|x| x.1 > 0).collect();
            lefts.push(Left {
                link: LinkId(l),
                to: mv.to,
                line,
                kind: usize::from(!edge(link.from)),
                watched: by_pair[&(l, mv.to.0)],
                opposing,
            });
        }
    }
    let (mut micro_rows, mut meso_rows) = ([[Row::default(); 5]; 2], [[Row::default(); 5]; 2]);
    let (mut micro_greens, mut meso_greens) = (vec![None; lefts.len()], vec![None; lefts.len()]);
    let mut was: HashMap<u64, LinkId> = HashMap::new();
    let end = minutes * 60.0 - 1e-9;
    while g.lens().time() < end || meso.time() < end {
        if g.lens().time() <= meso.time() + 1e-9 && g.lens().time() < end {
            g.frame(MICRO_STEP / LENS_MAX_SPEED);
            let m = g.lens().micro();
            let mut sent = vec![0.0; all.len()];
            let mut on = HashMap::new();
            for v in m.vehicles() {
                let l = gr.lane(v.lane).link;
                on.insert(v.id, l);
                if let Some(&from) = was.get(&v.id) {
                    if from != l {
                        if let Some(&w) = by_pair.get(&(from.0, l.0)) {
                            sent[w] += 1.0;
                        }
                    }
                }
            }
            was = on;
            let held: Vec<bool> = lefts.iter().map(|x| m.crossing_walked(x.link, true) || m.crossing_walked(x.to, false)).collect();
            advance(&lefts, &mut micro_greens, &mut micro_rows, m.time(), MICRO_STEP, &sent, &held);
            continue;
        }
        let m = g.lens().micro();
        for l in 0..n {
            for at_end in [false, true] {
                meso.set_crossing_in_use(LinkId(l), at_end, m.crossing_walked(LinkId(l), at_end));
            }
        }
        let now = meso.time();
        let before: Vec<f64> = all.iter().map(|&(l, mi, _)| meso.log().movement_sent[l].get(mi).copied().unwrap_or(0.0)).collect();
        let held: Vec<bool> = lefts.iter().map(|x| meso.crossing_walked(x.link, true) || meso.crossing_walked(x.to, false)).collect();
        meso.step();
        let sent: Vec<f64> = all.iter().zip(&before).map(|(&(l, mi, _), b)| meso.log().movement_sent[l][mi] - b).collect();
        advance(&lefts, &mut meso_greens, &mut meso_rows, now, meso.dt(), &sent, &held);
    }
    println!("{minutes} min; a left movement's green by the seconds left once the walkers last hold it, each tier's left-turners sent before and after, and the opposing vehicles sent after:");
    for (k, kn) in KINDS.iter().enumerate() {
        println!("  {kn}:");
        for (b, bn) in CLEAR.iter().enumerate() {
            for (name, x) in [("micro", micro_rows[k][b]), ("meso", meso_rows[k][b])] {
                if x.greens == 0 {
                    continue;
                }
                let c = x.greens as f64;
                println!(
                    "    clear {bn}, {name}: {} greens, held {:.2} s, clear {:.2} s; left-turners before {:.3}, after {:.3}; after, opposing straight {:.3}, right {:.3}",
                    x.greens,
                    x.held / c,
                    x.clear / c,
                    x.before / c,
                    x.after / c,
                    x.opposing[0] / c,
                    x.opposing[1] / c
                );
            }
        }
    }
    Ok(())
}
