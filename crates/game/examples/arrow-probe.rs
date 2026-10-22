//! Runs the starter city on the lens, the whole city in view, and on meso alone, from its
//! busiest hour, and follows each left arrow cycle by cycle over minutes 10 to 40. On micro,
//! where each vehicle's route is drawn when it spawns: the vehicles arriving on the approach
//! bound for the arrow in each cycle, with their mean and variance, those that take it, by
//! count, and those on the approach bound for it when it turns green and when its amber ends.
//! On meso, where the turning shares split the flow: the vehicles of the arrow's movement at
//! those two moments. Then, for each arrow, all of micro's vehicles arriving on the approach a
//! cycle, n, with their mean and variance, the share p of them bound for the arrow, and the
//! variance of those bound for it were each drawn independently with chance p,
//! E[n] p (1 - p) + p² Var(n), beside the variance measured, and meso's share. Last, the
//! vehicles such draws would leave over an arrow serving at most CAPS vehicles a cycle, by
//! default 5, micro's on an 8 s arrow, and 5.56, meso's: from an empty city, each cycle brings
//! n vehicles, n spread as measured about its mean, each bound for the arrow with meso's share,
//! and what the arrow cannot serve waits a cycle more, so that the seconds they add are the
//! cycle times the vehicles held over, summed over 10 and over 30 minutes' cycles. SEED, if set, draws the lens's routes from another seed than the game's.
//! The level's left turns are made protected-only, as they were when this probe was written:
//! once a left turn goes on after its arrow, giving way, a cycle's overflow need not wait for the next arrow.
//! A probe; output is evidence about the engine, never about cities.
//!
//!     cargo run --release -p game --example arrow-probe

use game::{busiest_hour, meso_city, Game, MacroDefaults, MesoDefaults, MicroDefaults, StarterCity};
use sim_core::micro::Route;
use sim_core::network::LinkId;
use std::collections::{BTreeMap, HashMap};

/// One arrow: the approach, its movement and the link that goes to, and when the arrow is
/// green and when its amber ends, in the cycle.
struct Arrow {
    link: usize,
    movement: usize,
    to: usize,
    cycle: f64,
    offset: f64,
    green_start: f64,
    amber_end: f64,
}

/// Each cycle's figures, from the arrow's green to the next: micro's arrivals and vehicles
/// served, and micro's and meso's vehicles for the arrow at its green and at its amber's end.
#[derive(Default, Clone)]
struct Cycle {
    all: f64,
    arrived: f64,
    served: f64,
    at_green: (f64, f64),
    at_amber_end: (f64, f64),
}

/// The chance of each count of vehicles bound for an arrow in a cycle, when the vehicles
/// arriving on its approach number about `n_mean` with variance `n_var`, spread normally over
/// whole counts, and each is bound for it with chance `p`.
fn bound(n_mean: f64, n_var: f64, p: f64) -> Vec<f64> {
    let ns: Vec<(usize, f64)> = if n_var < 1e-9 {
        vec![(n_mean.round() as usize, 1.0)]
    } else {
        let sd = n_var.sqrt();
        let (lo, hi) = ((n_mean - 5.0 * sd).max(0.0) as usize, (n_mean + 5.0 * sd) as usize + 1);
        let w: Vec<(usize, f64)> = (lo..=hi).map(|n| (n, (-(n as f64 - n_mean).powi(2) / (2.0 * n_var)).exp())).collect();
        let z: f64 = w.iter().map(|x| x.1).sum();
        w.into_iter().map(|(n, x)| (n, x / z)).collect()
    };
    let mut out = vec![0.0; ns.iter().map(|x| x.0).max().unwrap_or(0) + 1];
    for (n, w) in ns {
        // Binomial(n, p), built term by term.
        let mut b = (1.0 - p).powi(n as i32);
        for (k, o) in out.iter_mut().enumerate().take(n + 1) {
            *o += w * b;
            b *= (n - k) as f64 / (k + 1) as f64 * p / (1.0 - p).max(1e-12);
        }
    }
    out
}

