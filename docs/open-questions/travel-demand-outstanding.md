# Prompt for travel-demand: what the engine still runs on its own defaults

**For:** a session working in travel-demand. Its maintainer carries this over; city-engine
never writes to a corpus.
**Read against:** travel-demand's pack at `dc95d96f`, the engine's pin, and the corpus's main
at `9284fa6`.
**Status:** this prompt gathers what is still open against travel-demand, refreshed at
city-engine `b1993c83`. Items answered are dropped; the earlier prompts and this file's history
hold what was answered and when.

---

This prompt gathers what the engine still needs from travel-demand. Each item names the
gameplay default in `gameplay-defaults.toml` that stands in for an answer. Nothing here is a
claim about travel. Engine figures are evidence about the engine.

## Model 26W, the parts still out

1. The pack omits Model 26W's five employment density terms while their nodes hold the unit
   open: the variable's median is 24 and its maximum 1,068, so not employees a square mile,
   and per acre or per 1,000 a square mile is not stated. The game keeps the nodes' values in
   the unit the pack once gave them
   (`koppelman-bhat-2006-model-26w-employment-density`), and hands them the estimation data's
   median as a work zone's density (`macro-work-zone-employment-density`,
   [travel-demand-employment-density-scale.md](travel-demand-employment-density-scale.md)).
   Does any source the corpus could read state the variable's unit?
2. McFadden's 1974 price year is held open; the paper names none. The pack carries only his
   constant, and the engine keeps his six coefficients out because of it
   (`design-decision/money-carries-its-price-year.yml`), so Model 26W is the only model the
   game can split by (`macro-work-mode-choice`). Does a source the corpus could read give the
   year his money is in?
3. The pack exports both models and names neither (`macro-work-mode-choice`). Its nodes hold
   both as teaching estimates on old data. Would the corpus say which a generic city's work
   trips may take, or that neither transfers?

## Who travels

Model 26W prices a mode for a worker of some income and vehicles a worker. No corpus holds the
city's workers, their vehicles, or what their trips cost. So all of these are the engine's own:
income (`macro-traveller-income`), vehicles a worker (`macro-traveller-vehicles-per-worker`),
car cost a km (`macro-car-cost-per-km`), out-of-vehicle and extra times for driving alone and
shared rides (`macro-drive-alone-out-of-vehicle`, `macro-shared-ride-2-extra-time`,
`macro-shared-ride-2-out-of-vehicle`, `macro-shared-ride-3plus-extra-time`,
`macro-shared-ride-3plus-out-of-vehicle`), how many ride in a shared ride of three or more
(`macro-shared-ride-3plus-occupancy`), bike speed (`macro-bike-speed`), and whether the blocks
are a CBD work zone (`macro-work-zone-cbd`).

4. Does the corpus hold, or would it take in, the values Koppelman and Bhat's own data set
   carries for these, or any source's typical values, labelled as typical?
5. Which car time should a mode choice read: a trip's time on empty streets, or under the
   traffic its own choices make (`macro-mode-split-car-time`)?

## Routes and destinations

6. Stochastic user equilibrium is held as the assignment that loads route choice, but as an
   inference, and the pack exports no assignment and no dispersion for a logit split
   (`macro-assignment`). The engine runs deterministic user equilibrium.
7. The corpus holds destination choice and how it shifts when a road is taken out, and exports
   no distribution model or deterrence function (`macro-trip-distribution`).

## Road supply and pricing, magnitudes

8. The Stockholm and London cordon effects now carry magnitudes, each with a basis in weekday
   crossings, vehicle-km or entries. No node holds on how many days a year a charge is levied,
   which the game needs to turn a weekday's takings into a year's
   (`cordon-charge-days-a-year`).

## Smaller points

9. WHO HEAT's walking benefit is per minutes a week, and the bound corpora's rates are per
   weekday trip. No corpus holds the commutes a worker makes in a week (`heat-commutes-a-week`,
   kept against urban-environment-health). Does travel-demand hold a figure?

The engine would take any value into the pack as the corpus's. It would turn the matching
default into a selection, or retire it, and fit nothing to its own runs.

## Since the pin

travel-demand's main has moved from `dc95d96` to `9284fa6`, and nothing it adds speaks to an
item here. `51c1b0c` (compute: engine-pack — 3 files at dc95d96) writes the pack the engine
already carries; the engine's `packs/travel-demand.json` is byte for byte the computed pack on
main. `541ac64` and `9284fa6` refresh REGEN blocks, and `3ad76a7` merges the phase whose
commits up to `dc95d96` the pin already reads. No re-pin is owed.
