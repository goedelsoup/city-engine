//! What holds micro's left turn in a green that ends with a queue, on a link from a gate to a
//! signal or between signals, over route seeds, in the starter city from empty at the busiest hour
//! over `minutes` of game time (default 60): for each of `seeds` lens route seeds from 1 (default
//! 6), the lens with walkers, as the level has it. Left turns, left-turners and their sends are the
//! left-trials probe's; a green and the queue it ends with are the left-per-green probe's. Within
//! it, the left turn is on an arrow while its own line is green and no line of the movements it
//! gives way to, by meso's, is green or amber; permissive with a crossing in use or with both free,
//! as the left-head probe has it, while one of them is; and on amber while its own line is amber.
//! Over each part, its seconds, the seconds some left-turner stands below 0.1 m/s in the pocket
//! within 8 m of its end, and the sends are summed. It prints, for each seed and over all of them,
//! by the kind of link, for greens that end with a queue and those that end with none, the greens
//! and, a green on the mean, each part's seconds, the seconds its head stood, and its sends.
//! A probe; output is evidence about the engine, never about cities.
//!
//!     cargo run --release -p game --example left-green-head-probe -- [minutes] [seeds]

use std::collections::HashMap;

use game::{
    busiest_hour, meso_city, Game, MacroDefaults, MesoDefaults, MicroDefaults, PedestrianDefaults, StarterCity, LENS_MAX_SPEED, MICRO_STEP,
};
use sim_core::micro::{Route, StopLine, Vehicle};
use sim_core::network::{LaneGraph, LinkId};

const KINDS: [&str; 2] = ["from a gate", "between signals"];
const PARTS: [&str; 4] = ["arrow", "permissive, crossing in use", "permissive, crossings free", "amber"];
const ENDS: [&str; 2] = ["ending with a queue", "ending with none"];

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

/// The link a micro vehicle goes on to next, if it follows a path.
fn next_link(g: &LaneGraph, v: &Vehicle) -> Option<LinkId> {
    match v.route() {
        Route::Path(p) => p.get(v.leg() + 1).map(|&x| g.lane(x).link),
        Route::Follow => None,
    }
}

fn open(s: &StopLine, t: f64) -> bool {
    s.is_green(t) || s.is_amber(t)
}

/// A left turn watched: its link, the link it goes to, its line, kind of link, and the lines of
/// the movements it gives way to.
struct Left {
    link: usize,
    to: LinkId,
    line: StopLine,
    kind: usize,
    opposed: Vec<StopLine>,
}

impl Left {
    /// The part of its green the left turn is in at `t`, by `walked(link, at_end)` for its
    /// crossings, if its line is green or amber.
    fn part(&self, t: f64, walked: impl Fn(LinkId, bool) -> bool) -> Option<usize> {
        if !open(&self.line, t) {
            None
        } else if self.line.is_amber(t) {
            Some(3)
        } else if !self.opposed.iter().any(|o| open(o, t)) {
            Some(0)
        } else if walked(LinkId(self.link), true) || walked(self.to, false) {
            Some(1)
        } else {
            Some(2)
        }
    }
}

/// One green's, or a sum of greens': seconds of each part, seconds its head stood in each, and
/// sends in each.
#[derive(Default, Clone, Copy)]
struct Green {
    seconds: [f64; 4],
    head: [f64; 4],
    sent: [f64; 4],
}

fn add(a: &mut Green, b: &Green) {
    for s in 0..4 {
        a.seconds[s] += b.seconds[s];
        a.head[s] += b.head[s];
        a.sent[s] += b.sent[s];
    }
}

/// By kind of link and by the green's end: greens and their sums.
type Rows = [[(f64, Green); 2]; 2];

