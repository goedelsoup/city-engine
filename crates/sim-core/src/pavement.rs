//! How axle loading wears a flexible pavement (macro): the AASHTO 1993 flexible design equation,
//! read both ways. Forward, it gives the 18-kip equivalent single axle loads (ESALs) a structure
//! carries before its serviceability falls by a given amount; backward, the fall that a given
//! number of ESALs brings.

/// The design equation's constants:
///
/// log10 W18 = Z_R·S0 + sn_coefficient·log10(SN + 1) + constant_term
///           + log10(ΔPSI / (psi_initial_ref − psi_terminal_ref))
///             / (denominator_constant + denominator_coefficient / (SN + 1)^denominator_exponent)
///           + mr_coefficient·log10(M_R) + mr_constant
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Aashto93 {
    pub sn_coefficient: f64,
    pub constant_term: f64,
    pub denominator_constant: f64,
    pub denominator_coefficient: f64,
    pub denominator_exponent: f64,
    pub mr_coefficient: f64,
    pub mr_constant: f64,
    pub psi_initial_ref: f64,
    pub psi_terminal_ref: f64,
}

/// A flexible pavement as the equation sees it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Structure {
    /// The structural number SN, dimensionless.
    pub sn: f64,
    /// The subgrade's resilient modulus M_R, psi, as the equation takes it.
    pub mr_psi: f64,
    /// The reliability term Z_R·S0: 0 for the mean, negative for a design that wears out later
    /// than most.
    pub reliability: f64,
}

impl Aashto93 {
    /// The serviceability-term denominator at `sn`.
    fn denominator(&self, sn: f64) -> f64 {
        self.denominator_constant + self.denominator_coefficient / (sn + 1.0).powf(self.denominator_exponent)
    }

    /// Every term but the serviceability term's, at `s`.
    fn rest(&self, s: &Structure) -> f64 {
        s.reliability
            + self.sn_coefficient * (s.sn + 1.0).log10()
            + self.constant_term
            + self.mr_coefficient * s.mr_psi.log10()
            + self.mr_constant
    }

    /// The ESALs `s` carries before its serviceability falls by `delta_psi`.
    pub fn esals(&self, s: &Structure, delta_psi: f64) -> f64 {
        let reference = self.psi_initial_ref - self.psi_terminal_ref;
        10f64.powf(self.rest(s) + (delta_psi / reference).log10() / self.denominator(s.sn))
    }

    /// The fall in serviceability that `esals` bring to `s`: the equation solved for ΔPSI. None
    /// bring none.
    pub fn delta_psi(&self, s: &Structure, esals: f64) -> f64 {
        if esals <= 0.0 {
            return 0.0;
        }
        let reference = self.psi_initial_ref - self.psi_terminal_ref;
        reference * 10f64.powf((esals.log10() - self.rest(s)) * self.denominator(s.sn))
    }

    /// The structural number that carries `esals` before its serviceability falls by
    /// `delta_psi`, on a subgrade of `mr_psi` at `reliability`: the equation solved for SN, by
    /// bisection between 0 and 20, the loads it carries rising with SN there. 0 if `s` at SN 0
    /// would already carry them.
    pub fn structural_number(&self, mr_psi: f64, reliability: f64, delta_psi: f64, esals: f64) -> f64 {
        let carries = |sn: f64| self.esals(&Structure { sn, mr_psi, reliability }, delta_psi);
        let (mut lo, mut hi) = (0.0, 20.0);
        if carries(lo) >= esals {
            return 0.0;
        }
        for _ in 0..100 {
            let mid = 0.5 * (lo + hi);
            if carries(mid) < esals {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        0.5 * (lo + hi)
    }
}

/// A street's pavement: a structure the equation wears, from its serviceability when new to the
/// serviceability at which it is worn out.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Pavement {
    pub equation: Aashto93,
    pub structure: Structure,
    pub initial: f64,
    pub terminal: f64,
}

impl Pavement {
    /// The ESALs the street carries from new to worn out.
    pub fn life_esals(&self) -> f64 {
        self.equation.esals(&self.structure, self.initial - self.terminal)
    }

