//! The residual land value pro forma (macro tier). What land is worth to a developer is the
//! residual: what the finished floor sells for, its gross development value, less construction
//! cost, professional fees and the developer's profit, each outflow and inflow discounted to the
//! date the land is bought. Development proceeds where the residual exceeds what the land is
//! worth in its present use, with a premium its owner asks to sell.
//!
//! The engine's closure: the quantitative city prices floor only against the city's mean, so a
//! unit of new floor sells for k·p times its construction cost, p its price against the mean and
//! k the mean's value over cost. Building costs and fees are paid at once at the share of the
//! build period at which its mean construction dollar falls, the cost timing, and the floor sold,
//! less profit, at its end, discounted continuously at the finance rate. The residual is reported
//! per unit of floor as a share of its construction cost, and nothing here weighs it against the
//! land's present use. A levy the city charges on building is a share of construction cost paid
//! with it, as the fees are.
//!
//! How much floor is built where it pays is the pace: a block's floor grows by a log share of the
//! log of its price over break-even, the elasticity, so it adds nothing at break-even and less the
//! nearer its price comes to it.

/// The pro forma's parameters, the finance rate per second and the build period in seconds.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ProForma {
    /// The mean floor's value over the cost of building it, k.
    pub value_over_cost: f64,
    /// The developer's profit, a share of gross development value.
    pub profit: f64,
    /// Professional fees, a share of construction cost.
    pub fees: f64,
    /// A charge the city levies on building, a share of construction cost paid with it.
    pub levy: f64,
    /// The rate outflows and inflows are discounted at, per second.
    pub finance_rate: f64,
    /// From buying the land to selling the floor, s.
    pub build_period: f64,
    /// The share of the build period elapsed at the mean construction dollar; an even spread is
    /// one half.
    pub cost_timing: f64,
}

impl ProForma {
    /// The residual a unit of new floor at `price` times the mean leaves for land, as a share of
    /// what building it costs; negative where the floor does not pay for its building.
    pub fn residual(&self, price: f64) -> f64 {
        let (sale, build) = self.discounts();
        self.value_over_cost * price * (1.0 - self.profit) * sale - self.outlay() * build
    }

    /// The price against the mean at which new floor leaves nothing for land.
    pub fn break_even(&self) -> f64 {
        let (sale, build) = self.discounts();
        self.outlay() * build / (self.value_over_cost * (1.0 - self.profit) * sale)
    }

    /// The share floor grows by at `price` times the mean, its log the `elasticity` times the log
    /// of the price over break-even; none where new floor does not pay.
    pub fn growth(&self, price: f64, elasticity: f64) -> f64 {
        let over = price / self.break_even();
        if over > 1.0 {
            over.powf(elasticity) - 1.0
        } else {
            0.0
        }
    }

    /// What building a unit of floor costs whose mean sells for `value`, in `value`'s units.
    pub fn cost(&self, value: f64) -> f64 {
        value / self.value_over_cost
    }

    /// What building costs with fees and the levy, as a share of construction cost.
    fn outlay(&self) -> f64 {
        1.0 + self.fees + self.levy
    }

    /// The discount on the sale, at the build period's end, and on the building, at its cost
    /// timing.
    fn discounts(&self) -> (f64, f64) {
        let rt = self.finance_rate * self.build_period;
        ((-rt).exp(), (-rt * self.cost_timing).exp())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const YEAR: f64 = 365.25 * 86400.0;

    fn pro_forma() -> ProForma {
        ProForma {
            value_over_cost: 1.3,
            profit: 0.2,
            fees: 0.1,
            levy: 0.0,
            finance_rate: 0.06 / YEAR,
            build_period: 2.0 * YEAR,
            cost_timing: 0.5,
        }
    }

    #[test]
    fn with_no_finance_the_residual_is_value_after_profit_less_cost_and_fees() {
        let p = ProForma { finance_rate: 0.0, ..pro_forma() };
        assert!((p.residual(1.0) - (1.3 * 0.8 - 1.1)).abs() < 1e-12);
        assert!((p.break_even() - 1.1 / 1.04).abs() < 1e-12);
    }

    #[test]
    fn the_residual_rises_with_price_through_nothing_at_break_even_and_finance_raises_it() {
        let p = pro_forma();
        assert!(p.residual(p.break_even()).abs() < 1e-12);
        assert!(p.residual(0.9 * p.break_even()) < 0.0 && p.residual(1.1 * p.break_even()) > 0.0);
        // The sale waits the whole period and the building half of it, so finance costs the sale
        // more than it saves on the building.
        assert!(p.break_even() > ProForma { finance_rate: 0.0, ..p }.break_even());
        let longer = ProForma { build_period: 4.0 * YEAR, ..p };
        assert!(longer.break_even() > p.break_even());
        // Building paid earlier bears finance longer.
        assert!(ProForma { cost_timing: 0.4, ..p }.break_even() > p.break_even());
    }

    #[test]
    fn floor_grows_by_its_price_over_break_even_to_the_elasticity() {
        let p = pro_forma();
        let be = p.break_even();
        assert_eq!((p.growth(be, 0.042), p.growth(0.9 * be, 0.042)), (0.0, 0.0));
        assert!((p.growth(1.25 * be, 0.042) - (1.25f64.powf(0.042) - 1.0)).abs() < 1e-15);
        assert!(p.growth(1.5 * be, 0.042) > p.growth(1.25 * be, 0.042));
    }

    #[test]
    fn a_levy_is_paid_as_the_fees_are() {
        let p = ProForma { finance_rate: 0.0, levy: 0.1, ..pro_forma() };
        assert!((p.residual(1.0) - (1.3 * 0.8 - 1.2)).abs() < 1e-12);
        assert!(p.break_even() > pro_forma().break_even());
        assert!((ProForma { fees: 0.2, levy: 0.0, ..p }.residual(1.1) - p.residual(1.1)).abs() < 1e-12);
        assert!((p.cost(130.0) - 100.0).abs() < 1e-12);
    }
}
