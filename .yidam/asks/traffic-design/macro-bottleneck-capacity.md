---
pin: ee06a8d377bb11ce44e1f439df4dc2138ab98c39
status: superseded
superseded_by: pack-requests
---
# Draft [open]: what specific flow should a level bottleneck's capacity use?

**For:** traffic-design, `model/weidmann-speed-density-function.yml` and
`mechanism/egress-width-bottleneck.yml` (at `ee06a8d`)
**Status:** superseded. traffic-design took this up itself before the engine's pin, `7e9369449cd9`; what remains is in [traffic-design-pack-requests.md](pack-requests.md). Nothing has been written to traffic-design.

## Proposed sentence

> The corpus holds four specific flows that could set the capacity of a level bottleneck
> 0.8–1.2 m wide:
> - Weidmann's peak, 1.225 P/(m·s);
> - the literature values Weidmann cites, 1.4–1.5;
> - the Jülich N = 60 laboratory flows, 1.61–1.97;
> - the handbook capacities, 0.78–1.60 at 1.0 m.
>
> Which of these, if any, a macroscopic capacity for unpressed everyday crowds should use is
> [open]. So is whether Weidmann's peak is a lower bound on it.

## What failed

The macro tier takes a bottleneck's capacity to be the peak specific flow of the
speed–density relation times its width. That is the engine's modelling choice, the usual
fundamental-diagram reading, and not a corpus claim. Weidmann's curve is the only one the
corpus exports, so the macro capacity is 1.225 P/(m·s) at every width:

| Fixture | Seyfried, N = 60 | Engine | Gap | Tolerance (harness rule) | Verdict |
|---|---|---|---|---|---|
| `seyfried-n60-specific-flow-0-8` | 1.61 | 1.225 | −23.9% | ±10% | FAIL |
| `seyfried-n60-specific-flow-0-9` | 1.86 | 1.225 | −34.1% | ±10% | FAIL |
| `seyfried-n60-specific-flow-1-0` | 1.90 | 1.225 | −35.5% | ±10% | FAIL |
| `seyfried-n60-specific-flow-1-1` | 1.93 | 1.225 | −36.5% | ±10% | FAIL |
| `seyfried-n60-specific-flow-1-2` | 1.97 | 1.225 | −37.8% | ±10% | FAIL |
| `seyfried-flow-width-slope` | 1.9 | 1.225 | −35.5% | ±10% | FAIL |

The ±10% is a harness rule (`seyfried-flow-tolerance`), not a corpus claim. Changing it does
not change any verdict: the smallest gap is 24%.

The engine's Weidmann figures are right. Peak 1.225 at 1.75 P/m² and 0.70 m/s, and 0.81 m/s
at 1.5 P/m², all pass their derivation fixtures. The failure is in using that peak as
capacity.

## What the corpus already says, and what it lacks

- The Weidmann node says the peak is "rather low" against literature values of 1.4–1.5. It
  says the curve's peak sits at lower density than one-way laboratory data, because its
  sources mix one-way and two-way streams `[inference]`. It also says the curve is "no bound
  on what a pushed crowd does".
- The bottleneck finding says laboratory values "cannot simply be used for design
  recommendations". It says the handbook capacities at 1.0 m are 16–59% below the measured
  1.90, and that this choice changes an evacuation time by up to about 2.4×.
- The bottleneck mechanism says flow is "effective width times a specific flow"
  `[inference]`, but not which specific flow.

So the corpus explains why the figures differ but holds no claim on which one a capacity
model should use, or under what conditions. Its gap is the model linking width to capacity.

## Why the engine needs an answer

Pedestrian link and doorway capacity sets queueing at stations, stadium exits and
crossings. At 1.0 m, the choice between 1.225 and 1.90 is a 55% difference in capacity.
Until the corpus settles it, the engine keeps 1.225, the only figure it can derive from an
exported model. The failures stay recorded in `conformance/baseline.toml`. If gameplay needs
a different figure, it will go in `gameplay-defaults.toml`, labelled as a default.

## What would settle it

Either of these would let the engine adopt a corpus value:
- a model node, or a finding, that states a capacity specific flow for level bottlenecks,
  with the population, motivation and initial density it holds for;
- a finding that one-way laboratory peaks, rather than Weidmann's mixed-stream peak, are the
  right basis for unpressed one-way flow, with a stated discount for everyday crowds.
