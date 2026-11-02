//! How much of what micro holds on a link into a signal beyond what meso holds there its
//! straight-on vehicles that turn right at the next link's end make, in the starter city from
//! empty at the busiest hour over `minutes` of game time (default 60): the lens with walkers and
//! meso alone held for the crossings they have in use, stepped as the link probe steps them. Before
//! each of meso's steps, on each link from a gate to a signal and between signals, meso's vehicles
//! bound for each movement are summed by the way the movement turns, and micro's vehicles on the
//! link by the way each turns over its end; micro's straight-on vehicles are further split by
//! whether they turn right at the next link's end and whether they are in the kerb lane. It prints
//! the means over those steps, by the kind of link and for the links where micro holds the most
//! beyond meso. A probe; output is evidence about the engine, never about cities.
//!
//!     cargo run --release -p game --example surplus-split-probe -- [minutes]

use game::{
    busiest_hour, meso_city, Game, MacroDefaults, MesoDefaults, MicroDefaults, PedestrianDefaults, StarterCity, LENS_MAX_SPEED, MICRO_STEP,
};
use sim_core::micro::Route;
use sim_core::network::{LaneGraph, LinkId};

const KINDS: [&str; 2] = ["from a gate to a signal", "between signals"];
/// Micro's groups: left, straight on and right at the next link's end in the kerb lane, the same
/// in another lane, straight on otherwise, right.
const GROUPS: usize = 5;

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
    // Summed over the samples, by link: micro's groups, and meso's by turn.
    let mut micro = vec![[0.0; GROUPS]; n];
    let mut meso_by = vec![[0.0; 3]; n];
    let mut samples = 0usize;
    while g.lens().time() < minutes * 60.0 - 1e-9 || meso.time() < minutes * 60.0 - 1e-9 {
        if g.lens().time() <= meso.time() + 1e-9 && g.lens().time() < minutes * 60.0 - 1e-9 {
            g.frame(MICRO_STEP / LENS_MAX_SPEED);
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
            let group = match turn(&gr, l, to) {
                0 => 0,
                2 => 4,
                _ => {
                    let right_next = kind[to.0].is_some() && path.get(v.leg() + 2).is_some_and(|&x| turn(&gr, to, gr.lane(x).link) == 2);
                    match (right_next, gr.lane(v.lane).index == 0) {
                        (true, true) => 1,
                        (true, false) => 2,
                        (false, _) => 3,
                    }
                }
            };
            micro[l.0][group] += 1.0;
        }
        for l in 0..n {
            if kind[l].is_none() {
                continue;
            }
            for (mi, x) in meso.movement_vehicles(LinkId(l)).into_iter().enumerate() {
                meso_by[l][turns[l][mi]] += x;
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
    let s = samples as f64;
    let line = |mi: &[f64; GROUPS], me: &[f64; 3]| {
        let (mt, et): (f64, f64) = (mi.iter().sum(), me.iter().sum());
        format!(
            "micro {:.2}, meso {:.2}, beyond {:.2}; left {:.2} against {:.2}; straight on {:.2} against {:.2}, of micro's right next in the kerb lane {:.2}, in another {:.2}, otherwise {:.2}; right {:.2} against {:.2}",
            mt / s,
            et / s,
            (mt - et) / s,
            mi[0] / s,
            me[0] / s,
            (mi[1] + mi[2] + mi[3]) / s,
            me[1] / s,
            mi[1] / s,
            mi[2] / s,
            mi[3] / s,
            mi[4] / s,
            me[2] / s
        )
    };
    println!("{minutes} min, {samples} samples; mean vehicles on a link, micro by its vehicles' turn over the link's end, meso by its movements':");
    for (k, kn) in KINDS.iter().enumerate() {
        let (mut mi, mut me) = ([0.0; GROUPS], [0.0; 3]);
        let mut links = 0;
        for l in (0..n).filter(|&l| kind[l] == Some(k)) {
            links += 1;
            for (a, b) in mi.iter_mut().zip(micro[l]) {
                *a += b;
            }
            for (a, b) in me.iter_mut().zip(meso_by[l]) {
                *a += b;
            }
        }
        println!("  {kn}, {links} links, summed: {}", line(&mi, &me));
    }
    let mut order: Vec<usize> = (0..n).filter(|&l| kind[l].is_some()).collect();
    let beyond = |l: usize| micro[l].iter().sum::<f64>() - meso_by[l].iter().sum::<f64>();
    order.sort_by(|&a, &b| beyond(b).total_cmp(&beyond(a)));
    println!("  the links where micro holds the most beyond meso:");
    for &l in order.iter().take(8) {
        println!("    {l}, {}: {}", KINDS[kind[l].unwrap()], line(&micro[l], &meso_by[l]));
    }
    Ok(())
}
