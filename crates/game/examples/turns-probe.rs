//! Runs the starter city on the lens, counting the turns micro's vehicles take, their lane
//! changes and the turns they miss, and how far their turning shares are from meso's; then
//! runs meso twice: on its own turning shares and on the shares micro's vehicles took. A probe; output is
//! evidence about the engine, never about cities. LANES, if set, replaces the city's through
//! lanes.
use game::{meso_city, Game, MacroDefaults, MesoDefaults, MicroDefaults, StarterCity};
use sim_core::network::LinkId;
use std::collections::HashMap;

fn main() -> Result<(), String> {
    let minutes: f64 = std::env::args().nth(1).map_or(Ok(30.0), |a| a.parse().map_err(|_| a))?;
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
    let gm = game.lens().micro().graph().clone();
    let (mut last, mut moves) = (HashMap::<u64, usize>::new(), HashMap::<(usize, usize), f64>::new());
    let mut micro_vs = 0.0;
    let (mut seen, mut drawn) = (std::collections::HashSet::new(), HashMap::<(usize, usize), f64>::new());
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
                }
            }
        }
    }
    let run = |own: bool| {
        let mut meso = meso_city(&city, &meso_d, &macro_d);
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
    let mut kinds = [(0.0, 0.0, 0.0); 3];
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
        let dir = |k: usize| {
            let lk = gm.link(LinkId(k));
            let (a, b) = (gm.junction(lk.from).position, gm.junction(lk.to).position);
            [b[0] - a[0], b[1] - a[1]]
        };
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
        }
        let dir = |k: usize| {
            let lk = gm.link(LinkId(k));
            let (a, b) = (gm.junction(lk.from).position, gm.junction(lk.to).position);
            [b[0] - a[0], b[1] - a[1]]
        };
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
    eprintln!("left/straight/right, micro took, meso's shares of what micro turned, and drawn: {kinds:?}");
    println!(
        "lane changes {}, for routes {}, missed turns {}; micro's turns differ from meso's by {:.3}",
        log.lane_changes,
        log.route_changes,
        log.missed,
        far / out
    );
    println!(
        "{minutes} min: micro {:.1} s; meso on its own shares {:.1} s, on micro's {:.1} s",
        micro_vs / game.lens().entered(),
        run(true),
        run(false)
    );
    Ok(())
}
