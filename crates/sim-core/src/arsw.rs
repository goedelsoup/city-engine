//! Ahlfeldt, Redding, Sturm and Wolf's quantitative city model (macro tier). Workers choose a
//! block to live in and a block to work in, each pair with a Fréchet-distributed taste of shape
//! ε, trading the wage against the amenity, the floor price and the commute, whose cost is
//! e^(κτ) for τ the travel time. Firms pay wages and floor prices out of Cobb-Douglas output in
//! labour and floor space. A block's productivity rises with the travel-time-weighted
//! employment density around it, Aⱼ = aⱼ Υⱼ^λ with Υⱼ = Σₛ e^(−δτⱼₛ) H_Mₛ/Kₛ, and its amenity
//! with the residents around it, Bᵢ = bᵢ Ωᵢ^η with Ωᵢ = Σₛ e^(−ρτᵢₛ) H_Rₛ/Kₛ.
//!
//! The engine's closure: each block's floor space for living and for work is given, so the
//! model's choice of use by the commercial wedge ξ does not arise, and the city holds a fixed
//! number of workers, not as many as come at a reservation utility. Every relation is a power
//! or an exponential, so a common rescaling of the workers, of every block's residential floor,
//! of its commercial floor or of its land rescales the prices alike and leaves where workers
//! live and work, and every ratio of one block's price to another's, unchanged. The solver
//! works on one worker and reports nothing that depends on the scale.
//!
//! The paper's own closure, population moving freely between the city and the wider economy at
//! a reservation utility, is the scale: H workers on the floor and land of one are one worker on
//! a Hth of each, so productivity rises as H^λ, wages as H^(λ+α−1), amenity as H^η and both
//! floor prices as H^(λ+α), and every pair's utility moves alike, by θ ln H with
//! θ = η + λ + α − 1 − (1−β)(λ+α). Where θ is negative the city draws workers until its expected
//! utility falls to the reservation's, at ln H = (Ū − U₁)/θ for U₁ its utility on one worker
//! ([`Arsw::open`]), and its prices are those on one worker times H^(λ+α).

/// The model's parameters, travel-time rates per second.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Arsw {
    /// The Fréchet shape of workers' tastes over pairs of blocks, ε.
    pub epsilon: f64,
    /// The semi-elasticity of commuting in travel time, ν = εκ, per second.
    pub nu: f64,
    /// Productivity's elasticity to the employment density around a block, λ.
    pub lambda: f64,
    /// The decay of production spillovers in travel time, δ, per second.
    pub delta: f64,
    /// Amenity's elasticity to the resident density around a block, η.
    pub eta: f64,
    /// The decay of residential spillovers in travel time, ρ, per second.
    pub rho: f64,
    /// Labour's share in production, α; floor space takes 1 − α.
    pub alpha: f64,
    /// Goods' share in utility, β; floor space takes 1 − β.
    pub beta: f64,
    /// Capital's share in building floor space, µ; land takes 1 − µ.
    pub mu: f64,
    /// Whether a block's own workers and residents count in the densities around it.
    pub own_in_spillovers: bool,
}

impl Arsw {
    /// The land price of a block against another's, from their floor prices: floor is built
    /// from capital and land, Q = χR^(1−µ).
    pub fn land_ratio(&self, floor_ratio: f64) -> f64 {
        floor_ratio.powf(1.0 / (1.0 - self.mu))
    }

    /// How the city's expected utility moves in the log of its workers on fixed floor and land,
    /// θ = η + λ + α − 1 − (1−β)(λ+α).
    pub fn utility_in_workers(&self) -> f64 {
        self.eta + self.lambda + self.alpha - 1.0 - (1.0 - self.beta) * (self.lambda + self.alpha)
    }

    /// How every price moves in the log of the city's workers on fixed floor and land, λ + α.
    pub fn price_in_workers(&self) -> f64 {
        self.lambda + self.alpha
    }

    /// The workers, against the one the solver works on, that the city `e` draws while workers
    /// move freely to and from the wider economy at the expected utility `reservation`, on the
    /// scale [`Equilibrium::utility`] is in. Refused where utility does not fall in workers, as
    /// the city would then draw without end or empty.
    pub fn open(&self, e: &Equilibrium, reservation: f64) -> Result<f64, String> {
        let theta = self.utility_in_workers();
        if theta >= 0.0 {
            return Err(format!("utility rises in workers (θ = {theta}), so the open city has no size"));
        }
        Ok(((reservation - e.utility) / theta).exp())
    }
}

