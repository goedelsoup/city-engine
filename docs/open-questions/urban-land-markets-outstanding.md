# Prompt for urban-land-markets: what the engine still runs on its own defaults

**For:** a session working in urban-land-markets. Its maintainer carries this over;
city-engine never writes to a corpus.
**Read against:** urban-land-markets' pack at `ea7287e`, the engine's pin, which matches the
corpus's computed pack today. Its main is at `43a3b97`.
**Status:** gathers what is still open, refreshed at city-engine `bcdfe582`. Answered items are
dropped, and the earlier prompts hold their history.

---

This prompt gathers what the engine still needs from urban-land-markets. Each item names the
gameplay default in `gameplay-defaults.toml` that stands in for an answer. Nothing here is a
claim about land markets.

## The pro forma

The game develops a block when the residual land value pro forma turns positive. From
`bcdfe582` it reads the value over cost, 1.34, from the pack's NAHB 2024 set.

1. The finance rate and the build period are withheld from the pack for units its schema
   lacked; the engine's schema now has `%/yr` and `mo`. Until they are exported the engine
   reads the parameter nodes as unexported entries, the rate at 8.09 %/yr, the top of NAHB's
   contract rates for builders' debt, and the period at 21.7 mo, a large apartment building's
   permit to completion (`pro-forma-finance-rate`, `pro-forma-build-period`). Would the pack
   export both in those units? And would the corpus hold a rate that prices the equity behind
   the debt, and a period that takes in approvals and lease-up as well as construction?
2. The premium a landowner requires to sell is held open, and the existing-use value the pack
   now names for a built-on site is not one the game's blocks carry. So the round weighs the
   residual against no existing-use value and no premium (`development-step`). Would the
   corpus say what a city block's existing use is worth, and what premium sits above it?
3. How fast a block adds floor when its residual turns positive is held open
   (`development-step`). The pro forma says whether development goes ahead, not how much.
4. The developer's profit, 15 to 20% of GDV, and professional fees, 8 to 20% of cost, are bands
   (`pro-forma-developer-profit`, `pro-forma-professional-fees`). The GLA's points, 20% and
   12%, the pro forma node reads as benchmarks practice uses, not centres of either band. Does
   any guidance name a central value, or say whether values inside a band are equally likely?
5. Any cost profile other than an even spread by month is held open.

## The quantitative city

6. Whether the counterfactuals put a block's own density back in its spillover sums is held
   open. The engine leaves it out, as estimated (`arsw-own-block-spillover`), and offers `in`
   for a trial; a commute within a block takes no time (`arsw-own-block-time`). Whether the
   Berlin estimates hold in other cities is held open too.
7. Its travel time is Berlin's fastest public transport and walking connection weighted with
   car times by mode share; the model node says what a city without transit may use in its
   place is not something the paper addresses. The engine uses the drive weighted by mode
   share (`arsw-travel-time`). Would the corpus say what an engine without transit may stand
   in?
8. The model lets population move freely at a reservation utility, and how many workers the
   wider economy sends a city from one period to the next is held by no node. So the engine's
   development does not take it (`regional-growth`).

## Values for the tax roll

9. Commercial floor value is in scope and held open, so the game's offices and shops carry no
   assessed value of their own.
10. The pack now gives the Dallas–Fort Worth apartment price, 183000 USD2026/dwelling, a sale
    price; the tax roll wants a taxable value, and the engine keeps Fort Worth's average
    single-family net taxable value (`property-tax-base`). Would the corpus hold a flat's
    assessed or net taxable value?
11. The pack now gives NAHB's construction cost, 428215 USD2024/dwelling, a national new home's.
    The levy's dwelling stands at Fort Worth's single-family market value over the value over
    cost, 227,888 2024 dollars (`levy-dwelling-value`). Would the corpus scope a cost of
    building for a city whose values are Fort Worth's?

The engine would take any value into the pack as the corpus's. It would turn the matching
default into a selection, or retire it, and fit nothing to its own runs.

## Since the pin

Nothing on urban-land-markets' main since `ea7287e` speaks to an item. The two commits after it
are operational: `189591c` recomputes the engine pack at `ea7287e`, and `43a3b97` refreshes
`PRACTICE.md`. Main's computed pack is byte for byte the engine's copy. At the pin the pack
answered three items of the last refresh: the value over cost, now NAHB's 1.34; the
quantitative city's set, named by its context; and Ciccone and Hall's γ, named for a zone-by-zone
sum. `arsw-set`, `ciccone-hall-elasticity` and `pro-forma-value-over-cost` are retired.