/// The vehicles held over at the end of each of `cycles` cycles, expected, from none, when a
/// cycle brings `k` vehicles with chance `bound[k]` and the arrow serves at most `cap`.
fn held_over(bound: &[f64], cap: f64, cycles: usize) -> Vec<f64> {
    // The queue's distribution, on hundredths of a vehicle.
    let mut q: BTreeMap<i64, f64> = BTreeMap::from([(0, 1.0)]);
    let mut held = Vec::new();
    for _ in 0..cycles {
        let mut next: BTreeMap<i64, f64> = BTreeMap::new();
        for (&x, &w) in &q {
            for (k, &b) in bound.iter().enumerate().filter(|b| *b.1 > 1e-12) {
                let y = (x + 100 * k as i64 - (100.0 * cap).round() as i64).max(0);
                *next.entry(y).or_default() += w * b;
            }
        }
        q = next;
        held.push(q.iter().map(|(&x, &w)| x as f64 / 100.0 * w).sum());
    }
    held
}

fn main() -> Result<(), String> {
    let root = pack::repo_root()?;
    let text = std::fs::read_to_string(root.join("starter-city.toml")).map_err(|e| e.to_string())?;
    let mut city = StarterCity::parse(&text)?;
    // The arrows are studied as they ran protected-only, before left turns went on after them.
    city.signals.permissive_left = false;
    let (micro_d, meso_d, macro_d) = (MicroDefaults::load(&root)?, MesoDefaults::load(&root)?, MacroDefaults::load(&root)?);
    let peak = busiest_hour(&city, &macro_d);
    city.demand.starts_at = peak as f64;
    let mut game = match std::env::var("SEED") {
        Ok(s) => Game::with_seed(&city, micro_d, &meso_d, &macro_d, s.parse().map_err(|_| format!("not a seed: {s}"))?),
        Err(_) => Game::new(&city, micro_d, &meso_d, &macro_d),
    };
    game.set_speed(game::LENS_MAX_SPEED);
    let mut meso = meso_city(&city, &meso_d, &macro_d, peak);
    let gm = game.lens().micro().graph().clone();
    // A movement green for less than 15 s of the cycle is an arrow.
    let mut arrows = Vec::new();
    for l in 0..gm.link_count() {
        for (m, mv) in meso.movements(LinkId(l)).iter().enumerate() {
            if let Some(s) = mv.signal.filter(|s| (s.green_end - s.green_start).rem_euclid(s.cycle) < 15.0) {
                let (cycle, offset, green_start, amber_end) = (s.cycle, s.offset, s.green_start, s.green_end + s.amber);
                arrows.push(Arrow { link: l, movement: m, to: mv.to.0, cycle, offset, green_start, amber_end });
            }
        }
    }
    let (warm, end) = (600.0, 2400.0);
    // The link after `link` on a micro vehicle's route.
    let next = |route: &Route, link: usize| match route {
        Route::Path(p) => p.iter().map(|&x| gm.lane(x).link.0).skip_while(|&x| x != link).find(|&x| x != link),
        _ => None,
    };
    let mut on: HashMap<u64, usize> = HashMap::new();
    let mut current: Vec<Cycle> = vec![Cycle::default(); arrows.len()];
    let mut done: Vec<Vec<Cycle>> = arrows.iter().map(|_| Vec::new()).collect();
    while game.lens().time() + 1e-9 < end {
        let before = game.lens().time();
        game.frame(1.0 / 60.0);
        let now = game.lens().time();
        while meso.time() + 1e-9 < now {
            meso.step();
        }
        for v in game.lens().micro().vehicles() {
            let l = gm.lane(v.lane).link.0;
            let was = on.insert(v.id, l);
            if was == Some(l) {
                continue;
            }
            for (i, a) in arrows.iter().enumerate() {
                if l == a.link {
                    current[i].all += 1.0;
                }
                if l == a.link && next(v.route(), l) == Some(a.to) {
                    current[i].arrived += 1.0;
                }
                if was == Some(a.link) && l == a.to {
                    current[i].served += 1.0;
                }
            }
        }
        for (i, a) in arrows.iter().enumerate() {
            // Whether the moment `at` in the cycle fell within this frame.
            let crossed = |at: f64| ((now - a.offset - at) / a.cycle).floor() > ((before - a.offset - at) / a.cycle).floor();
            let micro_bound = || {
                let ok = |v: &&sim_core::micro::Vehicle| gm.lane(v.lane).link.0 == a.link && next(v.route(), a.link) == Some(a.to);
                game.lens().micro().vehicles().iter().filter(ok).count() as f64
            };
            let meso_bound = meso.movement_vehicles(LinkId(a.link))[a.movement];
            if crossed(a.amber_end) {
                current[i].at_amber_end = (micro_bound(), meso_bound);
            }
            if crossed(a.green_start) {
                if before >= warm {
                    done[i].push(current[i].clone());
                }
                current[i] = Cycle { at_green: (micro_bound(), meso_bound), ..Cycle::default() };
            }
        }
    }
    println!("per cycle, minutes 10-40; micro: arrived (variance), served, for the arrow at its green and at its amber's end | meso: at its green and at its amber's end");
    let mut all = [0.0; 6];
    let mut binomial = Vec::new();
    let caps: Vec<f64> = std::env::var("CAPS")
        .unwrap_or_else(|_| "5,5.56".into())
        .split(',')
        .map(|c| c.parse().map_err(|_| format!("not a cap: {c}")))
        .collect::<Result<_, _>>()?;
    let mut added = vec![(0.0, 0.0); caps.len()];
    for (a, cs) in arrows.iter().zip(&done) {
        // The first cycle recorded began before the warm-up ended and is cut short.
        let cs = &cs[1.min(cs.len())..];
        let n = cs.len().max(1) as f64;
        let mean = |f: &dyn Fn(&Cycle) -> f64| cs.iter().map(f).sum::<f64>() / n;
        let arrived = mean(&|c| c.arrived);
        let var = mean(&|c| (c.arrived - arrived).powi(2));
        let mut served: BTreeMap<usize, usize> = BTreeMap::new();
        for c in cs {
            *served.entry(c.served as usize).or_default() += 1;
        }
        let row = [
            arrived,
            mean(&|c| c.served),
            mean(&|c| c.at_green.0),
            mean(&|c| c.at_amber_end.0),
            mean(&|c| c.at_green.1),
            mean(&|c| c.at_amber_end.1),
        ];
        println!(
            "link {:>2} to {:>2}, {:.0} cycles | micro {:5.2} ({:4.2}) {:5.2} {:5.2} {:5.2} | meso {:5.2} {:5.2} | micro served {}",
            a.link,
            a.to,
            n,
            row[0],
            var,
            row[1],
            row[2],
            row[3],
            row[4],
            row[5],
            served.iter().map(|(k, v)| format!("{k}:{v}")).collect::<Vec<_>>().join(" ")
        );
        let n_mean = mean(&|c| c.all);
        let n_var = mean(&|c| (c.all - n_mean).powi(2));
        let p = arrived / n_mean.max(1e-9);
        let predicted = n_mean * p * (1.0 - p) + p * p * n_var;
        let share = meso.turns(LinkId(a.link))[a.movement];
        // The variance measured over the cycles, made unbiased.
        let k = bound(n_mean, n_var * n / (n - 1.0).max(1.0), share);
        for (sum, &cap) in added.iter_mut().zip(&caps) {
            let held = held_over(&k, cap, (1800.0 / a.cycle).round() as usize);
            let upto = |s: f64| held[..(s / a.cycle).round() as usize].iter().sum::<f64>() * a.cycle;
            sum.0 += upto(600.0);
            sum.1 += upto(1800.0);
        }
        binomial.push(format!(
            "link {:>2} to {:>2} | n {:5.2} ({:4.2}) | p {:.3}, meso's share {:.3} | variance predicted {:4.2}, measured {:4.2}",
            a.link, a.to, n_mean, n_var, p, share, predicted, var
        ));
        for (s, x) in all.iter_mut().zip(row) {
            *s += x;
        }
    }
    println!(
        "all arrows | micro arrived {:.2}, served {:.2}, at green {:.2}, at amber's end {:.2} | meso at green {:.2}, at amber's end {:.2}",
        all[0], all[1], all[2], all[3], all[4], all[5]
    );
    println!("per cycle, minutes 10-40; micro's arrivals on the approach: n (variance), p, and the variance of those for the arrow");
    for line in binomial {
        println!("{line}");
    }
    let entered = |s: f64| {
        let mut m = meso_city(&city, &meso_d, &macro_d, peak);
        m.run_until(s);
        m.log().entered
    };
    let (e10, e30) = (entered(600.0), entered(1800.0));
    for (&cap, (s10, s30)) in caps.iter().zip(&added) {
        println!(
            "an arrow serving at most {cap} a cycle: drawn arrivals hold over {:.2} s a vehicle over 10 minutes, {:.2} s over 30",
            s10 / e10,
            s30 / e30
        );
    }
    Ok(())
}
