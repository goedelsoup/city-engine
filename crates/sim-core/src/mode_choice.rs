//! Mode choice (macro tier): a nested logit over any tree of nests, and a work-trip model on
//! it with six modes, whose terms are those of Koppelman and Bhat's Model 26W.
//!
//! Each nest's θ is on the root's scale, as Koppelman and Bhat state theirs: a nest's θ lies in
//! (0, 1], and a nest inside another lies at or below its parent's. A nest's inclusive value is
//! I = θ ln Σ exp(W/θ) over what it holds, W being an alternative's utility or a nest's own I,
//! and what it holds is chosen with probability exp(W/θ) / Σ exp(W/θ). With every θ at 1 the
//! model is the multinomial logit.

use crate::trips::{person_trips, ModeShares};

/// A place in a nested logit's tree: an alternative, by its index into the utilities, or a nest.
#[derive(Debug, Clone, PartialEq)]
pub enum Tree {
    Alternative(usize),
    Nest { theta: f64, holds: Vec<Tree> },
}

/// A nested logit over `alternatives` alternatives, under a root of θ 1.
#[derive(Debug, Clone, PartialEq)]
pub struct NestedLogit {
    root: Vec<Tree>,
    alternatives: usize,
}

impl NestedLogit {
    /// Refuses a tree that does not hold each alternative exactly once, an empty nest, or a θ
    /// outside (0, its parent's θ].
    pub fn new(root: Vec<Tree>, alternatives: usize) -> Result<Self, String> {
        fn walk(t: &[Tree], parent: f64, seen: &mut [bool]) -> Result<(), String> {
            for node in t {
                match node {
                    Tree::Alternative(i) => {
                        let s = seen.get_mut(*i).ok_or_else(|| format!("alternative {i} is past the last"))?;
                        if *s {
                            return Err(format!("alternative {i} is in the tree twice"));
                        }
                        *s = true;
                    }
                    Tree::Nest { theta, holds } => {
                        if !(*theta > 0.0 && *theta <= parent) {
                            return Err(format!("a nest's θ {theta} is outside (0, {parent}]"));
                        }
                        if holds.is_empty() {
                            return Err("a nest holds nothing".into());
                        }
                        walk(holds, *theta, seen)?;
                    }
                }
            }
            Ok(())
        }
        let mut seen = vec![false; alternatives];
        walk(&root, 1.0, &mut seen)?;
        if let Some(i) = seen.iter().position(|s| !s) {
            return Err(format!("alternative {i} is not in the tree"));
        }
        Ok(NestedLogit { root, alternatives })
    }

    /// Each alternative's probability, given each one's utility; an alternative of utility
    /// −∞ is unavailable and has none, and a nest of none available drops out. At least one
    /// alternative must be available.
    pub fn probabilities(&self, v: &[f64]) -> Vec<f64> {
        assert_eq!(v.len(), self.alternatives, "one utility an alternative");
        let mut p = vec![0.0; self.alternatives];
        let i = inclusive(&self.root, 1.0, v);
        assert!(i > f64::NEG_INFINITY, "no alternative is available");
        share(&self.root, 1.0, v, 1.0, &mut p);
        p
    }

    /// The root's inclusive value, the expected maximum utility up to a constant.
    pub fn logsum(&self, v: &[f64]) -> f64 {
        inclusive(&self.root, 1.0, v)
    }
}

/// What a node offers its parent: an alternative's utility, or a nest's inclusive value.
fn offer(node: &Tree, v: &[f64]) -> f64 {
    match node {
        Tree::Alternative(i) => v[*i],
        Tree::Nest { theta, holds } => inclusive(holds, *theta, v),
    }
}

/// θ ln Σ exp(W/θ) over `holds`, shifted by its largest W; −∞ if none is available.
fn inclusive(holds: &[Tree], theta: f64, v: &[f64]) -> f64 {
    let w: Vec<f64> = holds.iter().map(|n| offer(n, v)).collect();
    let top = w.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    if top == f64::NEG_INFINITY {
        return top;
    }
    top + theta * w.iter().map(|&x| ((x - top) / theta).exp()).sum::<f64>().ln()
}

