---
name: "Draft open question: units for Model 26W's coefficients"
description: The engine's draft open question for travel-demand on mapping 13 of Model 26W's omitted coefficients to the engine's new units.
type: document
location:
  - kind: file
    value: docs/open-questions/travel-demand-model-26w-units.md
---

Read at commit 53d87ac. It says the engine's schema lists, from 49565d1, units that fit 13 of
the 16 Model 26W coefficients travel-demand's pack leaves out at 8083c314, and tables the
mapping: `1/min` for the two travel times, `1/(min/mi)` for out-of-vehicle time over distance,
`1/(veh/worker)` for the four vehicles-per-worker terms, `1/(employees/mi^2)` for the five
employment densities, and `1/(cents/1000 dollars)` for cost by income. It says the three income
coefficients carry dollars and stay out. It asks whether the cost-by-income node's
`[inference]` that "the price year cancels" stands. Nothing in it has been written to
travel-demand.
Revised at f360c7b. It now tables the three income coefficients against `1/(1000 USD1990)`, so
it asks for all 16 to be mapped. It says an engine running the model "would need each worker's
household income in 1990 dollars, which the corpus does not hold and a scenario would bring".
It adds a third question: which value the pack should carry for `income_bike`, given the node
infers that "−0.0970 [is] a misprint".

Marked answered at commit 7501a5d, at travel-demand b85c1cc3. The pack maps 15 of the 16
coefficients; the cost-by-income node keeps "Both sums are in 1990 dollars, so the price year
cancels" at [inference]; and `income_bike` is omitted as a likely misprint rather than carried
at its printed value. Nothing has been written to travel-demand.
