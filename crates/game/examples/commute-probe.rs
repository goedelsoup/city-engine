//! What the starter city's trips would become as person trips split by its work mode choice.
//! It routes the busiest hour's ITE vehicle trips between the gates and the blocks to user
//! equilibrium as the game does, turns each origin and destination's vehicles into person trips at NCHRP 758's
//! baseline, splits those by Model 26W, and counts the vehicles they would drive, against the
//! ITE trips they came from. It does so for all the city's trips and for those between its
//! homes (ITE 210, 220, 221) and its industrial park and offices (130, 710), the ones most like
//! trips to work; a block with several uses counts as the one that sends the most.
//!
//! A car's time and length are its route's at the equilibrium's costs, and walking is at the
//! mean of the desired speeds the game's walkers draw. The city has no transit, so none is
//! open. The rest is a probe's, not level content or corpus values: a worker of household
//! income 40,000 1990 dollars and one vehicle a worker, outside the CBD, a car costing 10 1990
//! cents a km with 2 min out of the vehicle, shared rides 5 and 10 min slower with 4 and 6 min
//! out and half and a third the cost, and a bike at 15 km/h. That ITE's trips of every purpose are split by a model
//! of trips to work is the probe's assumption. Each trip also runs from its origin's site to
//! its gate and from its gate to its destination's site, the distances the level gives, scaled
//! by the argument (0 for gate to gate, and always 0 at a block's kerb), at the free speed of meso's curve with no one else on
//! the road. Work-zone employment density is swept at 0, 24 and 1,068 in the variable's own unit,
//! the estimation data's median and maximum: travel-demand holds that the printed employees a
//! square mile is not that unit and leaves what it is open, and the pack still gives the printed
//! unit, so the probe hands the binding each value as if in it. Output is evidence about the
//! engine, never about cities.
//!
//!     cargo run --release -p game --example commute-probe -- [scale of the sites' distances]

use game::{
    busiest_hour, city_trips, route, MacroDefaults, MesoDefaults, ModeChoiceDefaults, PedestrianDefaults, PersonTripDefaults, Place,
    StarterCity,
};
use sim_core::assign;
use sim_core::mode_choice::{vehicles_per_person, Commute, Leg, Mode};
use sim_core::network::LinkId;
use sim_core::trips::person_trips;

const SQUARE_MILE: f64 = 1609.344 * 1609.344;
const HOMES: [&str; 3] = ["210", "220", "221"];
const WORK: [&str; 2] = ["130", "710"];

/// Person trips an hour by mode, and the vehicles they would drive, summed over some trips.
#[derive(Default)]
struct Tally {
    ite: f64,
    persons: f64,
    by_mode: [f64; 6],
    vehicles: f64,
}

impl Tally {
    fn print(&self, label: &str) {
        let share = |k: usize| self.by_mode[k] / self.persons;
        println!(
            "  {label:<9} ITE {:>6.0} veh/h, {:>6.0} persons/h: alone {:.3} SR2 {:.3} SR3+ {:.3} transit {:.3} bike {:.3} walk {:.3}; {:>6.0} veh/h, {:.3} of ITE",
            self.ite,
            self.persons,
            share(0),
            share(1),
            share(2),
            share(3),
            share(4),
            share(5),
            self.vehicles,
            self.vehicles / self.ite
        );
    }
}

