---
pin: adfc721cc76a2eb4b85566d856f6a56468095822
status: open
---
# Prompt for urban-land-markets: what the engine still runs on its own defaults

**For:** a session working in urban-land-markets. Its maintainer carries this over;
city-engine never writes to a corpus.
**Read against:** urban-land-markets' pack at `adfc721`, the engine's pin, which matches the
corpus's computed pack today. Its main is at `1abe43a`.
**Status:** gathers what is still open, refreshed at city-engine `ab90a5b2`. Answered items are
dropped, and the earlier prompts hold their history.

---

This prompt gathers what the engine still needs from urban-land-markets. Each item names the
gameplay default in `gameplay-defaults.toml` that stands in for an answer. Nothing here is a
claim about land markets.

## The pro forma

The game develops a block when the residual land value pro forma turns positive. From
`c7decf31` it reads the GLA toolkit's profit and fees, 20% and 12%, and takes points in the
pack's bands for the finance rate, 8.09 %/yr, the build period, 21.7 mo, and the cost timing,
0.40 (`pro-forma-profit-and-fees`, `pro-forma-finance-rate`, `pro-forma-build-period`,
`pro-forma-cost-timing`).

1. Each band comes without a central value, and the engine picks the end nearest a large
   apartment building. Would the corpus say where in each band an apartment building's
   finance and build period fall? The build period runs from permit to completion, and the
   time to win permission and to let holds apart; would the corpus give either?
2. The cost timing is the US house-building pattern, measured from start to completion, and
   the corpus holds the timing for apartment buildings open. The engine applies the house's
   share to the whole period from permit. Would the corpus hold an apartment building's
   timing, and say how it reads against a period from permit?
3. From `adfc721` the pack names an existing-use value, 0.88 to 0.96, and widens the
   landowner's premium to 10 to 25%. The engine has not taken them yet: the game's blocks carry
   no existing-use value, and the round still weighs the residual against none and no premium.
   That deferral is the engine's own; nothing is asked here until the engine reads them.

## How fast a block grows

4. From `c7decf31` a round of development is a year, and a paying block grows at its price
   over break-even raised to a tenth of Baum-Snow and Han's floor supply elasticity, 0.42 over
   2000 to 2010 (`development-round-years`, `floor-supply-years`). The decade is read from the
   parameter node, as the pack carries no field for the span an elasticity is measured over.
   Would the pack export that span? The node holds the transfer from a tract to a block an
   inference; would the corpus say anything of a block's response?

## The quantitative city

5. Whether the counterfactuals put a block's own density back in its spillover sums is held
   open. The engine leaves it out, as estimated (`arsw-own-block-spillover`), and offers `in`
   for a trial. Whether the Berlin estimates hold in other cities is held open too.
6. Its travel time is Berlin's fastest public transport and walking connection weighted with
   car times by mode share; the model node says what a city without transit may use in its
   place is not something the paper addresses. The engine uses the drive weighted by mode
   share (`arsw-travel-time`). Would the corpus say what an engine without transit may stand
   in?
7. From `adfc721` the pack gives regional growth as Dallas–Fort Worth's payroll jobs, 0.84 to
   1.1 %/yr; the engine takes 0.97 a year (`regional-growth`). The model lets population move
   freely at a reservation utility, which the engine's development does not take, as the open
   city's development never stops. Would the corpus say how a city's draw on the wider economy
   is bounded?

## Values for the tax roll

8. From `adfc721` the pack gives Tarrant's 2025 appraised values a square foot of gross floor
   for Fort Worth's offices, shops and apartments, and Dallas–Fort Worth's office and retail
   sale prices. From city-engine `a13a163d` the game taxes floor for work on the low-rise
   office and retail lines (`office-floor-value`, `retail-floor-value`); which office class,
   and the roll over the metro's trade prices, are the engine's selections, and nothing is
   asked of the corpus for them.
9. The apartment line is a value a square foot, and the tax roll wants one a dwelling; the
   engine keeps Fort Worth's average single-family net taxable value (`property-tax-base`),
   233,538 USD2024 a dwelling. What a gross area a flat would mean, measured at city-engine
   `ab90a5b2` (`cargo run --release -p game --example apartment-tax-probe`, evidence about the
   engine): at 144.32 USD2025 a square foot, 1,553.45 a square metre, a flat is worth today's
   base carried to 2025 dollars by the engine's CPI-U, 239,683, only at 154.3 m² (1,661 ft²)
   of gross floor; at the node's 1,000 ft² it is worth 144,320 and pays 970.55 a year against
   1,611.87 carried, and at its 1,270 ft² 183,287 and 1,232.60, so the founded city's 1,560
   flats would pay 1,514.1 or 1,922.9 thousand 2025 dollars a year against 2,514.5 carried.
   The engine applies none of this until a gross area a flat is settled or chosen. The node
   holds "Fort Worth's gross area per unit is [open]." Would the corpus give the gross floor
   area of a Fort Worth flat, from the roll's gross building area over its units or another
   source, or a flat's taxable value a unit?
10. From `c7decf31` the levy is charged on Fort Worth's 2025 permit valuation for a dwelling in
    buildings of five or more units, 166349 USD2025 (`levy-dwelling-cost`). The corpus holds
    open how far a permit valuation falls short of full cost. Would it say?

The engine would take any value into the pack as the corpus's. It would turn the matching
default into a selection, or retire it, and fit nothing to its own runs.

## Since the pin

Nothing on urban-land-markets' main since `adfc721` speaks to an item. The commits after it are
operational: `a563c31` recomputes the engine pack at `adfc721`, and `e142e66`, `f2a5b10` and
`1abe43a` refresh REGEN blocks, merge the phase that built it and refresh `PRACTICE.md`. Main's
computed pack is byte for byte the engine's copy. At the pin the pack answered seven items of the
last refresh: the finance rate and build period, as bands; how fast a block adds floor, as the
floor supply elasticity; the GLA's points for the profit and fees; a cost profile, as the cost
timing; the quantitative city's own-block time, Berlin's 0.916 min; regional growth; and a cost
of building for Fort Worth, its permit valuations. The defaults `development-step`,
`levy-dwelling-value`, `arsw-own-block-time`, `pro-forma-developer-profit` and
`pro-forma-professional-fees` are retired, the last two into `pro-forma-profit-and-fees`.
