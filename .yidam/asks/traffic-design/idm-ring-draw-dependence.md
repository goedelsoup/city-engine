---
pin: ee06a8d377bb11ce44e1f439df4dc2138ab98c39
status: superseded
superseded_by: pack-requests
---
# Draft [open]: does the Table I ring's outcome depend on the perturbation draw?

**For:** traffic-design, `finding/idm-ring-table-i-simulation.yml` (at `ee06a8d`)
**Status:** superseded. traffic-design took this up itself before the engine's pin, `7e9369449cd9`; what remains is in [traffic-design-pack-requests.md](pack-requests.md). Nothing has been written to traffic-design.

**Taken up upstream (`c7bacb1`):** the rewritten ring finding now reports both end states.
The generated pack's fixtures take the seed-1 figures (waves −12.3 and −12.8 km/h, ±0.1),
note which end state that draw lands in, and note that `sugiyama-22-stopped-cars` under
Table I passes or fails by draw. The engine's seed-1 draw still differs from Python's, so
the reference wave and min-speed fixtures still fail, as the baseline records. The text below
is kept as it was drafted, against `ee06a8d`.

## Proposed sentence

> On a 1200 s run, the Table I ring settles into one of two states, depending on the draw of
> the ±0.1 m perturbation. In one, no car stops (sd about 3.7 km/h). In the other, a single
> jam holds eight cars below 1 km/h (sd about 6.7 km/h). Whether "no car stops" holds for
> Table I on Sugiyama's ring, or only for seed 1 of Python's generator, is [open].

## What failed

Three reference-implementation fixtures compare the engine with traffic-design's own
idm-ring calculator. The parameters, ring, step, duration and window are the same, and both
use seed 1:

| Fixture | Corpus calculator | Engine | Tolerance | Verdict |
|---|---|---|---|---|
| `idm-ring-22-wave-speed` | −12.7 km/h | −13.86 | ±0.75 | FAIL |
| `idm-ring-23-wave-speed` | −13.0 km/h | −14.37 | ±0.75 | FAIL |
| `idm-ring-22-min-speed` | 2.1 km/h | 1.40 | ±0.15 | FAIL |
| `idm-ring-22-mean-speed` | 7.1 km/h | 7.08 | ±0.15 | pass |
| `idm-ring-22-speed-sd` | 3.7 km/h | 3.83 | ±0.15 | pass |
| `idm-ring-22-equilibrium-speed` | 7.8 km/h | 7.77 | ±0.05 | pass |

"Seed 1" does not name the same draw in both. The calculator draws its offsets from
Python's Mersenne Twister (`random.Random(1).uniform`). The engine draws them from
SplitMix64.

## The failure is the draw, not the model

The `ring-seeds` example in this repo replays the calculator's exact offsets, regenerated
with Python's `random.Random(1)`. With them, the engine matches every figure the finding
prints, to the stated digit:

| | eq | mean | sd | min | max | stopped | wave |
|---|---|---|---|---|---|---|---|
| Finding, 22 cars | 7.8 | 7.1 | 3.7 | 2.1 | 12.9 | 0 | −12.7 |
| Engine, replayed draws | 7.77 | 7.06 | 3.65 | 2.11 | 12.87 | 0 | −12.68 |
| Finding, 23 cars | — | — | — | — | — | — | −13.0 |
| Engine, replayed draws | 6.75 | 6.11 | 3.62 | 1.20 | 11.87 | 0 | −13.04 |

So the engine runs the same model as the calculator. The fixtures fail because the figures
belong to one draw.

## How far the figures move with the draw

The same scenario was run with SplitMix64 seeds 1–20, Table I and 22 cars (km/h):

| | range over 20 seeds | the finding |
|---|---|---|
| wave speed | −12.7 to −14.2 | −12.7 (11.2–13.7 across lengths and perturbation sizes) |
| min speed | 0.00 to 1.85 | 2.1 |
| max speed | 14.1 to 18.8 | 12.9 |
| speed sd | 3.7 to 6.7 | 3.7 |
| cars stopped (< 1 km/h) | 0 in 7 seeds; 2–8 in 13 | 0 |

Run longer, the seeds sort into two states that persist, not one:

| | sd | min | max | stopped | wave |
|---|---|---|---|---|---|
| State A, e.g. the calculator's draw, seeds 1, 3, 4, 8 (7200 s) | 3.65 | 2.15 | 12.7 | 0 | −12.8 to −13.4 |
| State B, e.g. seeds 2, 5, 6, 7 (3600 s and 7200 s) | 6.69 | 0.00 | 18.8 | 8 | −13.61 |

The 23-car ring is mostly in state A, but seed 11 reaches a jam with 9 cars stopped.

## What this does and does not touch

- **It does not touch** the finding's main point. Table I misses Sugiyama's cruise speed
  (7.8 against about 30 km/h) and wave speed (−12.7 to −14.2 against about −20) in every draw
  tried. Its fastest car never reaches 35–45 km/h (at most 18.8).
- **It does touch** "No car stops" and the label's "without stopping cars". In state B, eight
  cars stop, which is inside the IDM node's 3–8 band. That leaves one fewer quantity that
  Table I fails to reproduce.
- **It also touches** the reference figures as test targets. Min speed, max speed, sd and the
  stopped count are properties of state A. A reimplementation that does not reproduce
  Python's generator cannot hit them.

## What would settle it

Any one of the following:
- the calculator reports each figure as a distribution over many draws, or as one figure
  per state with the share of draws reaching each;
- the finding states that its figures are for state A, and how many draws reach it;
- the finding records its offsets explicitly, so that "seed 1" stops being specific to one
  implementation.

## Engine side, meanwhile

The fixtures stay as recorded failures in `conformance/baseline.toml`. The engine does not
switch its generator to match Python's. That would make the fixtures pass without removing
the draw dependence.