/// Spreads `mass` over `holds` by exp(W/θ), down to each alternative.
fn share(holds: &[Tree], theta: f64, v: &[f64], mass: f64, p: &mut [f64]) {
    let w: Vec<f64> = holds.iter().map(|n| offer(n, v)).collect();
    let top = w.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    if top == f64::NEG_INFINITY {
        return;
    }
    let e: Vec<f64> = w.iter().map(|&x| ((x - top) / theta).exp()).collect();
    let sum: f64 = e.iter().sum();
    for (node, ei) in holds.iter().zip(&e) {
        let m = mass * ei / sum;
        match node {
            Tree::Alternative(i) => p[*i] += m,
            Tree::Nest { theta, holds } => share(holds, *theta, v, m, p),
        }
    }
}

/// The six modes of a work trip, in the order [`WorkModeChoice`]'s arrays hold them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    DriveAlone,
    SharedRide2,
    SharedRide3Plus,
    Transit,
    Bike,
    Walk,
}

impl Mode {
    pub const ALL: [Mode; 6] = [Mode::DriveAlone, Mode::SharedRide2, Mode::SharedRide3Plus, Mode::Transit, Mode::Bike, Mode::Walk];

    /// Drive alone, both shared rides and transit.
    pub fn motorized(self) -> bool {
        !matches!(self, Mode::Bike | Mode::Walk)
    }
}

/// Vehicle trips a person trip makes at `shares`, by [`Mode::ALL`]: one for each driving
/// alone, a half for each in a shared ride of two, and one over `occupancy_3plus` for each in a
/// shared ride of three or more. Transit, bike and walk drive no vehicle of the city's.
pub fn vehicles_per_person(shares: &[f64; 6], occupancy_3plus: f64) -> f64 {
    shares[0] + shares[1] / 2.0 + shares[2] / occupancy_3plus
}

/// A work-trip mode choice of Model 26W's form, in SI, drive alone the base. Each array is by
/// [`Mode::ALL`]; drive alone's entries are zero, as are the shared rides' income terms.
/// Money is in 1990 US dollars. The tree is root → {motorized → {drive alone, transit, shared
/// ride → {shared ride 2, shared ride 3+}}, bike, walk}.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WorkModeChoice {
    pub constant: [f64; 6],
    /// On a destination in the CBD.
    pub cbd: [f64; 6],
    /// Per employee per m² of the work zone.
    pub employment_density: [f64; 6],
    /// Per vehicle per worker of the household.
    pub vehicles_per_worker: [f64; 6],
    /// Per 1990 dollar of yearly household income.
    pub income: [f64; 6],
    /// Per unit of cost over income, both in 1990 dollars; generic.
    pub cost_by_income: f64,
    /// Per second of travel time, on the motorized modes.
    pub time_motorized: f64,
    /// Per second of travel time, on bike and walk.
    pub time_non_motorized: f64,
    /// Per second of out-of-vehicle time per metre of distance, on the motorized modes.
    pub ovt_by_distance: f64,
    /// θ of the motorized nest.
    pub motorized_theta: f64,
    /// θ of the shared-ride nest, inside the motorized one.
    pub shared_ride_theta: f64,
}

/// One way a worker could make a trip: its travel time and out-of-vehicle time, s, and its
/// cost, 1990 dollars.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Leg {
    pub time: f64,
    pub out_of_vehicle: f64,
    pub cost: f64,
}

/// A worker's trip to work, and the ways open to it; a mode of `None` is not open.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Commute {
    /// Yearly household income, 1990 dollars.
    pub income: f64,
    pub vehicles_per_worker: f64,
    pub cbd: bool,
    /// Employees per m² of the work zone's commercial and industrial land, net.
    pub employment_density: f64,
    /// The trip's distance, m.
    pub distance: f64,
    pub legs: [Option<Leg>; 6],
}

impl Commute {
    /// The commute with a charge on every vehicle that makes it, 1990 dollars, shared among
    /// those riding: whole on driving alone, a half each on a shared ride of two, and one over
    /// `occupancy_3plus` each on a shared ride of three or more. Transit, bike and walk drive no
    /// vehicle of the city's and pay none.
    pub fn charged(mut self, charge: f64, occupancy_3plus: f64) -> Commute {
        for (leg, riders) in self.legs.iter_mut().zip([1.0, 2.0, occupancy_3plus]) {
            if let Some(leg) = leg {
                leg.cost += charge / riders;
            }
        }
        self
    }
}

