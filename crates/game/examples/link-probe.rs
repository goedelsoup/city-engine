//! Where the starter city's time goes on each tier, link by link, on the meso example's run: the
//! lens with the whole city in view and meso alone, from empty at the busiest hour, without walkers unless WALKERS is set,
//! over `minutes` of game time (default 10), the lens read after each of its steps and meso
//! stepped to each minute after it, as that example steps it. For each tier
//! it sums the vehicle-seconds on each link, micro's vehicles on any of its lanes and meso's in
//! its cells or reaching speed, and prints them over the vehicles that entered: by the kind of
//! link, from a gate to a signal, between signals, from a signal to a gate, with meso's time
//! reaching speed, each tier's lost time, its vehicle-seconds less the metres it logged over v0,
//! and micro's
//! time by meso's cells along each kind of link, with micro's time stood and lost
//! slowing and not and its lane changes in each and meso's lost at its curve's speed, q(k)/k for
//! the cell's density, and micro's
//! vehicle-seconds stood, below 0.1 m/s, the seconds it lost moving against driving at v0
//! while slowing and while not, its stops and its lane changes there; then what IDM loses
//! slowing from v0 to a stand on an empty road, as a link from a gate is long and far; each tier's
//! time on the links into a signal by the way its vehicles turn next, and the vehicles leaving
//! them by each turn with each tier's time on the link for each; and the links
//! where the tiers differ most. SEED, if set, draws the lens's routes from another seed than the
//! game's. WALKERS, if set, puts walkers on the lens's crossings, as the game does; meso alone
//! is handed the crossings they have in use as it steps if meso-walker-holds is live-crossings,
//! and otherwise has none; with LAGWALK set too, a queue it holds for them is held back by the
//! head lag once they clear, as from a green's start. A probe; output is evidence about the
//! engine, never about cities.
//!
//!     [SEED=n] [WALKERS=1 [LAGWALK=1]] cargo run --release -p game --example link-probe -- [minutes]

use game::{
    busiest_hour, meso_city, Game, MacroDefaults, MesoDefaults, MicroDefaults, PedestrianDefaults, StarterCity, LENS_MAX_SPEED, MICRO_STEP,
};
use std::collections::HashMap;

use sim_core::idm::IdmParams;
use sim_core::micro::Route;
use sim_core::network::{LaneGraph, LaneId, LinkId};

/// Below this speed a micro vehicle counts as stood, m/s.
const STOOD: f64 = 0.1;