fn main() -> Result<(), String> {
    let mut args = std::env::args().skip(1);
    let minutes: f64 = args.next().map_or(Ok(60.0), |a| a.parse().map_err(|e| format!("{a}: {e}")))?;
    let seeds: u64 = args.next().map_or(Ok(6), |a| a.parse().map_err(|e| format!("{a}: {e}")))?;
    let root = pack::repo_root()?;
    let text = std::fs::read_to_string(root.join("starter-city.toml")).map_err(|e| e.to_string())?;
    let mut city = StarterCity::parse(&text)?;
    let (micro_d, meso_d, macro_d) = (MicroDefaults::load(&root)?, MesoDefaults::load(&root)?, MacroDefaults::load(&root)?);
    let peak = busiest_hour(&city, &macro_d);
    city.demand.starts_at = peak as f64;
    let p = PedestrianDefaults::load(&root)?;
    let meso = meso_city(&city, &meso_d, &macro_d, peak);
    let gr = meso.graph().clone();
    let n = gr.link_count();
    let edge = |j| {
        let q = gr.junction(j).position;
        q[0].min(q[1]) < city.grid.edge - 1e-6
            || q[0].max(q[1]) > city.grid.edge + (city.grid.columns.max(city.grid.rows) - 1) as f64 * city.grid.block + 1e-6
    };
    let mut lefts = Vec::new();
    for l in 0..n {
        let link = gr.link(LinkId(l));
        if edge(link.to) {
            continue;
        }
        for mv in meso.movements(LinkId(l)) {
            let Some(line) = mv.signal else { continue };
            if turn(&gr, LinkId(l), mv.to) != 0 {
                continue;
            }
            let opposed = mv
                .yields
                .as_ref()
                .map_or(Vec::new(), |y| y.to.iter().filter_map(|&(a, b)| meso.movements(a).iter().find(|o| o.to == b)?.signal).collect());
            lefts.push(Left { link: l, to: mv.to, line, kind: usize::from(!edge(link.from)), opposed });
        }
    }
    let by_pair: HashMap<(usize, usize), usize> = lefts.iter().enumerate().map(|(w, x)| ((x.link, x.to.0), w)).collect();
    let show = |c: &Rows| {
        for (k, kn) in KINDS.iter().enumerate() {
            println!("    {kn}:");
            for (e, en) in ENDS.iter().enumerate() {
                let (greens, s) = c[k][e];
                let g = greens.max(1.0);
                println!("      {en}: {greens:.0} greens; a green on the mean:");
                for (i, pn) in PARTS.iter().enumerate() {
                    println!(
                        "        {pn}: seconds {:.2}, head standing {:.2}, sends {:.2}",
                        s.seconds[i] / g,
                        s.head[i] / g,
                        s.sent[i] / g
                    );
                }
            }
        }
    };
    let mut all: Rows = Default::default();
    for seed in 1..=seeds {
        let mut rows: Rows = Default::default();
        let mut g = Game::with_seed(&city, micro_d.clone(), &meso_d, &macro_d, seed);
        g.set_walkers(&p)?;
        g.set_speed(LENS_MAX_SPEED);
        let mut was: HashMap<u64, (LinkId, Option<LinkId>)> = HashMap::new();
        let mut open: Vec<Option<Green>> = vec![None; lefts.len()];
        let end = minutes * 60.0 - 1e-9;
        while g.lens().time() < end {
            g.frame(MICRO_STEP / LENS_MAX_SPEED);
            let m = g.lens().micro();
            let t = m.time();
            let parts: Vec<Option<usize>> = lefts.iter().map(|x| x.part(t, |l, e| m.crossing_walked(l, e))).collect();
            let mut now_on = HashMap::new();
            let mut sent = vec![0.0; lefts.len()];
            let mut head = vec![false; lefts.len()];
            let mut queue = vec![false; lefts.len()];
            for v in m.vehicles() {
                let l = gr.lane(v.lane).link;
                let next = next_link(&gr, v);
                if let Some(&(from, Some(planned))) = was.get(&v.id) {
                    if from != l && planned == l {
                        if let Some(&w) = by_pair.get(&(from.0, planned.0)) {
                            sent[w] += 1.0;
                        }
                    }
                }
                if let Some(&w) = next.and_then(|next| by_pair.get(&(l.0, next.0))) {
                    if v.lane == gr.link(l).lanes[2] && v.v < 0.1 {
                        queue[w] = true;
                        head[w] |= gr.lane_length(v.lane) - v.s < 8.0;
                    }
                }
                now_on.insert(v.id, (l, next));
            }
            was = now_on;
            for (w, x) in lefts.iter().enumerate() {
                match (&mut open[w], parts[w]) {
                    (None, Some(0..=2)) if t > 600.0 && x.line.since_green_end(t) > x.line.amber => {
                        open[w] = Some(Green::default());
                    }
                    (Some(o), Some(s)) => {
                        o.seconds[s] += MICRO_STEP;
                        o.sent[s] += sent[w];
                        if head[w] {
                            o.head[s] += MICRO_STEP;
                        }
                    }
                    (Some(o), None) => {
                        let r = &mut rows[x.kind][usize::from(!queue[w])];
                        r.0 += 1.0;
                        add(&mut r.1, o);
                        open[w] = None;
                    }
                    _ => {}
                }
            }
        }
        println!("  seed {seed}:");
        show(&rows);
        for k in 0..2 {
            for e in 0..2 {
                all[k][e].0 += rows[k][e].0;
                add(&mut all[k][e].1, &rows[k][e].1);
            }
        }
    }
    println!("  all seeds:");
    show(&all);
    Ok(())
}
