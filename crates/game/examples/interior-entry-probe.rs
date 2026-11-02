//! Where each tier's vehicles coming on to a link between signals come from, over route seeds, in
//! the starter city from empty at the busiest hour over `minutes` of game time (default 60): for
//! each of `seeds` lens route seeds from 1 (default 6), the lens with walkers and meso alone held
//! for the crossings it has in use, stepped as the link probe steps them. Micro's vehicles are
//! counted as they come on to a link between signals, by the link they came from: one from a gate,
//! one between signals, or none, placed there; and by whether their next leg goes straight on.
//! Meso's are the vehicles its movements into such links have sent, by the link they come from, and
//! those bound straight on the share of them its turning shares give. Micro's missed turns over the
//! run, anywhere, are read from its log. It prints, for each seed and on the mean over them, each
//! tier's vehicles come on from each, those bound straight on, micro's missed turns and the
//! vehicles held at the end by the kind of link. A probe; output is evidence about the engine,
//! never about cities.
//!
//!     cargo run --release -p game --example interior-entry-probe -- [minutes] [seeds]

use std::collections::HashMap;

use game::{
    busiest_hour, meso_city, Game, MacroDefaults, MesoDefaults, MicroDefaults, PedestrianDefaults, StarterCity, LENS_MAX_SPEED, MICRO_STEP,
};
use sim_core::micro::Route;
use sim_core::network::{LaneGraph, LinkId};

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

/// One tier's count over a run: vehicles come on to links between signals from a gate's link,
/// from another between signals and placed there, those bound straight on, and missed turns.
#[derive(Default, Clone, Copy)]
struct Count {
    from: [f64; 3],
    straight: f64,
    missed: f64,
    held: [f64; 3],
}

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
    if !p.meso_holds {
        return Err("meso-walker-holds does not hand meso the crossings".into());
    }
    let mut runs = Vec::new();
    for seed in 1..=seeds {
        let mut g = Game::with_seed(&city, micro_d.clone(), &meso_d, &macro_d, seed);
        g.set_walkers(&p)?;
        g.set_speed(LENS_MAX_SPEED);
        let mut meso = meso_city(&city, &meso_d, &macro_d, peak);
        let gr = meso.graph().clone();
        let n = gr.link_count();
        let edge = |j| {
            let q = gr.junction(j).position;
            q[0].min(q[1]) < city.grid.edge - 1e-6
                || q[0].max(q[1]) > city.grid.edge + (city.grid.columns.max(city.grid.rows) - 1) as f64 * city.grid.block + 1e-6
        };
        // Each link's kind: 0 from a gate to a signal, 1 between signals, 2 any other.
        let kind: Vec<usize> = (0..n)
            .map(|l| {
                let link = gr.link(LinkId(l));
                if edge(link.to) {
                    2
                } else {
                    usize::from(!edge(link.from))
                }
            })
            .collect();
        let mut mesoc = Count::default();
        let mut micro = Count::default();
        let mut was: HashMap<u64, LinkId> = HashMap::new();
        let end = minutes * 60.0 - 1e-9;
        while g.lens().time() < end || meso.time() < end {
            if g.lens().time() <= meso.time() + 1e-9 && g.lens().time() < end {
                g.frame(MICRO_STEP / LENS_MAX_SPEED);
                let m = g.lens().micro();
                let mut now = HashMap::new();
                for v in m.vehicles() {
                    let l = gr.lane(v.lane).link;
                    let before = was.get(&v.id).copied();
                    if kind[l.0] == 1 && before != Some(l) {
                        let from = before.map_or(2, |b| kind[b.0].min(1));
                        micro.from[from] += 1.0;
                        if let Route::Path(path) = v.route() {
                            if path.get(v.leg() + 1).is_some_and(|&x| turn(&gr, l, gr.lane(x).link) == 1) {
                                micro.straight += 1.0;
                            }
                        }
                    }
                    now.insert(v.id, l);
                }
                was = now;
                continue;
            }
            let m = g.lens().micro();
            for l in 0..n {
                for at_end in [false, true] {
                    meso.set_crossing_in_use(LinkId(l), at_end, m.crossing_walked(LinkId(l), at_end));
                }
            }
            meso.step();
        }
        micro.missed = g.lens().micro().log().missed as f64;
        for v in g.lens().micro().vehicles() {
            micro.held[kind[gr.lane(v.lane).link.0]] += 1.0;
        }
        for (l, &k) in kind.iter().enumerate() {
            mesoc.held[k] += meso.link_vehicles(LinkId(l));
        }
        for l in 0..n {
            for (mi, mv) in meso.movements(LinkId(l)).iter().enumerate() {
                if kind[mv.to.0] != 1 {
                    continue;
                }
                let sent = meso.log().movement_sent[l].get(mi).copied().unwrap_or(0.0);
                mesoc.from[kind[l].min(1)] += sent;
                let to = meso.movements(mv.to);
                let shares = meso.turns(mv.to);
                mesoc.straight += sent * to.iter().zip(shares).filter(|(x, _)| turn(&gr, mv.to, x.to) == 1).map(|x| x.1).sum::<f64>();
            }
        }
        runs.push((seed, micro, mesoc));
    }
    println!("{minutes} min; vehicles come on to links between signals, by the link they came from, those bound straight on, and micro's missed turns:");
    let line = |c: &Count| {
        format!(
            "from a gate's link {:.1}, from between signals {:.1}, placed {:.1}, all {:.1}; bound straight on {:.1} ({:.3}); held at the end on links from a gate {:.1}, between signals {:.1}, others {:.1}",
            c.from[0],
            c.from[1],
            c.from[2],
            c.from.iter().sum::<f64>(),
            c.straight,
            c.straight / c.from.iter().sum::<f64>().max(1.0),
            c.held[0],
            c.held[1],
            c.held[2]
        )
    };
    let mut mean = (Count::default(), Count::default());
    for (seed, micro, mesoc) in &runs {
        println!("  seed {seed}: micro {}; missed {:.0}", line(micro), micro.missed);
        println!("          meso {}", line(mesoc));
        for (a, b) in [(&mut mean.0, micro), (&mut mean.1, mesoc)] {
            for i in 0..3 {
                a.from[i] += b.from[i] / runs.len() as f64;
            }
            a.straight += b.straight / runs.len() as f64;
            a.missed += b.missed / runs.len() as f64;
            for i in 0..3 {
                a.held[i] += b.held[i] / runs.len() as f64;
            }
        }
    }
    println!("  mean: micro {}; missed {:.1}", line(&mean.0), mean.0.missed);
    println!("        meso {}", line(&mean.1));
    Ok(())
}
