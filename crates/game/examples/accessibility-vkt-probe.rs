//! How far the trips leaving each of `map`'s blocks drive against how near the block lies to the
//! city's floor for work, the larger city's file unless another is given (`Game::load_map`), set
//! beside the sign and the elasticity land-use-activity's pack exports for destination
//! accessibility on vehicle-miles travelled, taken against job accessibility by auto. A block's nearness to work is the mean, over every other block's
//! floor for work and weighted by it, of the free drive time to it from the block's first kerb
//! to that block's first, its cheapest route with the streets empty. A block's driving is the
//! vehicle trips leaving its kerbs over the day as the game splits them by mode
//! (`Game::trips_in`), each its cheapest route on the empty streets to the link it ends on,
//! counted on the map alone, so a trip to a gate is not counted past the gate. The probe prints
//! each block with dwellings, then the least-squares slope across those blocks of the log of the
//! km a vehicle trip against the log of the mean time to work, for all their trips and for those
//! to other blocks alone, and Spearman's rank correlation of the same two. A slope above zero
//! says that blocks farther from work drive farther. The slopes compare blocks of one city and
//! are not a household's elasticity, which holds other things equal; the gates' trips do not
//! depend on where work lies. The slopes are against time to work, which falls as access to it
//! rises, so their sign runs the other way to the pack's elasticity, and they are set beside it
//! and nothing is fitted to it. Output is evidence about the engine, never about cities.
//!
//!     cargo run --release -p game --example accessibility-vkt-probe -- [map]

use game::{Game, Place};
use sim_core::assign::{self, Trips};

/// The least-squares slope of `y` on `x`.
fn slope(x: &[f64], y: &[f64]) -> f64 {
    let n = x.len() as f64;
    let (mx, my) = (x.iter().sum::<f64>() / n, y.iter().sum::<f64>() / n);
    let sxy: f64 = x.iter().zip(y).map(|(a, b)| (a - mx) * (b - my)).sum();
    sxy / x.iter().map(|a| (a - mx).powi(2)).sum::<f64>()
}

/// Each of `v`'s ranks, from 1, ties sharing their mean rank.
fn ranks(v: &[f64]) -> Vec<f64> {
    let mut order: Vec<usize> = (0..v.len()).collect();
    order.sort_by(|&a, &b| v[a].total_cmp(&v[b]));
    let mut r = vec![0.0; v.len()];
    let mut i = 0;
    while i < order.len() {
        let mut j = i;
        while j + 1 < order.len() && v[order[j + 1]] == v[order[i]] {
            j += 1;
        }
        for &k in &order[i..=j] {
            r[k] = (i + j) as f64 / 2.0 + 1.0;
        }
        i = j + 1;
    }
    r
}

/// Spearman's rank correlation of `x` and `y`.
fn spearman(x: &[f64], y: &[f64]) -> f64 {
    let (rx, ry) = (ranks(x), ranks(y));
    slope(&rx, &ry) * (rx.iter().map(|a| a * a).sum::<f64>() - rx.iter().sum::<f64>().powi(2) / rx.len() as f64).sqrt()
        / (ry.iter().map(|a| a * a).sum::<f64>() - ry.iter().sum::<f64>().powi(2) / ry.len() as f64).sqrt()
}

fn main() -> Result<(), String> {
    let map = std::env::args().nth(1).unwrap_or_else(|| "larger-city.toml".to_string());
    let root = pack::repo_root()?;
    let game = Game::load_map(&root, &map, None)?;
    let lua = pack::load(&root.join("packs/land-use-activity.json")).map_err(|e| e.to_string())?;
    let id = "destination-accessibility-decreases-vmt";
    let effect = lua.effects.iter().find(|e| e.id == id).ok_or(format!("no {id}"))?;
    let m = effect.magnitude.as_ref().ok_or(format!("{id} has no magnitude"))?;
    println!("{map}");
    println!("land-use-activity's {id}: {:?}, elasticity {} ({:?}), the corpus's, {}", effect.sign, m.value, effect.tier, m.basis);
    let (city, meso) = (game.city(), game.lens().meso());
    let g = meso.graph();
    let arcs = assign::arcs_at(meso, &[]);
    let cost: Vec<f64> = arcs.iter().map(|a| a.free_time).collect();
    let length = |route: &[usize]| route.iter().map(|&i| g.link(arcs[i].link).length).sum::<f64>();
    let ends = city.ends();
    let blocks: Vec<usize> = (0..ends.len()).filter(|&i| matches!(ends[i].place, Place::Block(..)) && !ends[i].on.is_empty()).collect();
    // A block's dwellings and floor for work.
    let sizes = |i: usize| {
        let Place::Block(c, r, part) = ends[i].place else { return (0.0, 0.0) };
        city.demand.blocks.iter().filter(|b| (b.column, b.row, b.part) == (c, r, part)).fold((0.0, 0.0), |(h, w), b| {
            (h + b.dwellings.unwrap_or(0.0), w + b.floor_area.unwrap_or(0.0) + b.leasable_area.unwrap_or(0.0))
        })
    };
    let leaving = |i: usize, to_blocks: bool| {
        let (mut trips, mut metres) = (0.0, 0.0);
        let from_here: Vec<Trips> = (0..24)
            .flat_map(|h| game.trips_in(h).0.to_vec())
            .filter(|t| ends[i].on.contains(&t.origin))
            .filter(|t| !to_blocks || blocks.iter().any(|&j| ends[j].off.contains(&t.destination)))
            .collect();
        for (t, route) in from_here.iter().zip(assign::cheapest_routes(g.link_count(), &arcs, &from_here, &cost)) {
            trips += t.rate * 3600.0;
            metres += t.rate * 3600.0 * length(&route);
        }
        (trips, metres / 1e3)
    };
    println!("block        dwellings  work floor m²  mean time to work s  vehicle trips a day  km a vehicle trip  to blocks alone");
    let (mut x, mut all, mut among) = (Vec::new(), Vec::new(), Vec::new());
    for &i in &blocks {
        let (homes, _) = sizes(i);
        if homes <= 0.0 {
            continue;
        }
        let to: Vec<Trips> =
            blocks.iter().filter(|&&j| j != i).map(|&j| Trips { origin: ends[i].on[0], destination: ends[j].off[0], rate: 1.0 }).collect();
        let routes = assign::cheapest_routes(g.link_count(), &arcs, &to, &cost);
        let (mut weight, mut time) = (0.0, 0.0);
        for (&j, route) in blocks.iter().filter(|&&j| j != i).zip(&routes) {
            let w = sizes(j).1;
            weight += w;
            time += w * route.iter().map(|&k| cost[k]).sum::<f64>();
        }
        let ((trips, km), (btrips, bkm)) = (leaving(i, false), leaving(i, true));
        let Place::Block(c, r, part) = ends[i].place else { unreachable!() };
        let mean = time / weight;
        println!(
            "{:<12} {homes:>9.0}  {:>13.0}  {mean:>19.1}  {trips:>19.0}  {:>17.3}  {:>15.3}",
            format!("{c},{r} {part:?}"),
            sizes(i).1,
            km / trips,
            bkm / btrips
        );
        x.push(mean.ln());
        all.push((km / trips).ln());
        among.push((bkm / btrips).ln());
    }
    println!(
        "{} blocks with dwellings; slope of log km a vehicle trip on log mean time to work {:.4}, to blocks alone {:.4}; Spearman {:.4}, to blocks alone {:.4}",
        x.len(),
        slope(&x, &all),
        slope(&x, &among),
        spearman(&x, &all),
        spearman(&x, &among)
    );
    Ok(())
}