    /// The street's serviceability once it has carried `esals`, never below 0.
    pub fn serviceability(&self, esals: f64) -> f64 {
        (self.initial - self.equation.delta_psi(&self.structure, esals)).max(0.0)
    }
}

/// How a street's pavement is designed for its traffic: the design ESALs are its ESALs a day
/// times 365, the design period in years and the growth factor, as the design-ESAL model
/// accumulates them, and its structural number the one the equation gives for them, on the
/// subgrade and reliability given, from `initial` serviceability to `terminal`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Design {
    pub equation: Aashto93,
    pub mr_psi: f64,
    pub reliability: f64,
    pub initial: f64,
    pub terminal: f64,
    pub years: f64,
    pub growth: f64,
}

impl Design {
    /// The ESALs a street carrying `a_day` is designed for.
    pub fn esals(&self, a_day: f64) -> f64 {
        a_day * 365.0 * self.years * self.growth
    }

    /// The pavement designed for a street carrying `a_day` ESALs a day.
    pub fn pavement(&self, a_day: f64) -> Pavement {
        let sn = self.equation.structural_number(self.mr_psi, self.reliability, self.initial - self.terminal, self.esals(a_day));
        Pavement {
            equation: self.equation,
            structure: Structure { sn, mr_psi: self.mr_psi, reliability: self.reliability },
            initial: self.initial,
            terminal: self.terminal,
        }
    }
}

/// What an improvement does to a street's pavement.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Treatment {
    Resurface,
    Reconstruct,
}

/// FHWA HERS's rule for improving a pavement, read on the serviceability the AASHTO equation
/// wears: at the start of a period, reconstruct a street below `reconstruction`; else resurface
/// one that would fall below `deficiency` by the period's end. Resurfacing adds `resurface_gain`
/// up to `resurfaced_max`; reconstruction sets it to `reconstructed`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Improvement {
    pub deficiency: f64,
    pub reconstruction: f64,
    pub resurface_gain: f64,
    pub resurfaced_max: f64,
    pub reconstructed: f64,
}

impl Improvement {
    /// What the rule does to a street at `start` at the start of a period that, left alone, it
    /// would end at `end`; none if it is left alone.
    pub fn treatment(&self, start: f64, end: f64) -> Option<Treatment> {
        if start < self.reconstruction {
            Some(Treatment::Reconstruct)
        } else if end < self.deficiency {
            Some(Treatment::Resurface)
        } else {
            None
        }
    }

    /// A street's serviceability once `t` is done to it at `psr`.
    pub fn after(&self, t: Treatment, psr: f64) -> f64 {
        match t {
            Treatment::Resurface => (psr + self.resurface_gain).min(self.resurfaced_max).max(psr),
            Treatment::Reconstruct => self.reconstructed,
        }
    }

    /// The improvements a street of `pavement` carrying `esals` a period gets over `periods`
    /// periods, each with the period it is done at the start of. An improvement leaves the
    /// structure as it was and restores only serviceability, from which the equation wears it
    /// again as from new.
    pub fn over(&self, pavement: &Pavement, esals: f64, periods: usize) -> Vec<(usize, Treatment)> {
        self.over_raising(pavement, esals, periods, 0.0)
    }

