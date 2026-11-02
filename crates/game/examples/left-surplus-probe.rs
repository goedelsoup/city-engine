//! Whether micro holds more vehicles than meso on a link into a signal because more come or because
//! each stays longer, by the way they turn over its end, in the starter city from empty at the
//! busiest hour over `minutes` of game time (default 60): the lens with walkers and meso alone held
//! for the crossings they have in use, stepped as the link probe steps them. Before each of meso's
//! steps, on each link from a gate to a signal and between signals, each tier's vehicles are summed
//! by the way they turn over its end, micro's by each vehicle's next leg and meso's by its
//! movements; each tier's vehicles leaving the link by each turn are counted, micro's as they cross
//! on to the next link and meso's as its movements send them. The mean held over the sent gives the
//! seconds each spends there. Each micro step, each micro vehicle on such a link is further counted
//! as moving, at or above 0.1 m/s, while its line is green or while it is not; or standing: while
//! its line is not green; while a crossing holds its next turn, the one over its link's end or over
//! the start of the link it goes on to; while it waits at its lane's end to give way, as micro's
//! log names it; or with its way open, behind a standing vehicle, behind a moving one, or with none
//! ahead. It prints these, by the kind of link and the turn; each tier's share of a cycle its lines
//! are green, by the turns they serve; and the links between signals where micro holds the most
//! left-turners beyond meso. A probe; output is evidence about the engine, never about cities.
//!
//!     cargo run --release -p game --example left-surplus-probe -- [minutes]

use std::collections::{HashMap, HashSet};

use game::{
    busiest_hour, meso_city, Game, MacroDefaults, MesoDefaults, MicroDefaults, PedestrianDefaults, StarterCity, LENS_MAX_SPEED, MICRO_STEP,
};
use sim_core::micro::Route;
use sim_core::network::{LaneGraph, LinkId};

