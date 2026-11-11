# Prompt for travel-demand: what the engine still runs on its own defaults

**For:** a session working in travel-demand. Its maintainer carries this over; city-engine
never writes to a corpus.
**Read against:** travel-demand's pack at `0bebf6c4`, the engine's pin, and the corpus's main
at `2699f7a`.
**Status:** this prompt gathers what is still open against travel-demand, refreshed at
city-engine `5d50eabf`. Items answered are dropped; the earlier prompts and this file's history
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

The game reads Model 26W's estimation sample for the times out of the vehicle, the shared rides'
extra times and the bike speed, and picks its cost occupancy, 3.5, for a shared ride of three or
more (`macro-shared-ride-3plus-occupancy`). The rest of the worker is still the engine's own.

4. The pack withholds three of the sample's values for a unit the engine's schema does not yet
   carry: household income, a median of 55.0 thousand 1990 dollars (`macro-traveller-income`);
   vehicles a worker, a median of 1.00 (`macro-traveller-vehicles-per-worker`); and drive
   alone's cost, 9.19 cents a mile plus 6.2 a trip outside the CBDs (`macro-car-cost-per-km`).
   These wait on the engine, which would add 1000 USD1990, veh/worker and a money-per-distance
   unit; nothing more is asked of the corpus for them.
   The pack exports the sample's 28.9% of workers in a CBD zone, which is a share and not a
   zone's status (`macro-work-zone-cbd`). Would the corpus say what makes a work zone a CBD, in
   terms a generic city's blocks could be read by?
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

city-engine re-pinned travel-demand at `0bebf6c4` (city-engine `5d50eabf`). The pin reads the
engine-pack-estimation-sample-set phase, whose second set for Model 26W answers item 4 of the
last prompt in large part: six defaults retired, the occupancy became a selection, and what stays
out is held for the engine's units. Since the pin main has moved only by that phase's operational
commits and its merge: `0e7d0ff` computes the pack at `0bebf6c`, `b02fcd9` refreshes REGEN
blocks, and `2699f7a` merges the phase.
