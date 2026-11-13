//! Runs the starter city on the lens, counting the turns micro's vehicles take, their lane
//! changes and the turns they miss, and how far their turning shares are from meso's, both
//! the shares in force at the run's end and those in force as each vehicle left its link, which
//! differ once a run crosses an hour, when the next hour's shares are set, and the turns they
//! meant to take, their paths' next links, against the latter, and how far the
//! routes the lens drew are from meso's shares, and how far sampling alone would leave the same
//! vehicles from the shares in force; then
//! runs meso twice: on its own turning shares and on the shares micro's vehicles took. A probe; output is
//! evidence about the engine, never about cities. LANES, if set, replaces the city's through
//! lanes, and LEFT its left arrow, s, taking the difference from the north–south green. ACCEL,
//! if set, multiplies micro's IDM acceleration a, which leaves meso's curve as it is, since
//! IDM's equilibrium does not depend on a. SEED, if set, draws the lens's routes from another
//! seed than the game's. GRID, if set, makes the grid GRID junctions across and up and gives
//! every street's gate the sites the first street on its side has, as the scale example does.
//! WALKERS, if set, puts walkers on the lens's crossings, as the game does.
use game::city::{Side, Site, StreetName};
use game::{busiest_hour, meso_city, Game, MacroDefaults, MesoDefaults, MicroDefaults, PedestrianDefaults, StarterCity};
use sim_core::network::LinkId;
use std::collections::HashMap;

/// `city` with an `n` by `n` grid, each street's gate given the sites the first street on its
/// side has.
fn scaled(mut city: StarterCity, n: usize) -> StarterCity {
    city.grid.columns = n;
    city.grid.rows = n;
    let template = city.demand.sites.clone();
    city.demand.sites = [Side::West, Side::East, Side::South, Side::North]
        .into_iter()
        .flat_map(|side| {
            let first: Vec<_> = template.iter().filter(|s| s.side == Some(side) && s.street == StreetName::Number(1)).cloned().collect();
            (1..=n).flat_map(move |street| first.clone().into_iter().map(move |s| Site { street: StreetName::Number(street), ..s }))
        })
        .collect();
    city
}

