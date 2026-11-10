# Prompt for urban-land-markets: what the engine still runs on its own defaults

**For:** a session working in urban-land-markets. Its maintainer carries this over;
city-engine never writes to a corpus.
**Read against:** urban-land-markets' pack at `20294f3`, the engine's pin, which matches the
corpus's computed pack today. Its main is at `d913d74`.
**Status:** answered in part, read at urban-land-markets `6fd9d82`, re-pinned at `93a6e37`.
The pack's values are unchanged; its nodes now answer beside four items. The pro forma node gives
NAHB's AD&C rates for builders' debt, 7.0 to 8.1% plus about a point, and the Census's
construction times, 7.4 and 19.1 months, and infers the 6% rate low and the two-year period long
(item 2, in part); it gives the VOA's existing-use values for English land and holds the
landowner's premium open (item 3, in part). The model node holds the pooled set to be the
authors' own (item 8) and the own block left out of the estimated sums, with whether the
counterfactuals put it back held open (item 7, in part). The engine keeps every default's value,
and each entry says why; from city-engine `9ab9807` it leaves the own block out of the spillover
sums (`arsw-own-block-spillover`). The other items stand.

---

This prompt gathers what the engine still needs from urban-land-markets. Each item names the
gameplay default in `gameplay-defaults.toml` that stands in for an answer. Earlier prompts are
answered, or answered in part; the parts still out are folded in here. Nothing here is a claim
about land markets.

## The pro forma

The game develops a block when the residual land value pro forma turns positive, and every
input the corpus holds open is a default.

1. Gross development value and construction cost: the pack exports NAHB's 2024 sale price with
   its lot and NAHB's cost, one sample's pair that gives 1.55. The corpus holds the standing of
   both open, and whether Census's lot value and floor area are measured as NAHB's are. The
   engine keeps a value over cost of 1.3 for the city's mean (`pro-forma-value-over-cost`).
   Would the corpus hold a value over cost as a parameter, with its scope?
2. The finance rate and the build period are held open with no source
   (`pro-forma-finance-rate`, `pro-forma-build-period`).
3. Existing-use value is held open, so the round weighs the residual against none, and against
   no landowner's premium either (`development-step`).
4. How fast a block adds floor when its residual turns positive is held open
   (`development-step`). The pro forma says whether development goes ahead, not how much.
5. The developer's profit, 15 to 20% of GDV, and professional fees, 8 to 20% of cost, are bands
   with no central value and nothing saying values inside them are equally likely
   (`pro-forma-developer-profit`, `pro-forma-professional-fees`). Does guidance name a
   central value?
6. Any cost profile other than an even spread by month is held open.

## The quantitative city

7. Whether the counterfactuals put a block's own density back in its spillover sums is held
   open. The engine leaves it out, as estimated (`arsw-own-block-spillover`), and offers `in`
   for a trial; a commute within a block takes no time (`arsw-own-block-time`). Whether the
   Berlin estimates hold in other cities is held open too.
8. The pack names none of its three sets, division, reunification and pooled (`arsw-set`). The
   engine reads the pooled set.
9. Its travel time is Berlin's fastest public transport and walking connection weighted with
   car times by mode share. The engine uses the drive weighted by mode share
   (`arsw-travel-time`). Would the corpus say what an engine without transit may stand in?
10. The model lets population move freely at a reservation utility. No corpus says how many
    workers a city gains, so the engine's development does not take it (`regional-growth`).
11. For Ciccone and Hall, the pack exports γ and θ and names neither
    (`ciccone-hall-elasticity`).

## Values for the tax roll

12. Commercial floor value is in scope and held open, so the game's offices and shops carry no
    assessed value of their own.
13. The pack gives Fort Worth's average single-family parcel and no value for a flat
    (`property-tax-base`), and no cost of building a dwelling, only what one is worth
    (`levy-dwelling-value`).

The engine would take any value into the pack as the corpus's. It would turn the matching
default into a selection, or retire it, and fit nothing to its own runs.
