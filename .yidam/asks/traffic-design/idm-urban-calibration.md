---
pin: ee06a8d377bb11ce44e1f439df4dc2138ab98c39
status: superseded
superseded_by: pack-requests
---
# Draft [open]: which IDM parameters describe car-following on urban streets?

**For:** traffic-design, `model/intelligent-driver-model.yml` (at `ee06a8d`)
**Status:** superseded. traffic-design took this up itself before the engine's pin, `7e9369449cd9`; what remains is in [traffic-design-pack-requests.md](pack-requests.md). Nothing has been written to traffic-design.

## Proposed sentence

> The model's only calibrations here are Table I, for freeways, and one refit to Sugiyama's
> 230 m ring, for slow, closely spaced following. Which parameters describe following on
> urban streets, at 30–50 km/h with signals and turning traffic, is [open].

## What failed

The four Sugiyama fixtures run each IDM parameter set the pack exports on the 22- and 23-car
230 m ring. The bands come from the IDM node.

| Fixture | Band | Table I | Verdict | Ring refit ◆ | Verdict |
|---|---|---|---|---|---|
| `sugiyama-22-wave-speed` | −23 to −17 km/h | −13.86 | FAIL | −22.45 | pass |
| `sugiyama-23-wave-speed` | −23 to −17 km/h | −14.37 | FAIL | −22.45 | pass |
| `sugiyama-22-cruise-speed` | 25 to 35 km/h | 7.77 | FAIL | 25.59 | pass |
| `sugiyama-22-stopped-cars` | 3 to 8 | 0 | FAIL | 5 | pass |
| `sugiyama-22-fastest-car` | 35 to 45 km/h | 15.43 | FAIL | 39.01 | pass |

◆ The refit's v0, T, a, b and s0 are `[inference]` in the corpus.

The Table I failures are what `finding/idm-ring-table-i-simulation.yml` already reports, so
they confirm it and are not new. One qualification: whether stopped cars appear at all
depends on the draw (see
[traffic-design-idm-ring-draw-dependence.md](idm-ring-draw-dependence.md)).
The refit's figures do not depend on the draw. Seeds 1–20 all reach the same wave, with only
onset varying (335–438 s).

## Why the engine needs an answer

A city-builder's micro tier runs on urban streets. The corpus offers two IDM sets, and
neither is an urban calibration. The engine therefore picks the refit as a **gameplay
default** (`micro-idm-parameter-set` in `gameplay-defaults.toml`) and labels it as one.

The refit passes a 230 m ring with no signals, no lane changes and identical drivers.
Passing tells us only that the engine reproduces that ring. It says nothing on whether the
refit describes city traffic.

## What would settle it

A finding that fits the IDM, or rejects it, against urban trajectory data, such as
NGSIM-style arterial data or signalised-approach queue discharge, with the parameters and
their spread. Even a range for T on urban streets would let the engine replace the default
with a corpus value.