/// Who makes a trip and what each way of making it takes beside the car's time, from which a
/// [`Commute`] is built for any trip by its car time and length. A vehicle's cost is shared
/// among its riders as [`Commute::charged`] shares a charge.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Traveller {
    /// Yearly household income, 1990 dollars.
    pub income: f64,
    pub vehicles_per_worker: f64,
    pub cbd: bool,
    /// Employees per m² of the work zone's commercial and industrial land, net.
    pub employment_density: f64,
    /// What driving a vehicle costs, 1990 dollars a metre.
    pub car_cost: f64,
    /// What each of a vehicle's trips costs beside its distance, 1990 dollars a trip; shared
    /// among its riders as the distance's cost is.
    pub car_cost_per_trip: f64,
    /// Time out of the vehicle driving alone, in a shared ride of two, and in one of three or
    /// more, s.
    pub out_of_vehicle: [f64; 3],
    /// How much longer a shared ride of two and one of three or more take than driving alone,
    /// door to door, s.
    pub shared_ride_extra: [f64; 2],
    pub occupancy_3plus: f64,
    /// m/s.
    pub bike_speed: f64,
    /// m/s.
    pub walk_speed: f64,
}

impl Traveller {
    /// The trip `metres` long that takes `car_time` s in the vehicle driving alone, and
    /// `on_foot` m long walked, with a charge of `charge` 1990 dollars on each vehicle that makes
    /// it. Model 26W's time counts in-vehicle and out-of-vehicle time, so each leg's time holds
    /// both. Biking takes the whole length and walking the walk at their speeds, out of no
    /// vehicle, and cost nothing; transit is not open.
    pub fn commute(&self, car_time: f64, metres: f64, on_foot: f64, charge: f64) -> Commute {
        let alone = car_time + self.out_of_vehicle[0];
        let times = [alone, alone + self.shared_ride_extra[0], alone + self.shared_ride_extra[1]];
        let vehicle = self.car_cost * metres + self.car_cost_per_trip;
        let riders = [1.0, 2.0, self.occupancy_3plus];
        let drive = |k: usize| Some(Leg { time: times[k], out_of_vehicle: self.out_of_vehicle[k], cost: vehicle / riders[k] });
        let free = |metres: f64, speed: f64| Some(Leg { time: metres / speed, out_of_vehicle: 0.0, cost: 0.0 });
        Commute {
            income: self.income,
            vehicles_per_worker: self.vehicles_per_worker,
            cbd: self.cbd,
            employment_density: self.employment_density,
            distance: metres,
            legs: [drive(0), drive(1), drive(2), None, free(metres, self.bike_speed), free(on_foot, self.walk_speed)],
        }
        .charged(charge, self.occupancy_3plus)
    }
}

/// Vehicle trips for each of ITE's when its person trips, at NCHRP 758's `baseline`, divide by
/// `shares`, by [`Mode::ALL`]: the person trips an ITE vehicle trip stands for, times the
/// vehicles a person trip makes at `shares`.
pub fn vehicles_per_ite_vehicle(baseline: ModeShares, shares: &[f64; 6], occupancy_3plus: f64) -> f64 {
    person_trips(1.0, baseline) * vehicles_per_person(shares, occupancy_3plus)
}

impl WorkModeChoice {
    /// The tree, with each mode its index in [`Mode::ALL`].
    pub fn tree(&self) -> Result<NestedLogit, String> {
        use Tree::Alternative as A;
        let shared = Tree::Nest { theta: self.shared_ride_theta, holds: vec![A(1), A(2)] };
        let motorized = Tree::Nest { theta: self.motorized_theta, holds: vec![A(0), A(3), shared] };
        NestedLogit::new(vec![motorized, A(4), A(5)], 6)
    }

