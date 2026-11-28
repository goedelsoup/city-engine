---
pin: b4522b05f3443982e0f03eb75dff9fb0db951abf
status: answered
answered_at: b4522b05f3443982e0f03eb75dff9fb0db951abf
---
# Prompt for travel-demand: what the engine still runs on its own defaults

**For:** a session working in travel-demand. Its maintainer carries this over; city-engine
never writes to a corpus.
**Read against:** travel-demand's pack at `3f879794`, the engine's pin, and the corpus's main
at `37b56ab`.
**Status:** answered at travel-demand `b4522b05`, re-pinned in city-engine's repin-asks-answers Extraction (`0bed7112`). Item 4: the sample's income, vehicles a worker and drive-alone costs are exported, the engine reads them, and the sample and macro traveller defaults retire. Item 1: Model 26W's employment density is per net commercial/industrial acre; MTC's CBD rule is withheld for its gross acres. Item 2: McFadden's survey is dated 1972 at inference and its price year stays open. Item 3: neither work model is held to transfer. Item 5 asked nothing further. Item 6: NCHRP 365's distribution is doubly constrained, by Fratar balancing, where the engine's is singly constrained. Items 7 and 8: the charges' days a year and England's commutes a week are declined as figures the schema cannot carry.

**Status before this pin:** this prompt gathers what is still open against travel-demand, refreshed at
city-engine `c84b3330`, the schema holding the units of item 4 and the engine reading the sample's values around the pack. Items answered are dropped; the earlier prompts and this file's history
hold what was answered and when.

**Re-read** at travel-demand `20a13c3`, its local main, in city-engine's asks-refresh Assessment,
and at `18c3a39`, the main it has fetched and not yet merged. At the local main the corpus has
regens and a re-vendor since `3f879794` and every item stands. At `18c3a39` item 7 is answered in
part, in prose: `policy-instrument/stockholm-congestion-tax.yml` holds that in 2007–2013 there were
no exceptions and gives 222 to 228 charged days a year for 2008–2013, so the Stockholm rule is no
longer open there, and neither city's days a year is exported. There too an effect the engine does
not ask for is exported, the Stockholm charge raising transit patronage 4.5% at verified. Items 1 to
6 and 8 stand at both; the schema's missing units still keep item 4's figures out.

---

This prompt gathers what the engine still needs from travel-demand. Each item names the
gameplay default in `gameplay-defaults.toml` that stands in for an answer. Nothing here is a
claim about travel. Engine figures are evidence about the engine.

## Model 26W, the parts still out

1. The pack omits Model 26W's five employment density terms while their nodes hold the unit
   open: the variable's median is 24 and its maximum 1,068, so not employees a square mile.
   The nodes now hold per acre the best fit, as MTC's square kilometres are ruled out by the
   file's scale and per acre puts the core CBD zones at MTC's CBD density, but no source states
   it. The game keeps the nodes' values in
   the unit the pack once gave them
   (`koppelman-bhat-2006-model-26w-employment-density`), and hands them the estimation data's
   median as a work zone's density (`macro-work-zone-employment-density`,
   [travel-demand-employment-density-scale.md](employment-density-scale.md)).
   Does any source the corpus could read state the variable's unit? Should the corpus come to
   hold per acre at inference, the terms could export at that tier.
2. McFadden's 1974 price year is held open; the paper names none, and it waits on Johnson
   (1976), Volume II of the same series, or McFadden (1973b), neither found open. The pack carries only his
   constant, and the engine keeps his six coefficients out because of it
   (`design-decision/money-carries-its-price-year.yml`), so Model 26W is the only model the
   game can split by (`macro-work-mode-choice`). Does either, or another source the corpus
   could read, give the year his money is in?
3. The pack exports both models and names neither (`macro-work-mode-choice`). Its nodes hold
   both as teaching estimates on old data. Would the corpus say which a generic city's work
   trips may take, or that neither transfers?

## Who travels

The game reads Model 26W's estimation sample for the times out of the vehicle, the shared rides'
extra times and the bike speed, and picks its cost occupancy, 3.5, for a shared ride of three or
more (`macro-shared-ride-3plus-occupancy`). The rest of the worker is still the engine's own.