const STOOD: f64 = 0.1;
const KINDS: [&str; 2] = ["from a gate to a signal", "between signals"];
const TURNS: [&str; 3] = ["left", "straight on", "right"];
const WHY: [&str; 8] = [
    "moving, green",
    "moving, not green",
    "standing, not green",
    "standing for walkers",
    "giving way",
    "open, behind a standing vehicle",
    "open, behind a moving vehicle",
    "open, none ahead",
];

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
    let gr = meso.graph().clone();
    let n = gr.link_count();
    let turns: Vec<Vec<usize>> = (0..n).map(|l| meso.movements(LinkId(l)).iter().map(|mv| turn(&gr, LinkId(l), mv.to)).collect()).collect();
    let edge = |j| {
        let q = gr.junction(j).position;
        q[0].min(q[1]) < city.grid.edge - 1e-6
            || q[0].max(q[1]) > city.grid.edge + (city.grid.columns.max(city.grid.rows) - 1) as f64 * city.grid.block + 1e-6
    };
    let kind: Vec<Option<usize>> = (0..n)
        .map(|l| {
            let link = gr.link(LinkId(l));
            if edge(link.to) {
                None
            } else if edge(link.from) {
                Some(0)
            } else {
                Some(1)
            }
        })
        .collect();
    // By link and turn: each tier's vehicles held, summed over the samples, and sent.
    let (mut micro_on, mut meso_on) = (vec![[0.0; 3]; n], vec![[0.0; 3]; n]);
    let mut micro_sent = vec![[0.0; 3]; n];
    let mut secs = [[[0.0; 8]; 3]; 2];
    let mut samples = 0usize;
    let mut was: HashMap<u64, LinkId> = HashMap::new();
    let end = minutes * 60.0 - 1e-9;
    while g.lens().time() < end || meso.time() < end {
        if g.lens().time() <= meso.time() + 1e-9 && g.lens().time() < end {
            g.frame(MICRO_STEP / LENS_MAX_SPEED);
            let m = g.lens().micro();
            let t = m.time();
            let giving: HashSet<u64> = m.giving_way().iter().map(|x| x.0).collect();
            let mut on: HashMap<usize, Vec<(f64, f64)>> = HashMap::new();
            for v in m.vehicles() {
                on.entry(v.lane.0).or_default().push((v.s, v.v));
            }
            let mut now = HashMap::new();
            for v in m.vehicles() {
                let l = gr.lane(v.lane).link;
                now.insert(v.id, l);
                if let Some(&from) = was.get(&v.id) {
                    if from != l && kind[from.0].is_some() {
                        micro_sent[from.0][turn(&gr, from, l)] += 1.0;
                    }
                }
                let Some(k) = kind[l.0] else { continue };
                let Route::Path(path) = v.route() else { continue };
                let Some(to) = path.get(v.leg() + 1).map(|&x| gr.lane(x).link) else { continue };
                let r = turn(&gr, l, to);
                let red = m.stop_line(v.lane).is_some_and(|s| !s.is_green(t));
                let why = if v.v >= STOOD {
                    usize::from(red)
                } else if red {
                    2
                } else if m.crossing_walked(l, true) || m.crossing_walked(to, false) {
                    3
                } else if giving.contains(&v.id) {
                    4
                } else {
                    match on[&v.lane.0].iter().filter(|x| x.0 > v.s).min_by(|a, b| a.0.total_cmp(&b.0)) {
                        Some(x) if x.1 < STOOD => 5,
                        Some(_) => 6,
                        None => 7,
                    }
                };
                secs[k][r][why] += MICRO_STEP;
            }
            was = now;
            continue;
        }
        let m = g.lens().micro();
        for v in m.vehicles() {
            let l = gr.lane(v.lane).link;
            if kind[l.0].is_none() {
                continue;
            }
            let Route::Path(path) = v.route() else { continue };
            let Some(to) = path.get(v.leg() + 1).map(|&x| gr.lane(x).link) else { continue };
            micro_on[l.0][turn(&gr, l, to)] += 1.0;
        }
        for l in (0..n).filter(|&l| kind[l].is_some()) {
            for (mi, x) in meso.movement_vehicles(LinkId(l)).into_iter().enumerate() {
                meso_on[l][turns[l][mi]] += x;
            }
        }
        samples += 1;
        for l in 0..n {
            for at_end in [false, true] {
                meso.set_crossing_in_use(LinkId(l), at_end, m.crossing_walked(LinkId(l), at_end));
            }
        }
        meso.step();
    }
    let mut meso_sent = vec![[0.0; 3]; n];
    for l in (0..n).filter(|&l| kind[l].is_some()) {
        for (mi, &x) in meso.log().movement_sent[l].iter().enumerate() {
            meso_sent[l][turns[l][mi]] += x;
        }
    }
    let (s, span) = (samples as f64, minutes * 60.0);
    println!("{minutes} min, {samples} samples; mean held on links into a signal, sent, and seconds each, micro against meso:");
    for (k, kn) in KINDS.iter().enumerate() {
        for (r, rn) in TURNS.iter().enumerate() {
            let links = (0..n).filter(|&l| kind[l] == Some(k));
            let (mut mo, mut eo, mut ms, mut es) = (0.0, 0.0, 0.0f64, 0.0);
            for l in links {
                mo += micro_on[l][r] / s;
                eo += meso_on[l][r] / s;
                ms += micro_sent[l][r];
                es += meso_sent[l][r];
            }
            println!(
                "  {kn}, {rn}: held {mo:.2} against {eo:.2}; sent {ms:.0} against {es:.1}; {:.2} s each against {:.2}",
                mo * span / ms.max(1.0),
                eo * span / es.max(1.0)
            );
            let row: Vec<String> = WHY.iter().enumerate().map(|(w, wn)| format!("{wn} {:.2}", secs[k][r][w] / ms.max(1.0))).collect();
            println!("    micro's seconds each: {}", row.join(", "));
        }
    }
    // Each tier's green share by the turn a line serves: micro's lanes, by each turn its
    // successors take, and meso's movements, with their lanes.
    let share = |x: &sim_core::micro::StopLine| (x.green_end - x.green_start).rem_euclid(x.cycle) / x.cycle;
    let (mut mg, mut eg) = ([[(0.0, 0usize); 3]; 2], [[(0.0, 0.0, 0usize); 3]; 2]);
    let m = g.lens().micro();
    for l in (0..n).filter(|&l| kind[l].is_some()) {
        let k = kind[l].unwrap();
        for &lane in &gr.link(LinkId(l)).lanes {
            let Some(line) = m.stop_line(lane) else { continue };
            let mut served: Vec<usize> = gr.successors(lane).iter().map(|&x| turn(&gr, LinkId(l), gr.lane(x).link)).collect();
            served.sort_unstable();
            served.dedup();
            for r in served {
                mg[k][r].0 += share(line);
                mg[k][r].1 += 1;
            }
        }
        for (mi, mv) in meso.movements(LinkId(l)).iter().enumerate() {
            let Some(line) = mv.signal else { continue };
            let r = turns[l][mi];
            eg[k][r].0 += share(&line);
            eg[k][r].1 += mv.lanes as f64;
            eg[k][r].2 += 1;
        }
    }
    println!(
        "  green share of a cycle, micro's lines by the turns their lanes serve against meso's movements, and meso's lanes a movement:"
    );
    for (k, kn) in KINDS.iter().enumerate() {
        let row: Vec<String> = TURNS
            .iter()
            .enumerate()
            .map(|(r, rn)| {
                let (a, b) = (mg[k][r], eg[k][r]);
                format!(
                    "{rn} {:.3} over {} lanes against {:.3}, {:.2} lanes",
                    a.0 / a.1.max(1) as f64,
                    a.1,
                    b.0 / b.2.max(1) as f64,
                    b.1 / b.2.max(1) as f64
                )
            })
            .collect();
        println!("    {kn}: {}", row.join("; "));
    }
    let mut order: Vec<usize> = (0..n).filter(|&l| kind[l] == Some(1)).collect();
    let beyond = |l: usize| micro_on[l][0] - meso_on[l][0];
    order.sort_by(|&a, &b| beyond(b).total_cmp(&beyond(a)));
    println!("  the links between signals where micro holds the most left-turners beyond meso:");
    for &l in order.iter().take(6) {
        println!(
            "    {l}: held {:.2} against {:.2}; sent {:.0} against {:.1}",
            micro_on[l][0] / s,
            meso_on[l][0] / s,
            micro_sent[l][0],
            meso_sent[l][0]
        );
    }
    Ok(())
}