fn main() -> Result<(), String> {
    let minutes: f64 = std::env::args().nth(1).map_or(Ok(30.0), |a| a.parse().map_err(|_| a))?;
    let root = pack::repo_root()?;
    let text = std::fs::read_to_string(root.join("starter-city.toml")).map_err(|e| e.to_string())?;
    let mut city = StarterCity::parse(&text)?;
    if let Ok(x) = std::env::var("GRID") {
        city = scaled(city, x.parse().unwrap());
    }
    let (mut micro_d, meso_d, macro_d) = (MicroDefaults::load(&root)?, MesoDefaults::load(&root)?, MacroDefaults::load(&root)?);
    if let Ok(x) = std::env::var("ACCEL") {
        micro_d.idm.1.a *= x.parse::<f64>().unwrap();
    }
    let peak = busiest_hour(&city, &macro_d);
    city.demand.starts_at = peak as f64;
    if let Ok(x) = std::env::var("LANES") {
        city.grid.lanes = x.parse().unwrap();
    }
    if let Ok(x) = std::env::var("LEFT") {
        city.signals.left_arrow = x.parse().unwrap();
    }
    let mut game = match std::env::var("SEED") {
        Ok(s) => Game::with_seed(&city, micro_d, &meso_d, &macro_d, s.parse().map_err(|_| format!("not a seed: {s}"))?),
        Err(_) => Game::new(&city, micro_d, &meso_d, &macro_d),
    };
    if std::env::var("WALKERS").is_ok() {
        game.set_walkers(&PedestrianDefaults::load(&root)?)?;
    }
    game.set_speed(game::LENS_MAX_SPEED);
    let gm = game.lens().micro().graph().clone();
    let (mut last, mut moves) = (HashMap::<u64, usize>::new(), HashMap::<(usize, usize), f64>::new());
    let mut micro_vs = 0.0;
    // For each link, what meso's shares in force as each vehicle left it would have sent to each
    // movement, summed over the vehicles micro turned out of it.
    let mut in_force = HashMap::<(usize, usize), f64>::new();
    let (mut seen, mut drawn) = (std::collections::HashSet::new(), HashMap::<(usize, usize), f64>::new());
    // The link each vehicle's path took next, and the turns they meant to take as they left a link.
    let (mut next_of, mut meant) = (HashMap::<u64, usize>::new(), HashMap::<(usize, usize), f64>::new());
    let end = minutes * 60.0;
    while game.lens().time() + 1e-9 < end {
        let before = game.lens().time();
        game.frame(1.0 / 60.0);
        micro_vs += game.lens().in_city() * (game.lens().time() - before);
        for v in game.lens().micro().vehicles() {
            if seen.insert(v.id) {
                if let sim_core::micro::Route::Path(path) = v.route() {
                    for w in path.windows(2) {
                        *drawn.entry((gm.lane(w[0]).link.0, gm.lane(w[1]).link.0)).or_default() += 1.0;
                    }
                }
            }
            let l = gm.lane(v.lane).link.0;
            if let Some(p) = last.insert(v.id, l) {
                if p != l {
                    *moves.entry((p, l)).or_default() += 1.0;
                    if let Some(&q) = next_of.get(&v.id) {
                        *meant.entry((p, q)).or_default() += 1.0;
                    }
                    let meso = game.lens().meso();
                    for (m, share) in meso.movements(LinkId(p)).iter().zip(meso.turns(LinkId(p))) {
                        *in_force.entry((p, m.to.0)).or_default() += share;
                    }
                }
            }
            match v.route() {
                sim_core::micro::Route::Path(path) if v.leg() + 1 < path.len() => {
                    next_of.insert(v.id, gm.lane(path[v.leg() + 1]).link.0);
                }
                _ => {
                    next_of.remove(&v.id);
                }
            }
        }
    }
    let run = |own: bool| {
        let mut meso = meso_city(&city, &meso_d, &macro_d, peak);
        if !own {
            for l in 0..meso.graph().link_count() {
                let tos: Vec<LinkId> = meso.movements(LinkId(l)).iter().map(|m| m.to).collect();
                let counts: Vec<f64> = tos.iter().map(|t| moves.get(&(l, t.0)).copied().unwrap_or(0.0)).collect();
                if counts.iter().sum::<f64>() > 0.0 {
                    let shares: Vec<(LinkId, f64)> = tos.into_iter().zip(counts).collect();
                    meso.set_turns(LinkId(l), &shares);
                }
            }
        }
        meso.run_until(end);
        meso.log().vehicle_seconds / meso.log().entered
    };
    let log = game.lens().micro().log();
    // How far micro's turns are from meso's: half the summed share differences out of each
    // link, weighted by the vehicles micro turned out of it.
    let (mut far, mut out) = (0.0, 0.0);
    // The same against the shares in force as each vehicle left its link.
    let mut far_then = 0.0;
    // The same for the turns each vehicle meant to take.
    let mut far_meant = 0.0;
    // Each link's vehicles and the shares in force as they left it, normalized, for the
    // distance sampling alone would give.
    let mut sampled = Vec::<(usize, Vec<f64>)>::new();
    let mut kinds = [(0.0, 0.0, 0.0, 0.0); 3];
    // How far the drawn routes are from meso's shares, as Pearson's chi-square over each link's
    // movements, with its degrees of freedom.
    let (mut chi, mut df) = (0.0, 0usize);
    let meso_now = game.lens().meso();
    for l in 0..gm.link_count() {
        let tos: Vec<usize> = meso_now.movements(LinkId(l)).iter().map(|m| m.to.0).collect();
        let n: f64 = tos.iter().map(|t| moves.get(&(l, *t)).copied().unwrap_or(0.0)).sum();
        if tos.len() < 2 || n == 0.0 {
            continue;
        }
        let turns = meso_now.turns(LinkId(l));
        let d: f64 = tos.iter().enumerate().map(|(m, t)| (moves.get(&(l, *t)).copied().unwrap_or(0.0) / n - turns[m]).abs()).sum();
        far += 0.5 * d * n;
        let then: Vec<f64> = tos.iter().map(|t| in_force.get(&(l, *t)).copied().unwrap_or(0.0)).collect();
        let total: f64 = then.iter().sum();
        if total > 0.0 {
            sampled.push((n as usize, then.iter().map(|e| e / total).collect()));
            let nm: f64 = tos.iter().map(|t| meant.get(&(l, *t)).copied().unwrap_or(0.0)).sum();
            far_meant +=
                0.5 * tos.iter().zip(&then).map(|(t, e)| (meant.get(&(l, *t)).copied().unwrap_or(0.0) - e / total * nm).abs()).sum::<f64>();
            far_then +=
                0.5 * tos.iter().zip(&then).map(|(t, e)| (moves.get(&(l, *t)).copied().unwrap_or(0.0) - e / total * n).abs()).sum::<f64>();
        }
        let dir = |k: usize| {
            let lk = gm.link(LinkId(k));
            let (a, b) = (gm.junction(lk.from).position, gm.junction(lk.to).position);
            [b[0] - a[0], b[1] - a[1]]
        };
        let dn: f64 = tos.iter().map(|t| drawn.get(&(l, *t)).copied().unwrap_or(0.0)).sum();
        if dn > 0.0 {
            for (m, t) in tos.iter().enumerate() {
                let e = dn * turns[m];
                if e > 0.0 {
                    chi += (drawn.get(&(l, *t)).copied().unwrap_or(0.0) - e).powi(2) / e;
                    df += 1;
                }
            }
            df -= 1;
        }
        for (m, t) in tos.iter().enumerate() {
            let (u, w) = (dir(l), dir(*t));
            let cross = u[0] * w[1] - u[1] * w[0];
            let kind = if cross.abs() < 1e-6 {
                1
            } else if cross > 0.0 {
                0
            } else {
                2
            };
            kinds[kind].0 += moves.get(&(l, *t)).copied().unwrap_or(0.0);
            kinds[kind].1 += n * turns[m];
            kinds[kind].2 += drawn.get(&(l, *t)).copied().unwrap_or(0.0);
            kinds[kind].3 += dn * turns[m];
        }
        if std::env::var("DETAIL").is_ok() && 0.5 * d * n > 8.0 {
            let ms: Vec<String> = tos
                .iter()
                .enumerate()
                .map(|(m, t)| format!("{t}: {:.0}/{:.3}", moves.get(&(l, *t)).copied().unwrap_or(0.0), turns[m]))
                .collect();
            eprintln!("link {l} weight {:.1}: {}", 0.5 * d * n, ms.join(", "));
        }
        out += n;
    }
    eprintln!("left/straight/right, micro took, meso's shares of what micro turned, drawn, and meso's shares of what was drawn: {kinds:?}");
    eprintln!("drawn routes against meso's shares: chi-square {chi:.1} on {df} degrees of freedom");
    println!(
        "lane changes {}, for routes {}, missed turns {}; micro's turns differ from meso's by {:.3}",
        log.lane_changes,
        log.route_changes,
        log.missed,
        far / out
    );
    println!("  against the shares in force as each vehicle left its link: {:.3}", far_then / out);
    println!("    the turns they meant to take against the same: {:.3}", far_meant / out);
    // As far as the same vehicles would be from those shares had each link's turns been drawn
    // by them and nothing else: over REPEATS draws of every link, the mean and the 5th and 95th
    // percentiles.
    const REPEATS: usize = 400;
    let mut rng = sim_core::rng::SplitMix64::new(1);
    let mut floor: Vec<f64> = (0..REPEATS)
        .map(|_| {
            let far: f64 = sampled
                .iter()
                .map(|(n, p)| {
                    let mut counts = vec![0.0; p.len()];
                    for _ in 0..*n {
                        let mut x = rng.uniform(0.0, 1.0);
                        let j = p.iter().position(|&w| {
                            x -= w;
                            x < 0.0
                        });
                        counts[j.unwrap_or(p.len() - 1)] += 1.0;
                    }
                    0.5 * counts.iter().zip(p).map(|(c, w)| (c - w * *n as f64).abs()).sum::<f64>()
                })
                .sum();
            far / out
        })
        .collect();
    floor.sort_by(f64::total_cmp);
    println!(
        "  by sampling alone: {:.3}, 5th to 95th percentile {:.3} to {:.3}",
        floor.iter().sum::<f64>() / REPEATS as f64,
        floor[REPEATS / 20],
        floor[REPEATS - 1 - REPEATS / 20]
    );
    println!(
        "{minutes} min: micro {:.1} s; meso on its own shares {:.1} s, on micro's {:.1} s",
        micro_vs / game.lens().entered(),
        run(true),
        run(false)
    );
    Ok(())
}