    /// Each mode's utility for `c`; −∞ where the mode is not open.
    pub fn utilities(&self, c: &Commute) -> [f64; 6] {
        let mut v = [f64::NEG_INFINITY; 6];
        for (k, m) in Mode::ALL.into_iter().enumerate() {
            let Some(leg) = c.legs[k] else { continue };
            let time = if m.motorized() {
                self.time_motorized * leg.time + self.ovt_by_distance * leg.out_of_vehicle / c.distance
            } else {
                self.time_non_motorized * leg.time
            };
            v[k] = self.constant[k]
                + self.cost_by_income * leg.cost / c.income
                + time
                + self.income[k] * c.income
                + self.vehicles_per_worker[k] * c.vehicles_per_worker
                + if c.cbd { self.cbd[k] } else { 0.0 }
                + self.employment_density[k] * c.employment_density;
        }
        v
    }

    /// Each mode's probability for `c`, by [`Mode::ALL`].
    pub fn shares(&self, c: &Commute) -> Result<[f64; 6], String> {
        let p = self.tree()?.probabilities(&self.utilities(c));
        Ok([p[0], p[1], p[2], p[3], p[4], p[5]])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: f64, b: f64) -> bool {
        (a - b).abs() < 1e-12
    }

    #[test]
    fn with_every_theta_at_one_it_is_the_multinomial_logit() {
        let v = [0.3, -1.2, 0.8, 0.0, -0.4];
        let tree = vec![
            Tree::Nest {
                theta: 1.0,
                holds: vec![Tree::Alternative(0), Tree::Nest { theta: 1.0, holds: vec![Tree::Alternative(2), Tree::Alternative(4)] }],
            },
            Tree::Alternative(1),
            Tree::Alternative(3),
        ];
        let p = NestedLogit::new(tree, 5).unwrap().probabilities(&v);
        let sum: f64 = v.iter().map(|x| x.exp()).sum();
        for (pi, vi) in p.iter().zip(v) {
            assert!(close(*pi, vi.exp() / sum));
        }
    }

    #[test]
    fn a_two_level_tree_matches_its_closed_form() {
        // {A, B} in a nest of θ, C alone: P(A) = P(nest) · e^(V_A/θ) / (e^(V_A/θ) + e^(V_B/θ)).
        let (theta, v) = (0.4, [0.5, 0.1, 0.2]);
        let tree = vec![Tree::Nest { theta, holds: vec![Tree::Alternative(0), Tree::Alternative(1)] }, Tree::Alternative(2)];
        let p = NestedLogit::new(tree, 3).unwrap().probabilities(&v);
        let inner = (v[0] / theta).exp() + (v[1] / theta).exp();
        let iv = theta * inner.ln();
        let nest = iv.exp() / (iv.exp() + v[2].exp());
        assert!(close(p[0], nest * (v[0] / theta).exp() / inner));
        assert!(close(p[1], nest * (v[1] / theta).exp() / inner));
        assert!(close(p[2], 1.0 - nest));
    }

    #[test]
    fn an_unavailable_alternative_has_none_and_an_empty_nest_drops_out() {
        let tree = vec![
            Tree::Nest { theta: 0.5, holds: vec![Tree::Alternative(0), Tree::Alternative(1)] },
            Tree::Alternative(2),
            Tree::Alternative(3),
        ];
        let nl = NestedLogit::new(tree, 4).unwrap();
        let p = nl.probabilities(&[f64::NEG_INFINITY, f64::NEG_INFINITY, 0.0, 0.0]);
        assert_eq!(p, vec![0.0, 0.0, 0.5, 0.5]);
        let p = nl.probabilities(&[f64::NEG_INFINITY, 0.3, 0.3, 0.3]);
        assert!(p[0] == 0.0 && close(p[1], 1.0 / 3.0) && close(p[1] + p[2] + p[3], 1.0));
    }

    #[test]
    fn it_refuses_a_tree_that_is_not_one() {
        let a = Tree::Alternative;
        assert!(NestedLogit::new(vec![a(0), a(0)], 2).is_err());
        assert!(NestedLogit::new(vec![a(0)], 2).is_err());
        assert!(NestedLogit::new(vec![a(0), a(2)], 2).is_err());
        assert!(NestedLogit::new(vec![Tree::Nest { theta: 1.2, holds: vec![a(0)] }], 1).is_err());
        assert!(NestedLogit::new(vec![Tree::Nest { theta: 0.0, holds: vec![a(0)] }], 1).is_err());
        let inner_above = Tree::Nest { theta: 0.6, holds: vec![a(0)] };
        assert!(NestedLogit::new(vec![Tree::Nest { theta: 0.5, holds: vec![inner_above] }], 1).is_err());
        assert!(NestedLogit::new(vec![Tree::Nest { theta: 0.5, holds: vec![] }, a(0)], 1).is_err());
    }