fn main() -> Result<(), String> {
    let minutes: f64 = std::env::args().nth(1).map_or(Ok(10.0), |a| a.parse().map_err(|e| format!("{a}: {e}")))?;
    let root = pack::repo_root()?;
    let text = std::fs::read_to_string(root.join("starter-city.toml")).map_err(|e| e.to_string())?;
    let mut city = StarterCity::parse(&text)?;
    let (micro_d, meso_d, macro_d) = (MicroDefaults::load(&root)?, MesoDefaults::load(&root)?, MacroDefaults::load(&root)?);
    let peak = busiest_hour(&city, &macro_d);
    city.demand.starts_at = peak as f64;
    let mut g = match std::env::var("SEED") {
        Ok(s) => Game::with_seed(&city, micro_d, &meso_d, &macro_d, s.parse().map_err(|_| format!("not a seed: {s}"))?),
        Err(_) => Game::new(&city, micro_d, &meso_d, &macro_d),
    };
    // Whether meso alone is held for the walkers' crossings, by meso-walker-holds.
    let mut holds = false;
    if std::env::var("WALKERS").is_ok() {
        let p = PedestrianDefaults::load(&root)?;
        holds = p.meso_holds;
        g.set_walkers(&p)?;
    }
    g.set_speed(LENS_MAX_SPEED);
    let mut meso = meso_city(&city, &meso_d, &macro_d, peak);
    meso.set_lag_after_walkers(holds && std::env::var("LAGWALK").is_ok());
    let n = meso.graph().link_count();
    if g.lens().micro().graph().link_count() != n {
        return Err("the tiers' graphs differ".into());
    }
    let (mut micro_vs, mut meso_vs) = (vec![0.0; n], vec![0.0; n]);
    let mut lens_vs = 0.0;
    // Micro's vehicle-seconds stood on each link, below STOOD, and its lane changes there, a
    // change being a vehicle on another lane of the same link than the frame before.
    let (mut stood, mut changes, mut stops) = (vec![0.0; n], vec![0u64; n], vec![0u64; n]);
    // And the seconds it lost on each link against driving at v0, ∫(1 − v/v0)dt, while moving
    // and slowing, and while moving and not, slowing being slower than the frame before.
    let (mut slowing, mut not_slowing) = (vec![0.0; n], vec![0.0; n]);
    let v0 = g.lens().micro().idm().v0;
    let mut was: HashMap<u64, (LaneId, f64)> = HashMap::new();
    // Each tier's vehicle-seconds on each link by the way it turns next, as `turn` numbers them,
    // and micro's on the link's outermost lane.
    let (mut micro_turn, mut meso_turn) = (vec![[0.0; 4]; n], vec![[0.0; 4]; n]);
    let mut outer = vec![[0.0; 4]; n];
    // And micro's vehicles leaving each link by the way they turn, onto another of its links.
    let mut micro_turned = vec![[0.0; 4]; n];
    // Meso's vehicle-seconds on each link reaching speed, not yet in its cells.
    let mut reaching = vec![0.0; n];
    // Each tier's vehicle-seconds in each of meso's cells of each link, from upstream, micro's by
    // where its vehicles are along the link, and micro's stood there.
    let cells: Vec<f64> = (0..n).map(|l| meso.cell_length(LinkId(l))).collect();
    let count = |l: usize| (meso.graph().link(LinkId(l)).length / cells[l]).round() as usize;
    let (mut micro_cell, mut meso_cell): (Vec<Vec<f64>>, Vec<Vec<f64>>) =
        ((0..n).map(|l| vec![0.0; count(l)]).collect(), (0..n).map(|l| vec![0.0; count(l)]).collect());
    let mut stood_cell: Vec<Vec<f64>> = (0..n).map(|l| vec![0.0; count(l)]).collect();
    // And micro's time lost slowing there, and its lane changes there.
    let mut slowing_cell: Vec<Vec<f64>> = (0..n).map(|l| vec![0.0; count(l)]).collect();
    let mut changes_cell: Vec<Vec<f64>> = (0..n).map(|l| vec![0.0; count(l)]).collect();
    let mut not_slowing_cell: Vec<Vec<f64>> = (0..n).map(|l| vec![0.0; count(l)]).collect();
    // Meso's seconds lost in each cell against v0 at its curve's speed for the cell's density,
    // q(k)/k.
    let mut curve_cell: Vec<Vec<f64>> = (0..n).map(|l| vec![0.0; count(l)]).collect();
    for minute in 1..=minutes as usize {
        let t = minute as f64 * 60.0;
        // Micro runs until it is past meso, then meso steps, so that meso alone can be handed
        // the crossings the walkers have in use as it steps; walkers never wait for vehicles,
        // so they are the same on both runs.
        while g.lens().time() + 1e-9 < t || meso.time() + 1e-9 < t {
            if g.lens().time() + 1e-9 < t && g.lens().time() <= meso.time() + 1e-9 {
                let before = g.lens().time();
                g.frame(MICRO_STEP / LENS_MAX_SPEED);
                let dt = g.lens().time() - before;
                lens_vs += g.lens().in_city() * dt;
                let m = g.lens().micro();
                let mut now = HashMap::new();
                for v in m.vehicles() {
                    let l = m.graph().lane(v.lane).link.0;
                    micro_vs[l] += dt;
                    let c = ((v.s / cells[l]).floor().max(0.0) as usize).min(micro_cell[l].len() - 1);
                    micro_cell[l][c] += dt;
                    if v.v < STOOD {
                        stood_cell[l][c] += dt;
                    }
                    let next = match v.route() {
                        Route::Path(path) => path.get(v.leg() + 1).map(|&n| m.graph().lane(n).link),
                        _ => None,
                    };
                    let k = next.map_or(3, |to| turn(m.graph(), LinkId(l), to));
                    micro_turn[l][k] += dt;
                    if m.graph().lane(v.lane).index + 1 == m.graph().link(LinkId(l)).lanes.len() {
                        outer[l][k] += dt;
                    }
                    let before = was.get(&v.id);
                    if let Some(&(w, _)) = before {
                        let from = m.graph().lane(w).link;
                        if from.0 != l {
                            micro_turned[from.0][turn(m.graph(), from, LinkId(l))] += 1.0;
                        }
                    }
                    if v.v < STOOD {
                        stood[l] += dt;
                        if before.is_some_and(|b| b.1 >= STOOD) {
                            stops[l] += 1;
                        }
                    } else if before.is_some_and(|b| v.v < b.1) {
                        slowing[l] += (1.0 - v.v / v0) * dt;
                        slowing_cell[l][c] += (1.0 - v.v / v0) * dt;
                    } else {
                        not_slowing[l] += (1.0 - v.v / v0) * dt;
                        not_slowing_cell[l][c] += (1.0 - v.v / v0) * dt;
                    }
                    if before.is_some_and(|&(w, _)| w != v.lane && m.graph().lane(w).link.0 == l) {
                        changes[l] += 1;
                        changes_cell[l][c] += 1.0;
                    }
                    now.insert(v.id, (v.lane, v.v));
                }
                was = now;
            } else {
                if holds {
                    let m = g.lens().micro();
                    for l in (0..n).map(LinkId) {
                        for at_end in [false, true] {
                            meso.set_crossing_in_use(l, at_end, m.crossing_walked(l, at_end));
                        }
                    }
                }
                meso.step();
                for (l, vs) in meso_vs.iter_mut().enumerate() {
                    let link = LinkId(l);
                    *vs += meso.link_vehicles(link) * meso.dt();
                    let by = meso.movement_vehicles(link);
                    let ms = meso.movements(link);
                    for (i, x) in by.iter().enumerate() {
                        let k = ms.get(i).map_or(3, |mv| turn(meso.graph(), link, mv.to));
                        meso_turn[l][k] += x * meso.dt();
                    }
                    meso_turn[l][3] += meso.starting(link) * meso.dt();
                    reaching[l] += meso.starting(link) * meso.dt();
                    let lanes = meso.graph().link(link).lanes.len() as f64;
                    let fd = meso.flow_density();
                    for (c, &k) in meso.densities(link).iter().enumerate() {
                        meso_cell[l][c] += k * cells[l] * lanes * meso.dt();
                        if k > 0.0 {
                            curve_cell[l][c] += k * cells[l] * lanes * (1.0 - fd.flow(k) / (k * fd.free_speed())) * meso.dt();
                        }
                    }
                }
            }
        }
    }
    let (micro_in, meso_in) = (g.lens().entered(), meso.log().entered);
    let gr = meso.graph();
    // A gate lies at the city's edge, beyond every junction of the grid.
    let edge = |j| {
        let p = gr.junction(j).position;
        p[0].min(p[1]) < city.grid.edge - 1e-6
            || p[0].max(p[1]) > city.grid.edge + (city.grid.columns.max(city.grid.rows) - 1) as f64 * city.grid.block + 1e-6
    };
    let kind = |l: usize| -> usize {
        let link = gr.link(LinkId(l));
        if edge(link.from) {
            0
        } else if edge(link.to) {
            2
        } else {
            1
        }
    };
    println!(
        "{minutes} min, entered: micro {micro_in:.1}, meso {meso_in:.1}; time in the city: micro {:.3} s on its links, {:.3} by the lens; meso {:.3} on its links, {:.3} by its log",
        micro_vs.iter().sum::<f64>() / micro_in,
        lens_vs / micro_in,
        meso_vs.iter().sum::<f64>() / meso_in,
        meso.log().vehicle_seconds / meso_in
    );
    for (k, name) in ["from a gate to a signal", "between signals", "from a signal to a gate"].iter().enumerate() {
        let ls: Vec<usize> = (0..n).filter(|&l| kind(l) == k).collect();
        let (a, b) = ls.iter().fold((0.0, 0.0), |(a, b), &l| (a + micro_vs[l], b + meso_vs[l]));
        let (st, ch) = ls.iter().fold((0.0, 0), |(s, c), &l| (s + stood[l], c + changes[l]));
        let (sl, ns) = ls.iter().fold((0.0, 0.0), |(a, b), &l| (a + slowing[l], b + not_slowing[l]));
        let sp = ls.iter().map(|&l| stops[l]).sum::<u64>() as f64;
        let re = ls.iter().map(|&l| reaching[l]).sum::<f64>();
        // Each tier's lost time, its vehicle-seconds less the metres it logged over v0.
        let lost = |vs: f64, metres: &[f64], v0: f64| vs - ls.iter().map(|&l| metres[l]).sum::<f64>() / v0;
        let (micro_lost, meso_lost) =
            (lost(a, &g.lens().micro().log().link_metres, v0), lost(b, &meso.log().link_metres, meso.flow_density().free_speed()));
        println!(
            "{name}, {} links: micro {:.3} s, meso {:.3} s ({:.3} reaching speed) a vehicle, of it lost against v0 micro {:.3} s, meso {:.3} s; micro stood {:.3} s, lost moving {:.3} s \
             slowing and {:.3} s not, stops {:.3}, lane changes {:.3} a vehicle",
            ls.len(),
            a / micro_in,
            b / meso_in,
            re / meso_in,
            micro_lost / micro_in,
            meso_lost / meso_in,
            st / micro_in,
            sl / micro_in,
            ns / micro_in,
            sp / micro_in,
            ch as f64 / micro_in
        );
    }
    for (k, name) in ["from a gate to a signal", "between signals"].iter().enumerate() {
        let ls: Vec<usize> = (0..n).filter(|&l| kind(l) == k).collect();
        let sum = |x: &Vec<[f64; 4]>, t: usize| ls.iter().map(|&l| x[l][t]).sum::<f64>();
        let line: Vec<String> = ["left", "through", "right", "none or reaching speed"]
            .iter()
            .enumerate()
            .map(|(t, w)| {
                format!(
                    "{w} micro {:.3} s ({:.3} on the outermost lane), meso {:.3} s",
                    sum(&micro_turn, t) / micro_in,
                    sum(&outer, t) / micro_in,
                    sum(&meso_turn, t) / meso_in
                )
            })
            .collect();
        println!("{name}, by the next turn: {}", line.join("; "));
        let meso_turned = |t: usize| {
            ls.iter()
                .map(|&l| {
                    let ms = meso.movements(LinkId(l));
                    let sent = &meso.log().movement_sent[l];
                    ms.iter().zip(sent).filter(|(mv, _)| turn(meso.graph(), LinkId(l), mv.to) == t).map(|(_, x)| x).sum::<f64>()
                })
                .sum::<f64>()
        };
        let line: Vec<String> = ["left", "through", "right"]
            .iter()
            .enumerate()
            .map(|(t, w)| {
                let (a, b) = (sum(&micro_turned, t), meso_turned(t));
                format!("{w} micro {a:.0} ({:.3} s each), meso {b:.1} ({:.3} s each)", sum(&micro_turn, t) / a, sum(&meso_turn, t) / b)
            })
            .collect();
        println!("{name}, vehicles leaving by each turn: {}", line.join("; "));
    }
    // Each kind of link, cell by cell from upstream, where its links have the same cells.
    for (k, name) in [(0, "from a gate to a signal"), (1, "between signals"), (2, "from a signal to a gate")] {
        let ls: Vec<usize> = (0..n).filter(|&l| kind(l) == k).collect();
        let Some(&first) = ls.first() else { continue };
        if ls.iter().any(|&l| micro_cell[l].len() != micro_cell[first].len()) {
            continue;
        }
        let line: Vec<String> = (0..micro_cell[first].len())
            .map(|c| {
                let sum = |x: &Vec<Vec<f64>>| ls.iter().map(|&l| x[l][c]).sum::<f64>();
                format!(
                    "{c} micro {:.3} s ({:.3} stood, {:.3} lost slowing, {:.3} not, {:.3} lane changes), meso {:.3} s ({:.3} lost at its curve's speed)",
                    sum(&micro_cell) / micro_in,
                    sum(&stood_cell) / micro_in,
                    sum(&slowing_cell) / micro_in,
                    sum(&not_slowing_cell) / micro_in,
                    sum(&changes_cell) / micro_in,
                    sum(&meso_cell) / meso_in,
                    sum(&curve_cell) / meso_in
                )
            })
            .collect();
        let re = ls.iter().map(|&l| reaching[l]).sum::<f64>();
        println!(
            "{name}, by meso's cells of {:.1} m from upstream, meso {:.3} s reaching speed before them: {}",
            cells[first],
            re / meso_in,
            line.join("; ")
        );
    }
    let p = g.lens().micro().idm();
    for ahead in [city.grid.edge, 1000.0] {
        let (lost, short) = slowing_to_a_stand(p, ahead);
        println!("IDM from v0 with a stand {ahead:.0} m ahead loses {lost:.3} s moving, against v0, until below {STOOD} m/s, {short:.2} m short of it");
    }
    let mut by: Vec<usize> = (0..n).collect();
    by.sort_by(|&a, &b| {
        let d = |l: usize| (micro_vs[l] / micro_in - meso_vs[l] / meso_in).abs();
        d(b).total_cmp(&d(a))
    });
    for &l in by.iter().take(12) {
        println!(
            "link {l} {}: micro {:.3} s, meso {:.3} s a vehicle",
            describe(gr, LinkId(l)),
            micro_vs[l] / micro_in,
            meso_vs[l] / meso_in
        );
    }
    Ok(())
}

/// The seconds a vehicle of set `p` loses against v0 slowing from v0 to below STOOD behind
/// something standing `ahead` metres off on an empty road, stepped at MICRO_STEP, and how far
/// short of it it ends.
fn slowing_to_a_stand(p: &IdmParams, ahead: f64) -> (f64, f64) {
    let (mut v, mut x, mut lost) = (p.v0, 0.0, 0.0);
    while v >= STOOD {
        v = (v + p.acceleration(v, ahead - x, 0.0) * MICRO_STEP).max(0.0);
        x += v * MICRO_STEP;
        lost += (1.0 - v / p.v0) * MICRO_STEP;
    }
    (lost, ahead - x)
}

/// How a vehicle turns from `from` onto `to`, by their directions on the plan: 0 left, 1 straight
/// on, 2 right, the city driving on the right with y north.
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

/// A link's ends on the plan, and its length and lanes.
fn describe(g: &LaneGraph, l: LinkId) -> String {
    let link = g.link(l);
    let (a, b) = (g.junction(link.from).position, g.junction(link.to).position);
    format!("({:.0},{:.0})→({:.0},{:.0}) {:.0} m, {} lanes", a[0], a[1], b[0], b[1], link.length, link.lanes.len())
}
