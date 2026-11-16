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

Re-read at 42ff052b. Its status now says that at civic-infrastructure d58fb2c, answering a later
prompt given inline, the corpus decided "the costs stay out until the schema carries money with
its price year and the cost's scope". It would then carry each lifecycle-cost line "with its
year in the unit, its `cost_basis` quoted verbatim as scope", its tier capped at the inference
tag where the price year is itself a reading, and HERS's area sizes, Fort Worth's diameter bands
and Philadelphia's distribution and transmission mains "as values by key, not as ranges". It
holds no deflator, and would bring Maryland's layer prices in first, then HERS's six urban costs,
FDOT's U18 estimate and the mains. The status says city-engine's schema carries that shape from
07cdbe3, "a money unit naming its year, as `USD2002/lane-mi*in` or `1000 USD2008/lane-mi`, and
a cost section whose every line needs its scope and may give values by key."

Re-read at 3dd96de1. The status adds, after the overlay thicknesses staying out for want of an
inch unit, that from city-engine 8ba96f4c the engine reads the six around the pack as gameplay
defaults, for a probe and nothing in play. The questions are unchanged.

Re-read at 0b082d7d. The status's note on the overlay thicknesses adds that the schema holds the
inch from city-engine 7f56928c and that the thickness draft asks the corpus to map it. The
questions are unchanged.