    /// Model 26W's form with round, made-up coefficients, so the test checks the model's
    /// arithmetic and not any corpus figure.
    fn model() -> WorkModeChoice {
        WorkModeChoice {
            constant: [0.0, -1.0, -1.5, -0.5, -1.0, 0.5],
            cbd: [0.0, 0.3, 0.5, 0.9, 0.5, 0.1],
            employment_density: [0.0, 1e-4, 1e-4, 2e-4, 1e-4, 2e-4],
            vehicles_per_worker: [0.0, -0.2, -0.2, -0.7, -0.7, -0.8],
            income: [0.0, 0.0, 0.0, -4e-6, -1e-5, -7e-6],
            cost_by_income: -3000.0,
            time_motorized: -0.015 / 60.0,
            time_non_motorized: -0.05 / 60.0,
            ovt_by_distance: -0.1 * 1609.344 / 60.0,
            motorized_theta: 0.7,
            shared_ride_theta: 0.25,
        }
    }

    fn commute() -> Commute {
        let leg = |min: f64, ovt: f64, cost: f64| Some(Leg { time: min * 60.0, out_of_vehicle: ovt * 60.0, cost });
        Commute {
            income: 40_000.0,
            vehicles_per_worker: 1.0,
            cbd: true,
            employment_density: 5_000.0,
            distance: 3_000.0,
            legs: [
                leg(10.0, 2.0, 1.5),
                leg(12.0, 4.0, 0.75),
                leg(14.0, 6.0, 0.5),
                leg(25.0, 10.0, 1.0),
                leg(14.0, 0.0, 0.0),
                leg(36.0, 0.0, 0.0),
            ],
        }
    }

    #[test]
    fn a_commutes_utilities_add_up_its_terms() {
        let (m, c) = (model(), commute());
        let v = m.utilities(&c);
        let ovt = |min: f64| m.ovt_by_distance * min * 60.0 / c.distance;
        let da = m.cost_by_income * 1.5 / c.income + m.time_motorized * 600.0 + ovt(2.0);
        assert!(close(v[0], da));
        let transit =
            -0.5 + m.cost_by_income * 1.0 / c.income + m.time_motorized * 1500.0 + ovt(10.0) - 4e-6 * 40_000.0 - 0.7 + 0.9 + 2e-4 * 5_000.0;
        assert!(close(v[3], transit));
        let walk = 0.5 + m.time_non_motorized * 36.0 * 60.0 - 7e-6 * 40_000.0 - 0.8 + 0.1 + 2e-4 * 5_000.0;
        assert!(close(v[5], walk));
    }

    #[test]
    fn slowing_driving_alone_draws_more_from_its_nest_than_from_walking() {
        let m = model();
        let base = m.shares(&commute()).unwrap();
        assert!(close(base.iter().sum::<f64>(), 1.0));
        let mut slow = commute();
        slow.legs[0].as_mut().unwrap().time += 600.0;
        let after = m.shares(&slow).unwrap();
        assert!(after[0] < base[0]);
        // Within the motorized nest, the shared rides and transit gain proportionally more than walk.
        let gain = |k: usize| after[k] / base[k];
        assert!(gain(1) > gain(5) && gain(3) > gain(5) && gain(5) > 1.0);
    }

    #[test]
    fn a_mode_not_open_takes_no_share() {
        let mut c = commute();
        c.legs[3] = None;
        let p = model().shares(&c).unwrap();
        assert_eq!(p[3], 0.0);
        assert!(close(p.iter().sum::<f64>(), 1.0));
    }

    #[test]
    fn a_shared_ride_counts_one_vehicle_for_its_riders() {
        assert!(close(vehicles_per_person(&[1.0, 0.0, 0.0, 0.0, 0.0, 0.0], 3.0), 1.0));
        assert!(close(vehicles_per_person(&[0.0, 1.0, 0.0, 0.0, 0.0, 0.0], 3.0), 0.5));
        assert!(close(vehicles_per_person(&[0.0, 0.0, 1.0, 0.0, 0.0, 0.0], 4.0), 0.25));
        assert!(close(vehicles_per_person(&[0.4, 0.2, 0.3, 0.05, 0.03, 0.02], 3.0), 0.6));
    }

