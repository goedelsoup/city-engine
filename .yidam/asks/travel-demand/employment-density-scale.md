---
pin: 20a13c3234363ae856fc2d3bbdd06c49a47a4635
status: answered
answered_at: 20a13c3234363ae856fc2d3bbdd06c49a47a4635
---
# Prompt for travel-demand: the scale of Model 26W's employment density, and what its time terms count

**For:** a session working in travel-demand. Its maintainer carries this over; city-engine
never writes to a corpus.
**Read against:** travel-demand at `b85c1cc3`, the engine's pin: the five
`parameter/koppelman-bhat-2006-bay-area-work-nl-employment-density-*.yml` nodes,
`…-nl-time-motorized.yml`, `…-nl-time-non-motorized.yml`, `…-nl-ovt-by-distance.yml`, and the
catalog entry `koppelman-bhat-2006-self-instructing-course-mode-choice.md`; city-engine at
`bfe5c21` for the model and `f59047f` for the probe.
**Status:** answered at travel-demand `e6b5260`, the engine's re-pin, but for the pack's unit
(below). Questions 1 and 3 are answered in the nodes, and question 2 in the nodes but not in the
pack.

**Answered**, read at travel-demand `20a13c3`, its local main, in city-engine's asks-refresh
Assessment. Questions 1 to 3 stay answered as recorded. Question 4: from `dc95d96` the pack
withholds all five density terms, its node holding the unit open since the variable's median is 24
and its maximum 1,068, so not employees per square mile; that pack is the one the engine pins at
`3f87979`. From `9256a85` each density node adds, at inference, that per acre fits best and no
source states it, and the value stays unexported. The unit itself is asked in
[outstanding](outstanding.md) item 1.

---

city-engine runs Model 26W from travel-demand's pack. All of its coefficients are carried
except bike's income term. The engine reads each one in the unit its node gives, and nothing
here is a claim about workers or commutes. It is about what the engine does with the values
as the pack hands them over.

## Employment density

The five density nodes give 0.0014 to 0.0023 "per (employees / square mile)", as the catalog
entry quotes Table 9-3: "work-zone employment density (employees / square mile)". Taken in that
unit, the term is 0.0023 × 10,000 = 23 on walk and transit at a work zone of 10,000 employees a
square mile. Drive alone, the base, has no term. Every other coefficient in the model moves a
utility by a few units at most over an ordinary commute.

The engine's `mode-probe` example (`cargo run --release -p game --example mode-probe`) runs the
model over a probe's commutes, whose speeds, waits and costs are the probe's own. It takes a
worker with a household income of 40,000 1990 dollars and one vehicle a worker, outside the
CBD.

| Trip | 0 employees/mi² | 1,000 | 10,000 | 50,000 |
|---|---|---|---|---|
| 1 km: drive alone, walk | 0.608, 0.271 | 0.130, 0.676 | 0.000, 0.890 | 0.000, 0.890 |
| 5 km: drive alone, transit | 0.774, 0.066 | 0.212, 0.430 | 0.000, 0.801 | 0.000, 0.801 |
| 20 km: drive alone, transit | 0.803, 0.081 | 0.228, 0.546 | 0.000, 1.000 | 0.000, 1.000 |

So, read in the printed unit, a work zone of 1,000 employees a square mile cuts the drive-alone
share by about three quarters at any distance. From about 10,000, no one drives alone,
shares a ride or bikes, whatever the trip's times and costs. That reading is the engine's, and
the shares are evidence about the engine and the probe, not about any place.

**Questions:**

1. Is employees per square mile the scale of the variable as it entered the estimation, or
   was it scaled, for example in thousands of employees or per acre, without the table saying
   so? Does the course give the variable's mean or range in the MTC sample, which would settle
   it?
2. If the course does not settle it, could the density nodes say that the scale is unstated,
   so a pack could carry that beside the values?

## Travel time and out-of-vehicle time

The engine reads `tt_motorized` and `tt_non_motorized` as total travel time, out-of-vehicle
time included. It adds `ovt_by_distance` on top, out-of-vehicle time over distance, for the
motorized modes. The nodes say "travel time in minutes" and "out-of-vehicle travel time divided
by distance in miles", and neither says whether travel time includes out-of-vehicle time.

3. Does Model 17W's or 26W's travel time count out-of-vehicle time, or in-vehicle time alone?
   If the course says, could the time nodes state it?

## Answered at `e6b5260`

1. The five density nodes now say: "The label is not the variable's scale, whose median is 24
   and maximum 1,068 in the estimation data. [inference]" and "Per acre or per 1,000 a square
   mile is not stated. [open]" The value stays `[verified]`.
2. The nodes say the scale is unstated, but each keeps `unit: "per (employees / square mile)"`
   as a property, and the pack carries it as `1/(employees/mi^2)` with the value's
   `[verified]` tier. A pack's reader that converts by the unit, as the engine's binding does,
   still reads the printed unit.
3. The time nodes say: "The time is in-vehicle plus out-of-vehicle; the out-of-vehicle-by-distance
   term is added to it. [verified]" That is how the engine reads it.

The engine's probes now sweep the density over 0, 24 and 1,068 in the variable's own unit, the
data's range, and hand each value to the binding as though it were in the printed unit.

**Remaining question:**

4. Could the density coefficients' unit in the pack say the scale is unstated, for example
   with a unit the engine cannot convert, or with the unit left out, so that no reader takes it
   as employees a square mile?
