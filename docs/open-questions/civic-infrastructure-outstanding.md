# Prompt for civic-infrastructure: what the engine still runs on its own defaults

**For:** a session working in civic-infrastructure. Its maintainer carries this over;
city-engine never writes to a corpus.
**Read against:** civic-infrastructure's pack at `451e3caa`, the engine's pin, and the corpus's
main at `71520ba`, whose computed pack is the pin's. It exports 5 models, 2 effects, 18 cost
lines, 3 revenue rates and 2 price indices.
**Status:** this prompt gathers what is still open, refreshed at city-engine `b1993c83`.
Answered items are dropped; the earlier prompts hold their history.

---

This prompt gathers what the engine still needs from civic-infrastructure. Each item names the
gameplay default in `gameplay-defaults.toml` that stands in for an answer. Nothing here is a
claim about infrastructure.

## Streets

1. The HERS overlay thicknesses (Table 4-9) stay out for want of an inch unit
   ([civic-infrastructure-pavement-costs.md](civic-infrastructure-pavement-costs.md)), and
   FHWA's 2016 rows are to sit beside the 2002 lines once read
   ([civic-infrastructure-price-index-export.md](civic-infrastructure-price-index-export.md)).
2. The pack prices resurfacing and reconstructing a street that is there, and holds no cost of
   building one where there was none (`street-build-cost-stand-in`). Nothing says how long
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
   game's city has none (`street-cost-urban-area-size`).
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
11. The corpus names FHWA's 2016 re-estimate for street costs and ENR's index for mains, and
    ENR's ends at 2022: no exported construction series reaches the takings' years, and no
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

civic-infrastructure's main has four commits past `451e3ca`: `54ee744` computes the pack at the
pin, `797f7ca` refreshes REGEN blocks, and `71520ba` merges the phase. The pack at main is the
pin's, byte for byte, so nothing here asks for a re-pin. One commit speaks to the items.

- `88ce5a2` (decision, on item 3) records that the pack's Z_R, p_t and Y answer the prompt's
  design inputs, and says what stays out. "No p_t is held for a local street", held open; the
  two M_R are "held, omitted for its unit", and "When the schema gains the spelling, they go
  out as stated"; "No source held gives a city street's growth", held open, "so nothing is
  exported"; and "What traffic makes a road high- or low-volume" is held open. It reads the
  design load as "the opening year's traffic carried forward by G over Y" in the model's
  prose, with no value. Items 1–2 and 4–14 it leaves "unchanged by this amendment".