    #[test]
    fn a_charge_is_shared_among_a_vehicle_s_riders_and_cuts_driving() {
        let leg = |cost: f64| Some(Leg { time: 600.0, out_of_vehicle: 120.0, cost });
        let c = Commute {
            income: 40_000.0,
            vehicles_per_worker: 1.0,
            cbd: false,
            employment_density: 0.0,
            distance: 3000.0,
            legs: [leg(0.3), leg(0.15), leg(0.1), None, leg(0.0), leg(0.0)],
        };
        let charged = c.charged(3.0, 3.5);
        let cost = charged.legs.map(|l| l.map(|l| l.cost));
        assert_eq!(cost, [Some(3.3), Some(1.65), Some(0.1 + 3.0 / 3.5), None, Some(0.0), Some(0.0)]);
        let m = WorkModeChoice {
            constant: [0.0; 6],
            cbd: [0.0; 6],
            employment_density: [0.0; 6],
            vehicles_per_worker: [0.0; 6],
            income: [0.0; 6],
            cost_by_income: -3000.0,
            time_motorized: -0.0149 / 60.0,
            time_non_motorized: -0.03 / 60.0,
            ovt_by_distance: 0.0,
            motorized_theta: 0.725,
            shared_ride_theta: 0.242,
        };
        let (before, after) = (m.shares(&c).unwrap(), m.shares(&charged).unwrap());
        assert!(vehicles_per_person(&after, 3.5) < vehicles_per_person(&before, 3.5));
        assert!(after[4] > before[4] && after[5] > before[5]);
    }
    #[test]
    fn a_traveller_shares_its_vehicle_and_a_split_counts_vehicles_against_ite() {
        let t = Traveller {
            income: 40_000.0,
            vehicles_per_worker: 1.0,
            cbd: false,
            employment_density: 0.0,
            car_cost: 0.0001,
            car_cost_per_trip: 0.0,
            out_of_vehicle: [120.0, 240.0, 360.0],
            shared_ride_extra: [300.0, 600.0],
            occupancy_3plus: 3.5,
            bike_speed: 5.0,
            walk_speed: 1.25,
        };
        let c = t.commute(600.0, 3000.0, 2500.0, 0.0);
        let legs = c.legs.map(|l| l.map(|l| (l.time, l.out_of_vehicle, l.cost)));
        assert_eq!(legs[0], Some((720.0, 120.0, 0.3)));
        assert_eq!(legs[1], Some((1020.0, 240.0, 0.15)));
        assert_eq!(legs[2], Some((1320.0, 360.0, 0.3 / 3.5)));
        assert_eq!((legs[3], legs[4], legs[5]), (None, Some((600.0, 0.0, 0.0)), Some((2000.0, 0.0, 0.0))));
        assert_eq!(t.commute(600.0, 3000.0, 2500.0, 2.0), c.charged(2.0, 3.5));
        // A cost each trip pays whatever its length is shared among the riders as the distance's is.
        let per_trip = Traveller { car_cost_per_trip: 0.5, ..t }.commute(600.0, 3000.0, 2500.0, 0.0);
        let costs = per_trip.legs.map(|l| l.map(|l| l.cost));
        assert_eq!(costs, [Some(0.8), Some(0.4), Some(0.8 / 3.5), None, Some(0.0), Some(0.0)]);
        assert_eq!(per_trip.legs.map(|l| l.map(|l| l.time)), c.legs.map(|l| l.map(|l| l.time)));
        let baseline = ModeShares { occupancy: 1.25, transit: 0.0, walk_bike: 0.2 };
        let all_alone = [1.0, 0.0, 0.0, 0.0, 0.0, 0.0];
        assert!(close(vehicles_per_ite_vehicle(baseline, &all_alone, 3.5), 1.25 / 0.8));
        let half_walk = [0.5, 0.0, 0.0, 0.0, 0.0, 0.5];
        assert!(close(vehicles_per_ite_vehicle(baseline, &half_walk, 3.5), 0.5 * 1.25 / 0.8));
    }
}
