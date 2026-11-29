---
pin: b4522b05f3443982e0f03eb75dff9fb0db951abf
status: open
---
# Prompt for travel-demand: map employees per commercial/industrial acre, and export Model 26W's density terms

**For:** a session working in travel-demand. Its maintainer carries this over; city-engine
never writes to a corpus.
**Read against:** travel-demand at `b4522b05`, the engine's pin: the five
`parameter/koppelman-bhat-2006-bay-area-work-nl-employment-density-*.yml` nodes, the `UNITS`
table and `DENSITY_OPEN` in `.yidam/capabilities/engine-pack.py`, and
`.yidam/computed/engine-pack-omissions.yml`.
**Status:** drafted in city-engine's employment-density-unit Extraction. The engine's half is
done: the schema lists the unit from city-engine `690435b4`, and the binding reads the five terms
from the pack the day its set carries them. Ready to carry over. Not yet carried over.

---

city-engine runs Model 26W from travel-demand's pack, all of it but the five employment density
terms, which the pack omits. Nothing here is a claim about workers or work zones. It is about
what the pack lets an engine run.

## What the corpus already says

Each density node holds, at `[verified]`, that the estimation file's own dictionaries state the
variable as employment per commercial/industrial acre in the work zone, "so the coefficient is
per (employees per commercial/industrial acre), and the course's printed per square mile is a
mislabel", and that "the acre is net, the zone's land in that use, not the zone's whole area".
Each node's `unit` property is `per (employees / commercial-industrial acre)`. The values are
unchanged: 0.0014 on both shared rides, 0.0023 on transit and walk and 0.0015 on bike, at
`[verified]`.

The capability's `DENSITY_OPEN` gives the omission as "the schema has no unit for it". The
`UNITS` table still maps `per (employees / square mile)` to `1/(employees/mi^2)`, a string no
node now carries. At the pin, `engine-pack-omissions.yml` still gives the older reason for all
five, that the node "holds the unit open", which the nodes no longer do.

## What the engine does

From city-engine `690435b4` the schema lists two units:

| Engine unit | Converts as | For |
|---|---|---|
| `1/(employees/commercial-industrial acre)` | × 4,046.856 m² | the five coefficients |
| `employees/commercial-industrial acre` | ÷ 4,046.856 m² | a work zone's density |

The acre is converted to m² like any other acre. The unit's name says the land is commercial and
industrial, and the schema's description says it is net, so no reader takes it for a gross
density. `1/(employees/mi^2)` is retired from the schema, since no pack used it and no node now
states it.

`binding::game_work_mode_choice` reads `nl_employment_density_shared_ride_2`, `_shared_ride_3plus`,
`_transit`, `_bike` and `_walk`, the names the generator gives the nodes by their stems past the
model's, from the set `table-9-3-model-26w` the day the set carries them. It requires them in the
new unit. Until then it reads five gameplay defaults, one per node, each quoting its node's value
span, and it refuses them once the pack carries the terms. The game's work zones took 24, the
estimation data's median, in the new unit, which left play unchanged, since a coefficient times a
density is the same product in either unit. From city-engine `6aa8af8f` only a trip ending at a
gate, a work zone beyond the map, takes the median; a trip ending on a city block takes that
block's own density, its work floor at ITE 710's 3.3 employees per 1,000 sq ft over its land, at
most the maximum, 1,068, read from the bike node's span at `[inference]`.

## What the engine asks

1. Would the capability map `per (employees / commercial-industrial acre)` to
   `1/(employees/commercial-industrial acre)` and export the five density terms into Model 26W's
   set, each at its node's `[verified]`?
2. Could the `per (employees / square mile)` row leave the `UNITS` table, so a node that later
   printed the course's label would be omitted rather than mapped to a unit the engine no longer
   lists?
3. The estimation data's median, 24, and maximum, 1,068, sit in the nodes at `[inference]`, and
   the engine hands the median to a work zone beyond the map and caps a city block's density at
   the maximum, both as gameplay defaults. Is either a figure the
   corpus would export, for example as a property of the sample's set beside its income and
   vehicles a worker, or is the corpus content to leave a work zone's density to the engine?

## Engine evidence

The game holds commercial floor, not employees. The probe `work-density-probe`
(`cargo run --release -p game --example work-density-probe`, city-engine `e13833be`) turns each
block's floor into jobs at its own swept floor area a worker of 25, 50 and 100 m², which is not
a corpus value, over the block's land between street centrelines. It splits the city's commutes
with the cordon charge probe's legs. The starter city's three work blocks come out at 28 to 253
jobs an acre, and after development 62 to 319, against the 24 handed over. Splitting at each
block's own density instead of 24 carries 2.8% to 20.3% fewer vehicles a worker on the starter
city and 6.6% to 33.1% fewer on the grown one. Those figures are evidence about the engine and
the probe's assumptions, not about any city.

Play's own densities, from city-engine `ccf905a3`'s `work-density-probe`, come out at 99.8 to 224.6
employees per commercial/industrial acre on the starter city's work blocks and 220.6 to 283.3 after
development, splitting 17.9% and 29.5% fewer vehicles a worker than 24 on the commutes between
blocks. Over play's whole day, where most trips end at a gate, the split moves from 0.856 to 0.853
of ITE's vehicles. Those figures, too, are about the engine.