/// A block: its floor space for living and for work, in any unit held for each across the city,
/// its land, and its productivity and amenity fundamentals, aᵢ and bᵢ.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Block {
    pub residential_floor: f64,
    pub commercial_floor: f64,
    pub land: f64,
    pub productivity: f64,
    pub amenity: f64,
}

/// Where the city's one worker lives and works, and the prices that hold them there; a block
/// with no floor of a kind has none of its workers and no price for it.
#[derive(Debug, Clone, PartialEq)]
pub struct Equilibrium {
    /// The share of workers living in each block.
    pub residents: Vec<f64>,
    /// The share working in each block.
    pub workers: Vec<f64>,
    /// `commutes[i][j]`, the share living in i and working in j.
    pub commutes: Vec<Vec<f64>>,
    pub wage: Vec<f64>,
    /// The residential floor price, Q.
    pub floor_price: Vec<f64>,
    /// The commercial floor price, q.
    pub commercial_price: Vec<f64>,
    /// The expected utility of the city's one worker, the log of the sum over pairs of blocks of
    /// e^(ε u), over ε, up to the Fréchet scale's constant.
    pub utility: f64,
    pub iterations: usize,
}

impl Equilibrium {
    /// What each block's land earns, per unit of land: floor is built from capital and land in
    /// Cobb-Douglas shares, so land takes 1 − µ of what the block's floor earns, its floor for
    /// living at Q and for work at q, as the floor stands. Unlike [`Arsw::land_ratio`], which
    /// prices the land under floor built to its price, it holds for blocks of any mix of uses
    /// and any floor. Like the prices, it is in the solver's units; only its ratios between
    /// blocks mean anything.
    pub fn land_rent(&self, m: &Arsw, blocks: &[Block]) -> Vec<f64> {
        blocks
            .iter()
            .enumerate()
            .map(|(i, b)| {
                (1.0 - m.mu) * (self.floor_price[i] * b.residential_floor + self.commercial_price[i] * b.commercial_floor) / b.land
            })
            .collect()
    }
}