fn main() -> Result<(), String> {
    let scale: f64 = std::env::args().nth(1).map_or(Ok(0.0), |a| a.parse().map_err(|e| format!("{a}: {e}")))?;
    let root = pack::repo_root()?;
    let text = std::fs::read_to_string(root.join("starter-city.toml")).map_err(|e| e.to_string())?;
    let (meso_d, macro_d) = (MesoDefaults::load(&root)?, MacroDefaults::load(&root)?);
    let city = game::settled(&StarterCity::parse(&text)?, &meso_d, &macro_d);
    let (persons, (set, model)) = (PersonTripDefaults::load(&root)?, ModeChoiceDefaults::load(&root)?.work);
    let walk_speed = PedestrianDefaults::load(&root)?.desired_speed.mean;
    let hour = busiest_hour(&city, &macro_d);
    let meso = game::meso_city(&city, &meso_d, &macro_d, hour);
    let trips = city_trips(&city, &macro_d, hour);
    let bpr = macro_d.bpr.1;
    let (a, _) = route(&meso, &trips, bpr);
    let arcs = assign::arcs_at(&meso, &a.flows);
    let cost: Vec<f64> = arcs.iter().zip(&a.flows).map(|(arc, &v)| arc.time(bpr, v)).collect();
    let routes = assign::cheapest_routes(meso.graph().link_count(), &arcs, &trips, &cost);
    let ends = city.ends();
    let site = |link: LinkId, entry: bool| -> Result<(String, f64), String> {
        let end = ends.iter().find(|e| if entry { e.on.contains(&link) } else { e.off.contains(&link) }).ok_or("a trip end is no end")?;
        match end.place {
            Place::Gate(gate) => match city.sites_at(&gate).collect::<Vec<_>>()[..] {
                [s] => Ok((s.land_use.clone(), s.distance * scale)),
                _ => Err("the probe reads one site behind each gate".into()),
            },
            Place::Block(..) => {
                let sent = |l: &&dyn game::Land| macro_d.departures(*l).unwrap_or(0.0);
                let most = city.land_at(end).into_iter().max_by(|a, b| sent(a).total_cmp(&sent(b))).ok_or("a block with no use")?;
                Ok((most.land_use().to_string(), 0.0))
            }
        }
    };
    let free_speed = meso.graph().link(arcs[0].link).length / arcs[0].free_time;
    println!(
        "Model 26W, set {set}, at {hour:02}:00; baseline {} persons a vehicle, shared rides of 3+ carrying {}; walking at {walk_speed:.2} m/s; the sites' distances scaled by {scale}, driven at {:.1} km/h",
        persons.baseline.occupancy,
        persons.occupancy_3plus,
        free_speed * 3.6
    );
    let legs: Vec<(f64, f64)> = routes
        .iter()
        .map(|r| (r.iter().map(|&i| cost[i]).sum(), r.iter().map(|&i| meso.graph().link(arcs[i].link).length).sum()))
        .collect();
    let (lo, hi) = legs.iter().fold((f64::INFINITY, 0.0_f64), |(lo, hi), &(_, m)| (lo.min(m), hi.max(m)));
    let mean_min = legs.iter().zip(&trips).map(|(l, t)| l.0 * t.rate).sum::<f64>() / trips.iter().map(|t| t.rate).sum::<f64>() / 60.0;
    println!("  {} origin–destination pairs, routes {lo:.0} to {hi:.0} m, {mean_min:.1} min by car on average per vehicle", trips.len());
    // Each trip whole: its origin's and destination's land uses, and its car time, s, and metres
    // from site to site.
    let mut whole = Vec::with_capacity(trips.len());
    for (t, &(car_s, metres)) in trips.iter().zip(&legs) {
        let ((o, o_m), (d, d_m)) = (site(t.origin, true)?, site(t.destination, false)?);
        whole.push((o, d, car_s + (o_m + d_m) / free_speed, metres + o_m + d_m));
    }
    let (lo, hi) = whole.iter().fold((f64::INFINITY, 0.0_f64), |(lo, hi), w| (lo.min(w.3), hi.max(w.3)));
    let per_vehicle = |x: Vec<f64>| x.iter().zip(&trips).map(|(x, t)| x * t.rate).sum::<f64>() / trips.iter().map(|t| t.rate).sum::<f64>();
    println!(
        "  site to site {:.1} to {:.1} km, {:.1} km and {:.1} min by car on average per vehicle",
        lo / 1000.0,
        hi / 1000.0,
        per_vehicle(whole.iter().map(|w| w.3).collect()) / 1000.0,
        per_vehicle(whole.iter().map(|w| w.2).collect()) / 60.0
    );
    for density in [0.0, 24.0, 1_068.0] {
        println!("employment density {density} in the variable's own unit:");
        let (mut all, mut commute) = (Tally::default(), Tally::default());
        for (t, (o, d, car_s, metres)) in trips.iter().zip(&whole) {
            let (car, metres) = (car_s / 60.0, *metres);
            let km = metres / 1000.0;
            let leg = |min: f64, out: f64, cost: f64| Some(Leg { time: min * 60.0, out_of_vehicle: out * 60.0, cost });
            let c = Commute {
                income: 40_000.0,
                vehicles_per_worker: 1.0,
                cbd: false,
                employment_density: density / SQUARE_MILE,
                distance: metres,
                legs: [
                    leg(car + 2.0, 2.0, 0.10 * km),
                    leg(car + 7.0, 4.0, 0.05 * km),
                    leg(car + 12.0, 6.0, 0.10 * km / 3.0),
                    None,
                    leg(km / 15.0 * 60.0, 0.0, 0.0),
                    leg(metres / walk_speed / 60.0, 0.0, 0.0),
                ],
            };
            let shares = model.shares(&c)?;
            let ite = t.rate * 3600.0;
            let p = person_trips(ite, persons.baseline);
            let (o, d) = (o.as_str(), d.as_str());
            let is_commute = (HOMES.contains(&o) && WORK.contains(&d)) || (WORK.contains(&o) && HOMES.contains(&d));
            for tally in std::iter::once(&mut all).chain(is_commute.then_some(&mut commute)) {
                tally.ite += ite;
                tally.persons += p;
                for (k, _) in Mode::ALL.iter().enumerate() {
                    tally.by_mode[k] += p * shares[k];
                }
                tally.vehicles += p * vehicles_per_person(&shares, persons.occupancy_3plus);
            }
        }
        all.print("all");
        commute.print("commute");
    }
    Ok(())
}
