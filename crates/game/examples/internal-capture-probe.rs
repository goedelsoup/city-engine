//! NCHRP 684's internal capture estimator (`game::CaptureDefaults`) on a hypothetical mixed-use
//! development in the PM peak hour: 200,000 sq ft of general office, a 200,000 sq ft shopping
//! centre and 600 mid-rise flats on 40 acres. The probe screens it and the starter city's
//! sites; prints each use's ITE trips entering and exiting, the balanced internal trips with no
//! walk between the uses, and the share of trip ends that stay on site; then that share as every
//! pair's walk lengthens, and, as a probe beside the pack's, as the share of retail's trips that
//! enter, which the pack gives only at inference, runs from 0.1 to 0.9. Nothing in the loop
//! captures trips.
//! A probe; output is evidence about the engine, never about cities.
//!
//!     cargo run --release -p game --example internal-capture-probe

use game::{CaptureDefaults, StarterCity};
use sim_core::capture::{capture, Use, UseTrips};

const FT2: f64 = 0.3048 * 0.3048;
const ACRE: f64 = 43_560.0 * FT2;

fn main() {
    let root = pack::repo_root().expect("repo root");
    let d = CaptureDefaults::load(&root).expect("capture defaults");
    let c = &d.0;
    println!("{}; PM peak rates and the share entering:", c.set);
    for r in &c.pm_rates {
        println!("  {:12} ITE {} ({}), {:.0}% entering ({})", r.land_use.name(), r.code, r.pick, 100.0 * r.entering, r.entering_pick);
    }
    let s = c.screen;
    println!(
        "screen: {} or more of the six uses, at least {:.0} m² of floor space, a site of at most {:.0} m² ({:.0} acres)",
        s.min_uses,
        s.min_floor_area,
        s.max_site_area,
        s.max_site_area / ACRE
    );

    let city = StarterCity::parse(&std::fs::read_to_string(root.join("starter-city.toml")).expect("level")).expect("starter city");
    let refused = city.demand.sites.iter().filter(|site| {
        // Each starter site is one land use, so at most one of the six; it gives no site area.
        let floor = site.floor_area.or(site.leasable_area).unwrap_or(0.0);
        !s.refusals(0.0, floor, 1).is_empty()
    });
    println!("starter city: {} of its {} sites fall outside the screen, each one land use", refused.count(), city.demand.sites.len());

    let (office, retail, flats, site) = (200_000.0 * FT2, 200_000.0 * FT2, 600.0, 40.0 * ACRE);
    let sizes = [(Use::Office, office), (Use::Retail, retail), (Use::Residential, flats)];
    // Floor space counts office's and retail's areas; the flats are given in dwellings.
    let why = s.refusals(site, office + retail, sizes.len());
    println!(
        "development: {:.0} m² office, {:.0} m² retail, {flats} flats on {:.0} m²: {}",
        office,
        retail,
        site,
        if why.is_empty() { "screens in".to_owned() } else { why.join("; ") }
    );

    let trips = d.pm_trips(&sizes).expect("pm trips");
    println!("PM peak hour, vehicle trips: use, entering, exiting");
    for (u, _) in sizes {
        println!("  {:12} {:7.1} {:7.1}", u.name(), trips.enter[u as usize], trips.exit[u as usize]);
    }
    let sums = |m: &[[f64; 6]; 6]| sizes.map(|(u, _)| format!("{:.2}", m[u as usize].iter().sum::<f64>())).join(" ");
    println!("each use's shares over all six uses, summed: exiting {}; entering {}", sums(&c.pm.exit), sums(&c.pm.enter));

    let k = capture(&c.pm, &trips, None);
    println!("internal trips with no walk between uses, from (rows) to (columns): office, retail, residential");
    for (i, _) in sizes {
        let row: Vec<String> = sizes.iter().map(|&(j, _)| format!("{:7.1}", k.internal[i as usize][j as usize])).collect();
        println!("  {:12} {}", i.name(), row.join(" "));
    }
    let total: f64 = trips.enter.iter().chain(&trips.exit).sum();
    println!("{:.0} trip ends, {:.1}% internal; {:.0} reach the street", total, 100.0 * k.share(&trips), total * (1.0 - k.share(&trips)));

    println!("every pair the same walk apart: m, % internal");
    for m in [0.0, 50.0, 100.0, 200.0, 300.0, 400.0, 500.0, 750.0, 1000.0, 1250.0] {
        let walk = |_: Use, _: Use| m;
        let k = capture(&c.pm, &trips, Some((&c.proximity, &walk)));
        println!("  {m:6.0} {:5.1}", 100.0 * k.share(&trips));
    }

    println!("retail's share entering, with no walk: share, % internal");
    let r = Use::Retail as usize;
    let ends = trips.enter[r] + trips.exit[r];
    for e in [0.1, 0.2, 0.3, 0.4, 0.5, 0.6, 0.7, 0.8, 0.9] {
        let t = UseTrips { enter: replace(trips.enter, r, ends * e), exit: replace(trips.exit, r, ends * (1.0 - e)) };
        println!("  {e:.1}   {:5.1}", 100.0 * capture(&c.pm, &t, None).share(&t));
    }
}

fn replace(mut a: [f64; 6], i: usize, v: f64) -> [f64; 6] {
    a[i] = v;
    a
}