    /// [`over`](Self::over), with the structural number raised at each improvement to at least
    /// `sn_floor`, as HERS's Eq. 4.1 raises it to NEWSNC1 + NEWSNC2 · D_f for the thickness its
    /// Table 4-9 gives the street's forecast design-life ESALs: SN := max(SN, floor), so an
    /// improvement thickens a street built below the floor and leaves one built above it as it
    /// was. A floor of 0 raises nothing.
    pub fn over_raising(&self, pavement: &Pavement, esals: f64, periods: usize, sn_floor: f64) -> Vec<(usize, Treatment)> {
        let mut c = Condition::new(pavement);
        let mut done = Vec::new();
        for period in 0..periods {
            let start = c.serviceability();
            let mut end = c;
            end.carry(esals);
            if let Some(t) = self.treatment(start, end.serviceability()) {
                c.improve(self, t);
                c.pavement.structure.sn = c.pavement.structure.sn.max(sn_floor);
                done.push((period, t));
            }
            c.carry(esals);
        }
        done
    }
}

/// A street's pavement as it wears and is improved: its serviceability when last new or improved,
/// and the ESALs it has carried since.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Condition {
    pub pavement: Pavement,
    pub since: f64,
    pub esals: f64,
}

impl Condition {
    /// `pavement` new.
    pub fn new(pavement: &Pavement) -> Self {
        Condition { pavement: *pavement, since: pavement.initial, esals: 0.0 }
    }

    /// The street's serviceability now, never below 0.
    pub fn serviceability(&self) -> f64 {
        (self.since - self.pavement.equation.delta_psi(&self.pavement.structure, self.esals)).max(0.0)
    }

    pub fn carry(&mut self, esals: f64) {
        self.esals += esals;
    }

