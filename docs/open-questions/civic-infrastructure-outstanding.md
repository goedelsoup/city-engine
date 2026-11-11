# Prompt for civic-infrastructure: what the engine still runs on its own defaults

**For:** a session working in civic-infrastructure. Its maintainer carries this over;
city-engine never writes to a corpus.
**Read against:** civic-infrastructure's pack at `e80554f`, the engine's pin, and the corpus's
main at `f680bfe`, whose computed pack is the pin's. It exports 5 models, 2 effects, 44 cost
lines, 3 revenue rates and 2 price indices.
**Status:** this prompt gathers what is still open, refreshed at city-engine `ff669afd`.
Answered items are dropped; the earlier prompts hold their history.

---

This prompt gathers what the engine still needs from civic-infrastructure. Each item names the
gameplay default in `gameplay-defaults.toml` that stands in for an answer. Nothing here is a
claim about infrastructure.

## Streets

1. The HERS overlay thicknesses (Table 4-9) stay out for want of an inch unit
   ([civic-infrastructure-pavement-costs.md](civic-infrastructure-pavement-costs.md)).
   FHWA's 2016 rows now sit beside the 2002 lines.
2. The pack prices resurfacing, reconstructing, adding a lane to and re-aligning a street that
   is there, and FHWA's 2016 lines a new alignment, each scoped as not the cost of a road where
   none was; it holds no cost of building one where there was none
   (`street-build-cost-stand-in`). Nothing says how long
   building takes (`street-construction-days`).
3. The design-ESAL model holds no growth factor for a city street, and nothing says when a
   street is designed again, or whether it is rebuilt thicker as the land beside it grows
   (`pavement-design-growth-factor`, `pavement-design-load`). Nothing gives a city's subgrade:
   the two seasonally adjusted moduli held are FHWA's baseline soils, and they leave the pack
   for want of a psi unit (`pavement-subgrade-resilient-modulus-psi`). No terminal
   serviceability is held below a major highway's 2.5, which the engine takes for every street
   (`pavement-terminal-serviceability`).
4. HERS exports levels by functional class, and nothing places a street in one: no volume or
   share of mileage, and nothing says what traffic makes a road high- or low-volume
   (`pavement-hers-functional-class`, `pavement-arterial-class`, `pavement-arterial-share`).
   HERS decides at the start of a funding period and gives none
   (`pavement-improvement-period-years`). HERS-ST's costs are by urban area size, and the
   game's city has none (`street-cost-urban-area-size`); the 2016 lines add major urbanized,
   whose bounds the corpus holds open.
5. The 35 truck factors come in seven sets and the corpus prefers none
   (`pavement-esal-heavy-factor`). The empty truck's factor and the AASHTO load-equivalency
   equation are held open.

## Water

6. Shamir and Howard's growth coefficient a is an observed range, 0.05 to 0.15 a year, with no
   distribution and no value by material, diameter or soil. The break rate at the reference
   year, N(t0), is held open and leaves the pack
   ([civic-infrastructure-transformer-loading.md](civic-infrastructure-transformer-loading.md)),
   and no replacement rule is exported (`water-main-initial-break-rate`,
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
11. The corpus names FHWA's 2016 re-estimate for street costs, now exported with no line carried
    between 2002 and 2016 dollars, and ENR's index for mains, and ENR's ends at 2022: no exported construction series reaches the takings' years, and no
    source read settles an index for the water rates or the property tax
    (`ledger-price-index`). The engine carries every line by CPI-U to 2025.

## Transformers

12. The pack exports no load on a transformer. DOE's assumed peak loading is held and not
    exported, a representative peak loading is held open, no daily load shape is held, and an
    hourly ambient series and aging to failure are held open (`transformer-load-per-unit`,
    [civic-infrastructure-transformer-loading.md](civic-infrastructure-transformer-loading.md)).
13. Nothing says how a block's homes or floor load a transformer: no demand per dwelling or per
    square metre, no count of what one unit serves, no sizing rule (`transformer-load-share`).
14. The loss ratio R is an observed range, 2.67 to 3.57, with no distribution and no value by
    rating (`transformer-loss-ratio-draw`).

The engine would take any value into the pack as the corpus's. It would turn the matching
default into a selection, or retire it, and fit nothing to its own runs.

## Since the pin

The engine re-pinned at `ff669afd` to `e80554f`. Two phases on civic-infrastructure's main
answer parts of items 1, 2 and 11, and change no line the engine reads.

- street-build-cost (`7cf4219`) exports HERS-ST 2002's added-lane and re-alignment costs, each
  scoped "not the cost of a road where none was", and names neither for the engine: "the pack
  gives candidates, and the selection, if the engine makes one, is a gameplay default". The
  days a build takes are still unheld (item 2).
- hers-2016-costs (`e80554f`) exports FHWA's 2016 re-estimate for five urban classes by four
  works, "Beside the 2002 lines, not in place of them", with no line converted between years
  (items 1 and 11). The overlay thicknesses still wait on an inch unit (item 1).

The engine still prices streets from the 2002 lines at reconstruction; its gaps now name the
new lines.
