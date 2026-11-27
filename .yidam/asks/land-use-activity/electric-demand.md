---
pin: 4f2110f6a2daf2136361dc4bc3e64e71c5b79eda
status: open
---
# Prompt for land-use-activity: the electrical demand a land use puts on its block

**For:** a session working in land-use-activity. Its maintainer carries this over; city-engine
never writes to a corpus.
**Read against:** land-use-activity at `42eb3f5` (the engine's pack pin is `f4f05c1`) and
civic-infrastructure at `d8b44cf` (pin `9db9476`, the node unchanged since):
civic-infrastructure's `load-condition/distribution-transformer-peak-load.yml`, and
land-use-activity's ITE trip-generation nodes, the only per-dwelling and per-floor-area
denominators either corpus holds.
**Status:** draft, not carried over.

**Re-read** at land-use-activity `4f2110f`, its main, in city-engine's asks-refresh Assessment:
since `42eb3f5b` no node moved, and every question stands. Not yet carried over.

---

city-engine ages each distribution transformer by IEEE C57.91 from civic-infrastructure's pack,
and needs a load to age it at. civic-infrastructure's peak-load node holds a unit's load against
its rating, and says customer demand belongs to land-use-activity while the loading against a
rating is owned there. land-use-activity holds no electrical or energy demand: no peak kW or kVA
per dwelling, no diversified demand or coincidence factor, no kWh a year per housing unit by
type, and no demand per square metre of floor by land use. So the engine loads each unit by its
block's weekday vehicle trip ends (gameplay default `transformer-load-share`), the one measure it
has of how busy a block is in the same unit for homes, offices and shops. That vehicle trips
stand for electrical load is the engine's stand-in, not a claim from any source.

## What the engine asks

1. Would land-use-activity hold a land use's electrical demand: a peak or diversified kW per
   dwelling by housing type, and a peak or annual demand per square metre of floor for the
   non-residential uses it holds trip rates for, with the hour of its peak? Would its pack
   export them per the same unit ITE's rates are given in, so an engine can load a block by what
   stands on it and not by its trips?
2. If it would not, should civic-infrastructure hold demand per customer beside the peak-load
   node, so the node's line on where demand belongs points somewhere that holds it?

## Engine evidence

The starter city's 24 units serving trip ends serve 14 blocks of street of homes only, 2 of work
floor only and 8 of both (the `transformer-share-probe` example at `cd2af07d`). Each is rated
for its founding trip ends at 0.85 of rating, so the share decides only how a unit's load moves
as the city grows. Through twelve rounds of development, on the units serving one kind, the
trip-end share keeps each within 0.1% of its founding load scaled by its homes or floor: ITE's
rates move with size there. For a unit serving homes and work floor both, trips are the only
common measure the engine has, and the share stands or falls on a ratio of a dwelling's trips to
a square metre's that nobody claims is a ratio of their electrical demand. That is evidence
about the engine, not about any block.