    /// Does `t` to the street by `rule`.
    pub fn improve(&mut self, rule: &Improvement, t: Treatment) {
        self.since = rule.after(t, self.serviceability());
        self.esals = 0.0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The constants civic-infrastructure's pack gives, from FHWA NHI-05-037.
    const EQ: Aashto93 = Aashto93 {
        sn_coefficient: 9.36,
        constant_term: -0.20,
        denominator_constant: 0.40,
        denominator_coefficient: 1094.0,
        denominator_exponent: 5.19,
        mr_coefficient: 2.32,
        mr_constant: -8.07,
        psi_initial_ref: 4.2,
        psi_terminal_ref: 1.5,
    };

    #[test]
    fn the_equation_gives_the_worked_example_s_loads_for_its_structural_number() {
        // The node's worked example: SN 4.61 at Z_R −1.282, S0 0.45, ΔPSI 1.7, M_R 7500 psi
        // carries 6.1 million ESALs.
        let s = Structure { sn: 4.61, mr_psi: 7500.0, reliability: -1.282 * 0.45 };
        let w18 = EQ.esals(&s, 1.7);
        assert!((w18 / 6.1e6 - 1.0).abs() < 0.01, "{w18}");
    }

    #[test]
    fn the_fall_in_serviceability_undoes_the_loads() {
        let s = Structure { sn: 3.0, mr_psi: 5000.0, reliability: 0.0 };
        for dp in [0.1, 0.5, 1.7, 2.7] {
            let back = EQ.delta_psi(&s, EQ.esals(&s, dp));
            assert!((back - dp).abs() < 1e-9, "{dp} {back}");
        }
        assert_eq!(EQ.delta_psi(&s, 0.0), 0.0);
        // Solved for SN, it gives back the structure that carries the loads.
        for sn in [1.0, 3.0, 4.61, 8.0] {
            let w18 = EQ.esals(&Structure { sn, ..s }, 1.7);
            assert!((EQ.structural_number(s.mr_psi, s.reliability, 1.7, w18) - sn).abs() < 1e-9, "{sn}");
        }
        // More loads, more wear; a stronger structure, less.
        assert!(EQ.delta_psi(&s, 2e5) > EQ.delta_psi(&s, 1e5));
        assert!(EQ.delta_psi(&Structure { sn: 4.0, ..s }, 1e5) < EQ.delta_psi(&s, 1e5));
    }

    #[test]
    fn a_street_is_worn_out_once_it_has_carried_its_life_s_loads() {
        let p = Pavement { equation: EQ, structure: Structure { sn: 4.61, mr_psi: 7500.0, reliability: 0.0 }, initial: 4.2, terminal: 2.5 };
        assert_eq!(p.serviceability(0.0), 4.2);
        assert!((p.serviceability(p.life_esals()) - 2.5).abs() < 1e-9);
        assert!(p.serviceability(p.life_esals() / 2.0) > 2.5);
    }

    #[test]
    fn a_street_designed_for_its_traffic_lasts_its_design_period_and_more_traffic_needs_more() {
        let d = Design { equation: EQ, mr_psi: 7500.0, reliability: 0.0, initial: 4.2, terminal: 2.5, years: 20.0, growth: 1.0 };
        let (light, busy) = (d.pavement(100.0), d.pavement(1000.0));
        assert!((light.life_esals() / (100.0 * 365.0 * 20.0) - 1.0).abs() < 1e-9);
        assert!(busy.structure.sn > light.structure.sn);
        assert_eq!(Design { growth: 2.0, ..d }.esals(100.0), 2.0 * d.esals(100.0));
    }

    /// HERS's urban collector levels and high-type flexible gains, as civic-infrastructure's
    /// pack gives them.
    const HERS: Improvement =
        Improvement { deficiency: 2.4, reconstruction: 1.5, resurface_gain: 1.8, resurfaced_max: 4.3, reconstructed: 4.6 };

    #[test]
    fn the_rule_reconstructs_below_its_level_and_resurfaces_what_would_fall_below_its_deficiency() {
        assert_eq!(HERS.treatment(1.4, 1.2), Some(Treatment::Reconstruct));
        assert_eq!(HERS.treatment(2.6, 2.3), Some(Treatment::Resurface));
        assert_eq!(HERS.treatment(3.0, 2.5), None);
        assert_eq!(HERS.after(Treatment::Resurface, 2.4), 4.2);
        assert_eq!(HERS.after(Treatment::Resurface, 3.0), 4.3);
        assert_eq!(HERS.after(Treatment::Reconstruct, 2.0), 4.6);
    }

    #[test]
    fn a_street_designed_for_its_traffic_is_resurfaced_near_its_design_period_and_again_after() {
        let d = Design { equation: EQ, mr_psi: 7500.0, reliability: 0.0, initial: 4.2, terminal: 2.5, years: 20.0, growth: 1.0 };
        let p = d.pavement(500.0);
        let done = HERS.over(&p, 500.0 * 365.0, 60);
        // It reaches 2.5 at 20 years and 2.4 a little later, so it is first resurfaced in its
        // twentieth year or just after, never reconstructed, and resurfaced again later.
        assert!(matches!(done.first(), Some(&(y, Treatment::Resurface)) if (19..=22).contains(&y)), "{done:?}");
        assert!(done.len() >= 2 && done.iter().all(|&(_, t)| t == Treatment::Resurface), "{done:?}");
        // A street carrying nothing is never touched.
        assert!(HERS.over(&p, 0.0, 60).is_empty());
    }

    #[test]
    fn raised_to_a_floor_above_its_design_at_its_first_improvement_a_street_is_not_improved_again_for_decades() {
        let d = Design { equation: EQ, mr_psi: 7500.0, reliability: 0.0, initial: 4.2, terminal: 2.5, years: 20.0, growth: 1.0 };
        let p = d.pavement(500.0);
        let plain = HERS.over(&p, 500.0 * 365.0, 60);
        let raised = HERS.over_raising(&p, 500.0 * 365.0, 60, 4.5);
        // The first improvement comes when it did, and thickens the street: none follows in 60 years.
        assert_eq!(raised.first(), plain.first());
        assert_eq!(raised.len(), 1, "{raised:?}");
        assert!(plain.len() > 1, "{plain:?}");
        // A floor below the structure leaves the schedule as it was.
        assert_eq!(HERS.over_raising(&p, 500.0 * 365.0, 60, p.structure.sn - 1.0), plain);
    }
}
