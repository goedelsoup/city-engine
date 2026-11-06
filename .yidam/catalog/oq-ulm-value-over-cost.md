---
name: "Draft open question: whether a new house's price and its construction cost cover the same thing"
description: The engine's draft open question for urban-land-markets on why the Census South price a square foot falls below NAHB's construction cost, NAHB's own sale price, which measure is the pro forma's GDV, and scopes that say what a line may be divided by.
type: document
location:
  - kind: file
    value: docs/open-questions/urban-land-markets-value-over-cost.md
---

Read at its first commit, 22c4db6f. Against urban-land-markets at 22ff2f8, it says the pack's
Census South price of 146.94 USD2024/ft^2 over NAHB's construction cost of about 162 gives about
0.91, a value below cost, while the price's note holds the builder's margin and the cost's
excludes profit, overhead, marketing, commission and finance. It asks whether the two cover the
same part of a house, whether NAHB gives a sale price or price shares, which measure is the pro
forma's GDV, and whether a scope would say when two lines may not be divided. It says the engine
has not run the pro forma at 0.91.

Its status says urban-land-markets answered at 20294f3, the engine's re-pin: the decision 91ba698
holds that the two describe different houses, NAHB's sample selling at $216.94 a square foot net
of its lot, 1.28 times the Census US average; the pack exports NAHB's sale price with its lot,
$251.34, at inference, which set over NAHB's cost gives 1.55 within one sample, and not the
ratio; and the Census line may not be set over NAHB's cost. It says the engine keeps its
gameplay default of 1.3 for the city's mean, and that development-probe grows without end at 1.5.
