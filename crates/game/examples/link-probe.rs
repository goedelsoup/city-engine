//! Runs the starter city on the lens, the whole city in view, and on meso alone, from its
//! busiest hour, and prints each link's mean vehicles over minutes 10 to 40 on both, most
//! different first. Links named in WATCH (comma-separated ids) are broken down: vehicles by
//! meso cell, micro's by lane, meso's by movement, and each movement's share of the vehicles
//! leaving the link, with micro's hourly flow, as micro's vehicles took it, as their routes were drawn when they spawned,
//! and as meso's turning shares give it; and the routes drawn onto it, by the link they came
//! from and the link they go on to. LANES, if set, replaces the city's through lanes.
//!
//!     WATCH=33,0 cargo run --release -p game --example link-probe
//!
//! A probe; output is evidence about the engine, never about cities.

use game::{meso_city, Game, MacroDefaults, MesoDefaults, MicroDefaults, StarterCity};
use sim_core::network::LinkId;

fn main() -> Result<(), String> {
    let root = pack::repo_root()?;
    let text = std::fs::read_to_string(root.join("starter-city.toml")).map_err(|e| e.to_string())?;
    let mut city = StarterCity::parse(&text)?;
    let (micro_d, meso_d, macro_d) = (MicroDefaults::load(&root)?, MesoDefaults::load(&root)?, MacroDefaults::load(&root)?);
    let profile = &macro_d.demand.1;
    let peak = (0..24).max_by(|&a, &b| profile.share(a).total_cmp(&profile.share(b))).unwrap();
    city.demand.starts_at = peak as f64;
    if let Ok(x) = std::env::var("LANES") {
        city.grid.lanes = x.parse().unwrap();
    }
    let mut game = Game::new(&city, micro_d, &meso_d, &macro_d);
    game.set_speed(game::LENS_MAX_SPEED);
    let mut meso = meso_city(&city, &meso_d, &macro_d);
    let g = meso.graph().clone();
    let gm = game.lens().micro().graph().clone();
    assert_eq!(g.link_count(), gm.link_count());
    let n = g.link_count();
    let (mut occ_micro, mut occ_meso) = (vec![0.0; n], vec![0.0; n]);
    let (warm, end) = (600.0, 2400.0);
    let watch: Vec<usize> = std::env::var("WATCH").map(|w| w.split(',').map(|x| x.parse().unwrap()).collect()).unwrap_or_default();
    let mut prof_micro: Vec<Vec<f64>> = watch.iter().map(|&l| vec![0.0; meso.densities(LinkId(l)).len()]).collect();
    let mut prof_meso = prof_micro.clone();
    let mut mv_meso: Vec<Vec<f64>> = watch.iter().map(|&l| vec![0.0; meso.movements(LinkId(l)).len().max(1)]).collect();
    let mut drawn_seen = std::collections::HashSet::new();
    let mut drawn: std::collections::HashMap<(usize, usize), f64> = Default::default();
    let mut via: std::collections::HashMap<(usize, usize, usize), f64> = Default::default();
    let mut last_link: std::collections::HashMap<u64, usize> = Default::default();
    let mut moves: std::collections::HashMap<(usize, usize), f64> = Default::default();
    let mut lane_micro: Vec<Vec<f64>> = watch.iter().map(|&l| vec![0.0; gm.link(LinkId(l)).lanes.len()]).collect();
    while game.lens().time() + 1e-9 < end {
        let before = game.lens().time();
        game.frame(1.0 / 60.0);
        for v in game.lens().micro().vehicles() {
            if drawn_seen.insert(v.id) {
                if let sim_core::micro::Route::Path(path) = v.route() {
                    let ls: Vec<usize> = path.iter().map(|&x| gm.lane(x).link.0).collect();
                    for w in ls.windows(2) {
                        *drawn.entry((w[0], w[1])).or_default() += 1.0;
                    }
                    for w in ls.windows(3) {
                        if watch.contains(&w[1]) {
                            *via.entry((w[1], w[0], w[2])).or_default() += 1.0;
                        }
                    }
                }
            }
        }
        let dt = game.lens().time() - before;
        if before >= warm {
            for v in game.lens().micro().vehicles() {
                let l = gm.lane(v.lane).link;
                if let Some(p) = last_link.insert(v.id, l.0) {
                    if p != l.0 {
                        *moves.entry((p, l.0)).or_default() += 1.0;
                    }
                }
                occ_micro[l.0] += dt;
                if let Some(w) = watch.iter().position(|&x| x == l.0) {
                    let cl = meso.cell_length(l);
                    let c = ((v.s / cl) as usize).min(prof_micro[w].len() - 1);
                    prof_micro[w][c] += dt;
                    let i = gm.link(l).lanes.iter().position(|&x| x == v.lane).unwrap();
                    lane_micro[w][i] += dt;
                }
            }
        }
        while meso.time() + 1e-9 < game.lens().time() {
            meso.step();
            if meso.time() > warm {
                for (l, occ) in occ_meso.iter_mut().enumerate() {
                    *occ += meso.link_vehicles(LinkId(l)) * meso.dt();
                }
                for (w, &l) in watch.iter().enumerate() {
                    for (m, x) in meso.movement_vehicles(LinkId(l)).iter().enumerate() {
                        mv_meso[w][m] += x * meso.dt();
                    }
                    let (cl, lanes) = (meso.cell_length(LinkId(l)), g.link(LinkId(l)).lanes.len() as f64);
                    for (c, k) in meso.densities(LinkId(l)).iter().enumerate() {
                        prof_meso[w][c] += k * cl * lanes * meso.dt();
                    }
                }
            }
        }
    }
    let span = end - warm;
    let mut rows: Vec<(usize, f64, f64)> = (0..n).map(|l| (l, occ_micro[l] / span, occ_meso[l] / span)).collect();
    let (tm, ts): (f64, f64) = (rows.iter().map(|r| r.1).sum(), rows.iter().map(|r| r.2).sum());
    println!("mean vehicles in the city, minutes 10-40: micro {tm:.1}, meso {ts:.1}");
    rows.sort_by(|a, b| (b.2 - b.1).abs().total_cmp(&(a.2 - a.1).abs()));
    for (l, a, b) in rows.iter().take(40) {
        let link = g.link(LinkId(*l));
        let (from, to) = (g.junction(link.from).position, g.junction(link.to).position);
        let mv = meso.movements(LinkId(*l)).len();
        println!(
            "link {l:>3} {:>6.0},{:<6.0} -> {:>6.0},{:<6.0} {:>4.0} m {} lanes {mv} mv | micro {a:6.2} meso {b:6.2} | diff {:+6.2}",
            from[0],
            from[1],
            to[0],
            to[1],
            link.length,
            link.lanes.len(),
            b - a
        );
    }
    let mut keys: Vec<_> = via.iter().collect();
    keys.sort_by_key(|k| k.0);
    for ((l, a, b), n) in keys {
        println!("routes drawn onto link {l} from {a} and on to {b}: {n}");
    }
    for (w, &l) in watch.iter().enumerate() {
        let f = |v: &Vec<f64>| v.iter().map(|x| format!("{:5.2}", x / span)).collect::<Vec<_>>().join(" ");
        println!("link {l} cells ({:.1} m) micro: {}", meso.cell_length(LinkId(l)), f(&prof_micro[w]));
        println!("link {l} cells ({:.1} m) meso:  {}", meso.cell_length(LinkId(l)), f(&prof_meso[w]));
        println!("link {l} micro by lane: {}", f(&lane_micro[w]));
        let out: f64 = moves.iter().filter(|(k, _)| k.0 == l).map(|(_, v)| v).sum();
        let turns = meso.turns(LinkId(l)).to_vec();
        for (i, m) in meso.movements(LinkId(l)).iter().enumerate() {
            print!(
                "  share micro {:.3} ({:.0} per hour) meso {:.3} | ",
                moves.get(&(l, m.to.0)).copied().unwrap_or(0.0) / out,
                moves.get(&(l, m.to.0)).copied().unwrap_or(0.0) * 3600.0 / span,
                turns.get(i).copied().unwrap_or(0.0)
            );
            let dout: f64 = drawn.iter().filter(|(k, _)| k.0 == l).map(|(_, v)| v).sum();
            print!("drawn {:.3} | ", drawn.get(&(l, m.to.0)).copied().unwrap_or(0.0) / dout);
            print!("meso {:5.2} ", mv_meso[w][i] / span);
            println!(
                "movement to {:?} lanes {} signal {:?}",
                m.to,
                m.lanes,
                m.signal.map(|s| (s.cycle, s.offset, s.green_start, s.green_end, s.amber))
            );
        }
    }
    Ok(())
}
