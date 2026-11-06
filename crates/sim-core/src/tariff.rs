//! A utility's charge to one account: a fixed charge each month and a rate that rises in blocks,
//! each block's rate applied only to the slice of a month's use within its bounds, so a bill
//! sums the slices. The rates are in one year's dollars, never converted, and the blocks in m³.

/// One block: the rate for use from `from` up to `to`, or beyond `from` if it is the last, in
/// m³ a month, at `rate` dollars a m³.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Block {
    pub from: f64,
    pub to: Option<f64>,
    pub rate: f64,
}

/// A fixed charge an account a month, in dollars, and the blocks a month's use is billed by.
#[derive(Debug, Clone, PartialEq)]
pub struct Tariff {
    pub fixed: f64,
    pub blocks: Vec<Block>,
}

impl Tariff {
    /// One account's bill for a month in which it uses `used` m³: the fixed charge and each
    /// block's rate times the slice of `used` within its bounds.
    pub fn monthly_bill(&self, used: f64) -> f64 {
        let slice = |b: &Block| (b.to.map_or(used, |t| used.min(t)) - b.from).max(0.0);
        self.fixed + self.blocks.iter().map(|b| b.rate * slice(b)).sum::<f64>()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tariff() -> Tariff {
        let block = |from, to, rate| Block { from, to, rate };
        Tariff { fixed: 10.0, blocks: vec![block(0.0, Some(5.0), 1.0), block(5.0, Some(10.0), 2.0), block(10.0, None, 4.0)] }
    }

    #[test]
    fn a_bill_sums_each_block_s_slice_of_the_month_s_use() {
        let t = tariff();
        assert_eq!(t.monthly_bill(0.0), 10.0);
        assert_eq!(t.monthly_bill(3.0), 13.0);
        assert_eq!(t.monthly_bill(7.0), 10.0 + 5.0 + 4.0);
        assert_eq!(t.monthly_bill(12.0), 10.0 + 5.0 + 10.0 + 8.0);
    }
}
