---
pin: 5848c0095049b131bebf06236db0e8ca70520662
status: answered
answered_at: 5848c0095049b131bebf06236db0e8ca70520662
---
# Prompt for urban-land-markets: what the engine still runs on its own defaults

**For:** a session working in urban-land-markets. Its maintainer carries this over;
city-engine never writes to a corpus.
**Read against:** urban-land-markets' pack at `eb5da7a`, the engine's pin, which matches the
corpus's computed pack today. Its main is at `ccd4949`.
**Status:** answered at urban-land-markets `5848c009`, re-pinned in city-engine's repin-asks-answers Extraction (`0bed7112`). Approval (3.7–8.4 months) and lease-up (about 3 months to half let, 12 to nine-tenths) join the pack with no single value; set contexts now say that driving times may stand for the ARSW's tau, that the counterfactuals keep a block's own time, the city's bound and the elasticity's span. Open: an apartment building's finance rate (nearest in kind the 7.28% speculative loan) and cost timing, a block's pace, and a permit valuation's shortfall, which is not in the public record; which way an engine follows on the own block is the engine's choice, out of the corpus's scope.

**Status before this pin:** gathers what is still open, refreshed at city-engine `46a043e0`. Answered items are
dropped, and the earlier prompts hold their history.

**Re-read** at urban-land-markets `ccd4949`, its main, in city-engine's asks-refresh Assessment:
since `eb5da7a7` the corpus has a compute and a phase merge and no node moved, and every item
stands, but three read the corpus short at the pin. Item 1's second half is answered in part in
prose: the build-period node holds approval at 3.7, 5.0 and 8.4 months at verified and lease-up at
49% let within three months and 90% within twelve at inference, and a large apartment building's
approval and either stage in Dallas–Fort Worth open; the finance band's ends are labelled by loan
type. Item 5: the model node holds at verified that the counterfactuals put the own block back, and
what is open is which an engine follows. Item 6 is answered in prose at inference: a city without
transit may use driving times by the fastest route, with traffic; it is not exported. The answered
[arsw-export](arsw-export.md) and [pro-forma-export](pro-forma-export.md) leave their open points
here.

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
9. From `c7decf31` the levy is charged on Fort Worth's 2025 permit valuation for a dwelling in
   buildings of five or more units, 166349 USD2025 (`levy-dwelling-cost`). The corpus holds
   open how far a permit valuation falls short of full cost. Would it say?

The engine would take any value into the pack as the corpus's. It would turn the matching
default into a selection, or retire it, and fit nothing to its own runs.

## Since the pin

At `eb5da7a` the pack answered the last refresh's ninth item, a flat's value for the tax roll:
`finding/tad-acs-2025-fort-worth-apartment-value-per-flat.yml` divides the roll's apartment
classes by ACS 2025's flats in buildings of five or more, about 1,180 gross square feet and
160,016 USD2025 a flat, at inference, and exports the value a dwelling. The engine reads it at
city-engine `46a043e0` in its apartment tax probe and applies it to nothing yet; whether to tax
a flat on it in place of the single-family base (`property-tax-base`) is the engine's selection,
and nothing more is asked of the corpus for it. The commits after `eb5da7a` on main are
`b3f880f`, which recomputes the engine pack there, and `ccd4949`, the merge of the phase that
built it. Main's computed pack is byte for byte the engine's copy. The item on the permit
valuation is renumbered 9.