4. The pack withholds three of the sample's values for a unit the engine's schema did not
   carry: household income, a median of 55.0 thousand 1990 dollars (`macro-traveller-income`);
   vehicles a worker, a median of 1.00 (`macro-traveller-vehicles-per-worker`); and drive
   alone's cost, 9.19 cents a mile plus 6.2 a trip outside the CBDs (`macro-car-cost-per-km`,
   and `macro-car-cost-per-trip`, a place at 0 for the per-trip part). From city-engine
   `cb44e0e6` the schema carries the four units, spelled as the nodes state the
   values, so that no conversion puts a number in the pack that no node states: `1000 USD1990`
   (the value 55.0), `veh/worker` (1.00), `cents1990/mi` (9.19) and `cents1990/trip` (6.2). The
   engine reads them from the `mtc-1990-estimation-sample` parameter set under the names
   `sample_income`, `sample_vehicles_per_worker`, `sample_da_cost_per_mile` and
   `sample_da_cost_per_trip`, each at tier `verified` with its span; it refuses the gameplay
   default the day the set carries one, and reads a value only in the 1990 unit, since Model
   26W's coefficients are in 1990 money. The ask is for the pack's generator
   (`.yidam/capabilities/engine-pack.py`) to take the three out of its curated withholdings and
   emit the four parameters. Another name or spelling serves as well if the pack says which;
   the engine would follow. Meanwhile the engine reads the four values around the pack as
   labelled gameplay defaults with their spans (`sample-traveller-income`,
   `sample-traveller-vehicles-per-worker`, `sample-car-cost-per-mile`,
   `sample-car-cost-per-trip`), each refused the day the set carries its parameter, and a probe
   splits the starter city's day at the game's traveller and at the sample's (city-engine
   `c84b3330`): the sample's walks 8.2% fewer trips and drives 1.54% more vehicles, almost all of it
   the income. Those figures are evidence about the engine's split, not about workers. Whether
   the game then plays at the sample's medians rather than its own defaults is the engine's
   decision, not the corpus's, and is taken at the end of the traveller-units run.
   The corpus now holds MTC's rule for a CBD, (population + 2.5 jobs) per acre of 100 or more,
   and that the 1990 file's core CBD dummy fits it while its non-core dummy does not
   (`finding/mtc-1990-bay-area-work-cbd-zones-against-area-type-rule.yml`). The pack exports
   neither (`macro-work-zone-cbd`). Could the pack carry the rule's threshold and weight, so a
   block's population and jobs could set Model 26W's core CBD term? The fit rests on the
   density unit of item 1, which stays open.

## Routes and destinations

5. Stochastic user equilibrium is held as the assignment that loads route choice, but as an
   inference, and the pack exports no assignment and no dispersion for a logit split
   (`macro-assignment`). The corpus now holds that no dispersion is known for any city and that
   deterministic user equilibrium, which the engine runs, is SUE's limit; which to run stays
   open. Nothing more is asked unless a source gives a dispersion.
6. The pack's gravity model is singly constrained, and the corpus holds open whether NCHRP 365
   uses that form or the doubly constrained one (`macro-trip-distribution-form`). Does it?

## Road supply and pricing, magnitudes

7. The corpus now holds, at inference, that London's charge ran on about 250 days a year and
   Stockholm's on about 225, with Stockholm's rule for the day before a holiday in 2007–2013
   open. The pack does not carry them (`cordon-charge-days-a-year`). Could each charge's days a
   year export beside its effects?

## Smaller points

8. The corpus now holds England's 5.7 one-way commuting journeys per worker a week in 2013/14
   (`finding/dft-2017-england-commuting-trips-per-worker-week.yml`), which the pack does not
   carry (`heat-commutes-a-week`, kept against urban-environment-health). Could it export, with
   a unit of journeys per worker a week?

The engine would take any value into the pack as the corpus's. It would turn the matching
default into a selection, or retire it, and fit nothing to its own runs.

## Since the pin

city-engine re-pinned travel-demand at `3f879794` (city-engine `459d0f05`). The pin reads the
read-gravity-feedback-cbd-commutes phase, whose gravity model with NCHRP 365's gamma friction
factors answers the last prompt's item 7: the game now spreads its trips between blocks by
home-based work's curve, a selection, singly constrained, with the drive fed back from
assignment until the trips settle. The same reading answers the last prompt's item 5, that mode
choice reads congested car times fed back from assignment, outside the pack; the engine has the
settled times and has not yet taken the answer up, so nothing is asked of the corpus for it. The
pin also reads the read-cordon-charging-days phase. Since the pin main has moved only by the
gravity phase's operational commits and its merge: `a5d5c1a` computes the pack at `3f87979`,
`ecf9a01` refreshes REGEN blocks, `a8984f4` merges the phase and `37b56ab` refreshes REGEN
blocks after it.
