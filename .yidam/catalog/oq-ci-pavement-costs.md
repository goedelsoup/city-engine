---
name: "Draft open question: what building and resurfacing a flexible pavement costs"
description: The engine's draft open question for civic-infrastructure on pavement construction and resurfacing costs and the layer coefficients, for the pack.
type: document
location:
  - kind: file
    value: docs/open-questions/civic-infrastructure-pavement-costs.md
---

Read at its first commit, 36ed36e. It says civic-infrastructure at bb0f7f11 holds one
flexible-pavement cost, FHWA's baseline section at Maryland 2002 prices, $180,000 a lane-mile
with layer prices of $14,250 and $8,200 a lane-mile-inch, and NCDOT's resurfacing schedule with no
cost, and that its pack exports no lifecycle cost and none of the layer coefficients a1 to a3. It
asks the pack to export the cost and the coefficients, and the corpus to hold what a
mill-and-overlay costs and restores. city-engine wrote nothing to civic-infrastructure; its
status says it is drafted and not yet carried over.

Re-read at 5ee21e9. Its status now says it is answered in part at civic-infrastructure d2fbe7e2:
the pack carries the layer coefficients per inch and exports the HERS pavement improvement rule,
while "the costs, Maryland's and HERS-ST's urban resurfacing and reconstruction among them, stay
held as lifecycle-cost lines for want of a money unit and cost section", and HERS's overlay
thicknesses stay out for want of an inch unit.
