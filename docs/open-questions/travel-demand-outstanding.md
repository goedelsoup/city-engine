# Prompt for travel-demand: what the engine still runs on its own defaults

**For:** a session working in travel-demand. Its maintainer carries this over; city-engine
never writes to a corpus.
**Read against:** travel-demand's pack at `e6b5260`, the engine's pin, which matches the
corpus's computed pack today.
**Status:** answered in part, read at travel-demand `dc95d96f`, re-pinned at `e26546b`. The
pack exports `nl_income_bike`, −0.0097 at verified, so `koppelman-bhat-2006-model-26w-income-bike`
is retired (item 2). The pack follows the density nodes and omits Model 26W's five employment
density terms while their unit is held open; the game keeps their nodes' values as the open
default `koppelman-bhat-2006-model-26w-employment-density`, so its split is unchanged (item 1,
answered by omission). The road supply and charge effects carry magnitudes: roadspace removal
−10.6% of the treated road's prior traffic, added lane-km an elasticity of 1.03, Stockholm's
charge −21.0% (2006) and −22.1% (2013), London's −15% of zone vehicle-km and −18% of entries
(items 9 and 10, in part). The probes print them beside the engine's, labelled as the corpus's,
and fit nothing to them. Still out: a unit for the density terms, McFadden's price year, which
model transfers, the traveller, the car time, an assignment and a distribution model, the days
a year a charge is levied, and commutes a week (items 3 to 8, 10 in part, and 11).

---

This prompt gathers what the engine still needs from travel-demand. Each item names the
gameplay default in `gameplay-defaults.toml` that stands in for an answer. Nothing here is a
claim about travel. Engine figures are evidence about the engine.

## Model 26W, the parts still out

1. The density nodes now say Model 26W's employment density terms multiply a variable whose
   scale is not stated. The pack's unit still reads employees a square mile
   (`macro-work-zone-employment-density`,
   [travel-demand-employment-density-scale.md](travel-demand-employment-density-scale.md)).
   Would the pack's unit follow the nodes?
2. `income_bike` stays out of the pack, its node reading the printed −0.0970 as a likely
   misprint for −0.0097, at inference
   (`koppelman-bhat-2006-model-26w-income-bike`). Does any source the corpus could read settle
   it?
3. McFadden's 1974 price year is held open; the paper names none. The engine keeps McFadden's
   six coefficients out because of it (`design-decision/money-carries-its-price-year.yml`).
4. The pack exports both models and names neither (`macro-work-mode-choice`). Its nodes hold
   both as teaching estimates on old data. Would the corpus say which a generic city's work
   trips may take, or that neither transfers?

## Who travels

Model 26W prices a mode for a worker of some income and vehicles a worker. No corpus holds the
city's workers, their vehicles, or what their trips cost. So all of these are the engine's own:
income (`macro-traveller-income`), vehicles a worker (`macro-traveller-vehicles-per-worker`),
car cost a km (`macro-car-cost-per-km`), out-of-vehicle and extra times for driving alone and
shared rides, how many ride in a shared ride of three or more
(`macro-shared-ride-3plus-occupancy`), bike speed (`macro-bike-speed`), and whether the blocks
are a CBD work zone (`macro-work-zone-cbd`).

5. Does the corpus hold, or would it take in, the values Koppelman and Bhat's own data set
   carries for these, or any source's typical values, labelled as typical?
6. Which car time should a mode choice read: a trip's time on empty streets, or under the
   traffic its own choices make (`macro-mode-split-car-time`)?

## Routes and destinations

7. Stochastic user equilibrium is held as the assignment that loads route choice, but as an
   inference, and the pack exports no assignment and no dispersion for a logit split
   (`macro-assignment`). The engine runs deterministic user equilibrium.
8. The corpus holds destination choice and how it shifts when a road is taken out, and exports
   no distribution model or deterrence function (`macro-trip-distribution`).

## Road supply and pricing, magnitudes

The engine sets travel-demand's signs beside its own figures and fits nothing to them. On the
starter city (`--example road-supply-probe`), closing a street across a screenline leaves the
trips across it as they were, 21,037 vehicles a day against 21,033, where the pack says traffic
across a screenline falls. Adding a ring gives an arc elasticity of 0.19 for vehicle-km against
lane-km. These figures are about the engine, not about any city.

9. Would `roadspace-removal-cuts-screenline-traffic` and `added-lane-km-raises-vkt` carry a
   magnitude, as land-use-activity's VMT effects now do, with a basis naming the measure?
10. The Stockholm and London cordon effects carry a sign and no magnitude. No node holds on how
    many days a year a charge is levied (`cordon-charge-days-a-year`).

## Smaller points

11. WHO HEAT's walking benefit is per minutes a week, and the bound corpora's rates are per
    weekday trip. No corpus holds the commutes a worker makes in a week (`heat-commutes-a-week`,
    kept against urban-environment-health). Does travel-demand hold a figure?

The engine would take any value into the pack as the corpus's. It would turn the matching
default into a selection, or retire it, and fit nothing to its own runs.