/// The equilibrium of `blocks`, `times[i][j]` the travel time from i to j in seconds, found by
/// damped iteration on where workers live and work from an even spread over floor space.
/// `times[i][i]` is the commute within a block, and discounts its own density only if
/// [`Arsw::own_in_spillovers`]. Refused if it does not settle, or if no commute is worth anything,
/// as when the only blocks to work in have no workers around them.
pub fn equilibrium(m: &Arsw, blocks: &[Block], times: &[Vec<f64>]) -> Result<Equilibrium, String> {
    let n = blocks.len();
    if times.len() != n || times.iter().any(|row| row.len() != n) {
        return Err(format!("{n} blocks need an {n} by {n} table of travel times"));
    }
    let homes: Vec<usize> = (0..n).filter(|&i| blocks[i].residential_floor > 0.0).collect();
    let works: Vec<usize> = (0..n).filter(|&j| blocks[j].commercial_floor > 0.0).collect();
    if homes.is_empty() || works.is_empty() {
        return Err("the city needs a block to live in and a block to work in".into());
    }
    let spread = |floor: fn(&Block) -> f64| {
        let total: f64 = blocks.iter().map(floor).sum();
        blocks.iter().map(|b| floor(b) / total).collect::<Vec<_>>()
    };
    let mut residents = spread(|b| b.residential_floor);
    let mut workers = spread(|b| b.commercial_floor);
    let mut income = vec![1.0; n];
    let kappa = m.nu / m.epsilon;
    let around = |i: usize, decay: f64, h: &[f64]| {
        (0..n).filter(|&s| m.own_in_spillovers || s != i).map(|s| (-decay * times[i][s]).exp() * h[s] / blocks[s].land).sum::<f64>()
    };
    const DAMPING: f64 = 0.3;
    for it in 1..=100_000 {
        let mut wage = vec![0.0; n];
        let mut commercial_price = vec![0.0; n];
        for &j in &works {
            let a = blocks[j].productivity * around(j, m.delta, &workers).powf(m.lambda);
            let density = workers[j] / blocks[j].commercial_floor;
            wage[j] = m.alpha * a * density.powf(m.alpha - 1.0);
            commercial_price[j] = (1.0 - m.alpha) * a * density.powf(m.alpha);
        }
        let mut floor_price = vec![0.0; n];
        let mut utility = vec![vec![f64::NEG_INFINITY; n]; n];
        for &i in &homes {
            floor_price[i] = (1.0 - m.beta) * income[i] * residents[i] / blocks[i].residential_floor;
            let amenity = blocks[i].amenity * around(i, m.rho, &residents).powf(m.eta);
            for &j in &works {
                utility[i][j] = m.epsilon * (amenity.ln() + wage[j].ln() - kappa * times[i][j] - (1.0 - m.beta) * floor_price[i].ln());
            }
        }
        let top = utility.iter().flatten().copied().fold(f64::NEG_INFINITY, f64::max);
        if !top.is_finite() {
            return Err("no block to live in and block to work in give a worker any utility".into());
        }
        let mut commutes: Vec<Vec<f64>> = utility.iter().map(|row| row.iter().map(|u| (u - top).exp()).collect()).collect();
        let total: f64 = commutes.iter().flatten().sum();
        commutes.iter_mut().flatten().for_each(|c| *c /= total);
        let mut change: f64 = 0.0;
        for i in 0..n {
            let lives: f64 = commutes[i].iter().sum();
            let works_here: f64 = commutes.iter().map(|row| row[i]).sum();
            if lives > 0.0 {
                let earns = commutes[i].iter().zip(&wage).map(|(c, w)| c * w).sum::<f64>() / lives;
                change = change.max((earns / income[i] - 1.0).abs());
                income[i] += DAMPING * (earns - income[i]);
            }
            change = change.max((lives - residents[i]).abs()).max((works_here - workers[i]).abs());
            residents[i] += DAMPING * (lives - residents[i]);
            workers[i] += DAMPING * (works_here - workers[i]);
        }
        if change < 1e-12 {
            let utility = (top + total.ln()) / m.epsilon;
            return Ok(Equilibrium { residents, workers, commutes, wage, floor_price, commercial_price, utility, iterations: it });
        }
    }
    Err("the city's workers did not settle in 100,000 iterations".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    const M: Arsw = Arsw {
        epsilon: 7.7143,
        nu: 0.0987 / 60.0,
        lambda: 0.0657,
        delta: 0.3594 / 60.0,
        eta: 0.1444,
        rho: 0.7376 / 60.0,
        alpha: 0.8,
        beta: 0.75,
        mu: 0.75,
        own_in_spillovers: true,
    };

    fn block(residential_floor: f64, commercial_floor: f64) -> Block {
        Block { residential_floor, commercial_floor, land: 1.0, productivity: 1.0, amenity: 1.0 }
    }

    /// Homes at 0, offices at 1, homes at 2, the homes `t0` and `t2` seconds from the offices
    /// and `t0 + t2` from each other.
    fn line(m: &Arsw, t0: f64, t2: f64, floor: [f64; 3], land: f64) -> Equilibrium {
        let mut blocks = [block(floor[0], 0.0), block(0.0, floor[1]), block(floor[2], 0.0)];
        blocks.iter_mut().for_each(|b| b.land = land);
        let times = vec![vec![0.0, t0, t0 + t2], vec![t0, 0.0, t2], vec![t0 + t2, t2, 0.0]];
        equilibrium(m, &blocks, &times).unwrap()
    }

    #[test]
    fn with_no_spillovers_residents_fall_off_in_travel_time_by_nu_over_one_plus_the_floor_term() {
        let m = Arsw { lambda: 0.0, eta: 0.0, ..M };
        let e = line(&m, 60.0, 300.0, [1.0, 1.0, 1.0], 1.0);
        let expect = (m.nu * 240.0 / (1.0 + (1.0 - m.beta) * m.epsilon)).exp();
        assert!((e.residents[0] / e.residents[2] - expect).abs() < 1e-9, "{}", e.residents[0] / e.residents[2]);
        assert!((e.floor_price[0] / e.floor_price[2] - expect).abs() < 1e-9);
        assert!((e.residents.iter().sum::<f64>() - 1.0).abs() < 1e-12);
        assert!((e.workers[1] - 1.0).abs() < 1e-12);
    }

    #[test]
    fn homes_alike_but_for_their_side_hold_alike() {
        let e = line(&M, 90.0, 90.0, [1.0, 1.0, 1.0], 1.0);
        assert!((e.residents[0] - 0.5).abs() < 1e-12);
        assert!((e.floor_price[0] / e.floor_price[2] - 1.0).abs() < 1e-12);
    }

    #[test]
    fn shares_and_price_ratios_do_not_depend_on_the_units_of_floor_or_land() {
        let a = line(&M, 60.0, 300.0, [1.0, 1.0, 2.0], 1.0);
        let b = line(&M, 60.0, 300.0, [7.0, 3.0, 14.0], 40.0);
        for i in 0..3 {
            assert!((a.residents[i] - b.residents[i]).abs() < 1e-9);
        }
        assert!((a.floor_price[0] / a.floor_price[2] - b.floor_price[0] / b.floor_price[2]).abs() < 1e-9);
        assert!((M.land_ratio(2f64.powf(0.25)) - 2.0).abs() < 1e-12);
    }

    #[test]
    fn land_earns_its_share_of_the_floor_s_rent_in_any_unit_of_floor_or_land() {
        let floor = [1.0, 1.0, 2.0];
        let e = line(&M, 60.0, 300.0, floor, 1.0);
        let blocks = [block(floor[0], 0.0), block(0.0, floor[1]), block(floor[2], 0.0)];
        let rent = e.land_rent(&M, &blocks);
        // Homes' floor earns the share of income spent on it; offices' the share of output.
        let income: f64 = (0..3).map(|j| e.commutes[0][j] * e.wage[j]).sum::<f64>() / e.residents[0];
        assert!((rent[0] - (1.0 - M.mu) * (1.0 - M.beta) * income * e.residents[0]).abs() < 1e-9);
        let output = e.wage[1] * e.workers[1] / M.alpha;
        assert!((rent[1] - (1.0 - M.mu) * (1.0 - M.alpha) * output).abs() < 1e-9);
        let b = line(&M, 60.0, 300.0, floor.map(|f| 7.0 * f), 40.0);
        let scaled: Vec<Block> = blocks
            .iter()
            .map(|x| Block { residential_floor: 7.0 * x.residential_floor, commercial_floor: 7.0 * x.commercial_floor, land: 40.0, ..*x })
            .collect();
        let again = b.land_rent(&M, &scaled);
        for i in 0..3 {
            assert!((rent[i] / rent[0] - again[i] / again[0]).abs() < 1e-9);
        }
    }

    #[test]
    fn workers_on_a_share_of_the_floor_move_utility_by_theta_and_prices_by_lambda_plus_alpha() {
        let s: f64 = 3.0;
        let a = line(&M, 60.0, 300.0, [1.0, 1.0, 2.0], 1.0);
        let b = line(&M, 60.0, 300.0, [1.0 / s, 1.0 / s, 2.0 / s], 1.0 / s);
        assert!((b.utility - a.utility - M.utility_in_workers() * s.ln()).abs() < 1e-9, "{} {}", a.utility, b.utility);
        for i in [0, 2] {
            assert!((b.floor_price[i] / a.floor_price[i] - s.powf(M.price_in_workers())).abs() < 1e-9);
        }
        assert!((b.commercial_price[1] / a.commercial_price[1] - s.powf(M.price_in_workers())).abs() < 1e-9);
        // Held at a's utility, b's city is three workers on a's floor; at b's, a's is a third of one.
        assert!((M.open(&b, a.utility).unwrap() - 1.0 / s).abs() < 1e-9);
        assert!((M.open(&a, b.utility).unwrap() - s).abs() < 1e-9);
        assert!(Arsw { eta: 1.0, ..M }.open(&a, 0.0).is_err());
    }

    #[test]
    fn a_city_with_nowhere_to_work_is_refused() {
        assert!(equilibrium(&M, &[block(1.0, 0.0)], &[vec![0.0]]).is_err());
    }

    #[test]
    fn leaving_a_block_s_own_density_out_moves_the_city_and_refuses_one_with_none_around_its_work() {
        let out = Arsw { own_in_spillovers: false, ..M };
        let mixed = [block(1.0, 1.0), block(1.0, 3.0)];
        let apart = [vec![0.0, 120.0], vec![120.0, 0.0]];
        let (with, without) = (equilibrium(&M, &mixed, &apart).unwrap(), equilibrium(&out, &mixed, &apart).unwrap());
        assert!(without.workers[1] < with.workers[1] - 1e-6, "{} against {}", without.workers[1], with.workers[1]);
        let one = [block(1.0, 0.0), block(0.0, 1.0)];
        let times = [vec![0.0, 60.0], vec![60.0, 0.0]];
        assert!(equilibrium(&M, &one, &times).is_ok());
        assert!(equilibrium(&out, &one, &times).is_err());
    }
}
