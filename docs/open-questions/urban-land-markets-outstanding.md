# Prompt for urban-land-markets: what the engine still runs on its own defaults

**For:** a session working in urban-land-markets. Its maintainer carries this over;
city-engine never writes to a corpus.
**Read against:** urban-land-markets' pack at `6fd9d823`, the engine's pin, which matches the
corpus's computed pack today. Its main is at `ca5d780`.
**Status:** gathers what is still open, refreshed at city-engine `b1993c83`. Answered items are
dropped, and the earlier prompts hold their history.

---

This prompt gathers what the engine still needs from urban-land-markets. Each item names the
gameplay default in `gameplay-defaults.toml` that stands in for an answer. Nothing here is a
claim about land markets.

## The pro forma

The game develops a block when the residual land value pro forma turns positive, and every
input the corpus holds open is a default.

1. Gross development value and construction cost: the pack exports NAHB's 2024 sale price with
   its lot and NAHB's cost, one sample's pair that gives 1.55. The corpus holds the standing of
   both open, and whether Census's lot value and floor area are measured as NAHB's are. The
   engine keeps a value over cost of 1.3 for the city's mean (`pro-forma-value-over-cost`).
   Would the corpus hold a value over cost as a parameter, with its scope?
2. The finance rate and the build period stay held open. The pro forma node gives NAHB's rates
   for builders' debt and the Census's construction times, and infers 6% a year low for a
   builder's whole cost of money and two years long for construction alone; neither is a rate
   or a period for the pro forma to run on (`pro-forma-finance-rate`,
   `pro-forma-build-period`). Would the corpus hold a rate that prices the equity behind the
   debt, and a period that takes in approvals and sale as well as construction?
3. The premium a landowner requires to sell is held open, and the VOA's existing-use values are
   English benchmarks for farmed and industrial land, which the game's blocks do not carry. So
   the round weighs the residual against no existing-use value and no premium
   (`development-step`). Would the corpus say what a site's existing use is worth where it is
   already built on, and what premium sits above it?
4. How fast a block adds floor when its residual turns positive is held open
   (`development-step`). The pro forma says whether development goes ahead, not how much.
5. The developer's profit, 15 to 20% of GDV, and professional fees, 8 to 20% of cost, are bands
   (`pro-forma-developer-profit`, `pro-forma-professional-fees`). The GLA's points, 20% and
   12%, the pro forma node reads as benchmarks practice uses, not centres of either band. Does
   any guidance name a central value, or say whether values inside a band are equally likely?
6. Any cost profile other than an even spread by month is held open.

## The quantitative city

7. Whether the counterfactuals put a block's own density back in its spillover sums is held
   open. The engine leaves it out, as estimated (`arsw-own-block-spillover`), and offers `in`
   for a trial; a commute within a block takes no time (`arsw-own-block-time`). Whether the
   Berlin estimates hold in other cities is held open too.
8. The model node holds that the authors take the pooled set, and the engine reads it, but the
   pack still exports division, reunification and pooled and names none for an engine's use
   (`arsw-set`). Would the pack name the set it holds the authors use?
9. Its travel time is Berlin's fastest public transport and walking connection weighted with
   car times by mode share; the model node says what a city without transit may use in its
   place is not something the paper addresses. The engine uses the drive weighted by mode
   share (`arsw-travel-time`). Would the corpus say what an engine without transit may stand
   in?
10. The model lets population move freely at a reservation utility, and how many workers the
    wider economy sends a city from one period to the next is held by no node. So the engine's
    development does not take it (`regional-growth`).
11. For Ciccone and Hall, the pack exports γ and θ and names neither. The model node infers
    that a model applying the relation zone by zone with no capital to move reads γ, which the
    engine reads (`ciccone-hall-elasticity`). Would the pack name the elasticity for that use?

## Values for the tax roll

12. Commercial floor value is in scope and held open, so the game's offices and shops carry no
    assessed value of their own.
13. The pack gives Fort Worth's average single-family parcel and no value for a flat
    (`property-tax-base`), and no cost of building a dwelling, only what one is worth
    (`levy-dwelling-value`).

The engine would take any value into the pack as the corpus's. It would turn the matching
default into a selection, or retire it, and fit nothing to its own runs.

## Since the pin

Nothing on urban-land-markets' main since `6fd9d823` speaks to an item. The three commits after
it are operational: `d525e53` recomputes the engine pack at `6fd9d82`, changing only its
`corpus_commit` stamp; `079b63a` refreshes `PRACTICE.md`; and `ca5d780` is the phase commit
for build-period-finance-and-existing-use, whose tree adds nothing to a node or the pack beyond
what the pin already holds. Main's computed pack is byte for byte the engine's copy.
