# Prompt for civic-infrastructure: what the engine still runs on its own defaults

**For:** a session working in civic-infrastructure. Its maintainer carries this over;
city-engine never writes to a corpus.
**Read against:** civic-infrastructure's pack at `198ab99`, the engine's pin, which matches the
corpus's computed pack today. It exports 5 models, 2 effects, 18 cost lines, 3 revenue rates
and 2 price indices.
**Status:** answered in part, read at civic-infrastructure `451e3ca`, re-pinned at `6864e01`.
The pack gives a flexible pavement's 15-year initial service life and AASHTO's analysis periods,
Z_R at 50 percent and by urban class, and a major highway's terminal serviceability 2.5, so
`pavement-design-period-years`, `pavement-reliability-z-r` and
`pavement-terminal-serviceability` become selections of them (item 3, in part). The design
period falls from 20 years to 15, and streets are resurfaced sooner. That a major highway's
serviceability serves every street, and the mean Z_R where the pack puts a collector's design Z_R
below it, are the engine's choices. The growth factor, the design load rule and the subgrade
modulus stand, as do the other items.

---

This prompt gathers what the engine still needs from civic-infrastructure. Each item names the
gameplay default in `gameplay-defaults.toml` that stands in for an answer. Earlier prompts are
answered, or answered in part; the parts still out are folded in here. Nothing here is a claim
about infrastructure.

## Streets

1. The HERS overlay thicknesses (Table 4-9) stay out for want of an inch unit
   ([civic-infrastructure-pavement-costs.md](civic-infrastructure-pavement-costs.md)), and
   FHWA's 2016 rows are to sit beside the 2002 lines once read
   ([civic-infrastructure-price-index-export.md](civic-infrastructure-price-index-export.md)).
2. The pack prices resurfacing and reconstructing a street that is there, and holds no cost of
   building one where there was none (`street-build-cost-stand-in`). Nothing says how long
   building takes (`street-construction-days`).
3. The design-ESAL model exports no design period, growth factor or rule for which year's
   traffic a street is designed for (`pavement-design-period-years`,
   `pavement-design-growth-factor`, `pavement-design-load`). Nothing gives a city street's
   subgrade resilient modulus, a reliability Z_R for following wear rather than designing, or
   the serviceability at which a street is worn out (`pavement-subgrade-resilient-modulus-psi`,
   `pavement-reliability-z-r`, `pavement-terminal-serviceability`).
4. HERS exports levels by functional class, and nothing places a street in one: no volume or
   share of mileage (`pavement-hers-functional-class`, `pavement-arterial-class`,
   `pavement-arterial-share`). HERS decides at the start of a funding period and gives none
   (`pavement-improvement-period-years`). HERS-ST's costs are by urban area size, and the game's
   city has none (`street-cost-urban-area-size`).
5. The 35 truck factors come in seven sets and the corpus prefers none
   (`pavement-esal-heavy-factor`). The empty truck's factor and the AASHTO load-equivalency
   equation stay open.

## Water

6. Shamir and Howard's growth coefficient a is an observed range, 0.05 to 0.15 a year, with no
   distribution and no value by material, diameter or soil. No break rate at the reference year
   and no replacement rule are exported (`water-main-initial-break-rate`,
   `water-main-break-coefficient-draw`, `water-main-replacement-break-rate`). Nothing gives a
   main's age or laying year (`water-main-age-at-founding`).
7. Nine main costs are exported and none is named for a city's use
   (`water-main-replacement-cost`). Fort Worth's is by diameter band, and the game's mains have
   none (`water-main-replacement-cost-key`).
8. Water use by dwelling type is held open. The billed residential average, 10.09 CCF a month,
   leaves the pack only in a scope (`water-use-per-account`). Nothing says how many accounts a
   dwelling has, or what meter it has (`water-accounts-per-dwelling`, `water-meter-size`).

## The budget

9. The streets' share of the property tax levy and a state fuel-tax distribution stay open
   ([civic-infrastructure-revenue.md](civic-infrastructure-revenue.md)).
10. No rate at which a city borrows and no limit on what it may owe are held. The property tax
    line notes a debt service share of Fort Worth's rate and no interest rate
    (`ledger-borrowing-rate`, `ledger-debt-limit-years`).
11. Which index carries which line is left to the engine (`ledger-price-index`). The engine
    carries every line by CPI-U to 2025.

## Transformers

12. The oil time constant is exported as a range from `d43dee8`. DOE's peak loading is held and
    not exported, no daily load shape is held, and an hourly ambient series, aging to failure
    and N(t0) stay open (`transformer-load-per-unit`,
    [civic-infrastructure-transformer-loading.md](civic-infrastructure-transformer-loading.md)).
13. Nothing says how a block's homes or floor load a transformer: no demand per dwelling or per
    square metre, no count of what one unit serves, no sizing rule (`transformer-load-share`).
14. The loss ratio R is an observed range, 2.67 to 3.57, with no distribution and no value by
    rating (`transformer-loss-ratio-draw`).

The engine would take any value into the pack as the corpus's. It would turn the matching
default into a selection, or retire it, and fit nothing to its own runs.
