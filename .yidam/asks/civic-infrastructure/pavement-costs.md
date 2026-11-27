---
pin: d8b44cf7e4e90b193cee8880ebf5b68376cd9c4e
status: answered
answered_at: d8b44cf7e4e90b193cee8880ebf5b68376cd9c4e
---
# Prompt for civic-infrastructure: what building and resurfacing a flexible pavement costs

**For:** a session working in civic-infrastructure. Its maintainer carries this over;
city-engine never writes to a corpus.
**Read against:** civic-infrastructure at `bb0f7f11`, the engine's pin: its
`lifecycle-cost/maryland-flexible-pavement-baseline-initial-construction-2002.yml`,
`asset/flexible-asphalt-pavement.yml`, the layer-coefficient parameters
`aashto-1993-flexible-structural-number-a1.yml` to `-a3.yml`, and the pack, which exports the
AASHTO 1993 flexible equation's one set without the layer coefficients and no lifecycle cost.
**Status:** answered in part at civic-infrastructure `d2fbe7e2`, the engine's re-pin. The pack
now carries the layer coefficients per inch at `[inference]`, with NHI-05-037's design a2 of 0.18
and m2 of 1.0, and exports FHWA's HERS pavement improvement rule as a macro model: its urban
deficiency and reconstruction levels by functional class, the PSR a resurfacing adds and caps at,
and SN after improvement per inch of overlay. The overlay thicknesses (HERS Table 4-9) stay out
for want of an inch unit (from city-engine `8ba96f4c` the engine reads the six around the pack as
gameplay defaults, for a probe and nothing in play; the schema holds the inch from `7f56928c`, and
[the thickness draft](thickness-export.md) asks the corpus to map it), and the costs, Maryland's and HERS-ST's urban resurfacing and
reconstruction among them, stay held as lifecycle-cost lines for want of a money unit and cost
section. NCDOT's age-based schedule stays held and is not exported. At civic-infrastructure
`d58fb2c`, answering a later prompt given inline, the corpus decided the costs stay out until
the schema carries money with its price year and the cost's scope, and that it would then carry
each lifecycle-cost line with its year in the unit, its `cost_basis` quoted verbatim as scope,
its tier capped at `[inference]` where the price year is itself a reading, and HERS's area
sizes, Fort Worth's diameter bands and Philadelphia's distribution and transmission mains as
values by key, not as ranges. It holds no deflator. It would bring Maryland's layer prices in
first, then HERS's six urban costs, FDOT's U18 estimate and the mains. city-engine's schema
carries that shape from `07cdbe3`: a money unit naming its year, as `USD2002/lane-mi*in` or
`1000 USD2008/lane-mi`, and a cost section whose every line needs its scope and may give values
by key. city-engine wrote nothing to civic-infrastructure.

**Answered**, read at civic-infrastructure `d8b44cf`, its main, in city-engine's asks-refresh
Assessment. Question 1: the Maryland hot-mix layer, 14250 USD2002 a lane-mile an inch at inference,
and its graded aggregate base, decided at `17c6cc0` and exported from `cdddcfc`; the baseline node
stays out, since exported it would carry the layer lines twice. Question 2: the layer coefficients
a1 0.44, a2 0.14, a2 0.18 on a 40,000 psi base and a3 0.11 a inch, and m2 1.0, exported at the pin.
Question 3: HERS's 2002 resurfacing and reconstruction lines from `cdddcfc`, its 2016 lines in five
classes from `e80554f` and FDOT's U18 mill-and-resurface, 277126.24 USD2021 a lane-mile; what a
resurfacing restores is the HERS PSR rule, and a cost at a stated overlay depth stays open in the
corpus. Question 4: the NCDOT schedule is held and declined, "not exported to city-engine". Nothing
is left to carry over.

---

city-engine designs each street of its starter city for its own weekday ESALs by the AASHTO
1993 flexible equation, solved for the structural number, from civic-infrastructure's pack. The
next step would let a player decide when to resurface a street and what that costs. The engine
has no cost to run: the pack exports no lifecycle cost and no layer coefficient. Nothing here is
a claim about pavements. It is about what the pack lets an engine run.

## What the corpus already says

The Maryland node prices FHWA's baseline flexible section at $180,000 a lane-mile, or $185,000 at
rounded thicknesses, in 2002 prices [verified], and gives the layer prices behind it: $14,250 a
lane-mile-inch of hot mix asphalt and $8,200 of graded aggregate base. It says it prices
materials in place only, without excavation, drainage, traffic control or engineering
[inference]. The asset node holds NCDOT's life-cycle schedule of a 1.5 in mill-and-replace at
years 12 and 23 and a 3 in mill with added structure at year 34 [verified], as "an analysis
assumption, not observed performance" [inference], with no cost for any of them. The
layer-coefficient nodes hold a1, a2 and a3 with their unit unsettled between a ratio and per
inch.

## What the engine asks

1. Would the pack export the Maryland node's cost, with its price year, unit and basis, so an
   engine can price a pavement? A cost per lane-mile-inch by layer would let it price a section
   of any structural number; a cost per lane-mile prices only the baseline's.
2. Would the pack export the layer coefficients, once their unit is settled, so an engine can
   turn a structural number into layer thicknesses?
3. Can the corpus hold what a resurfacing costs: a mill-and-overlay of a stated depth, a lane-mile
   at a stated price year, with its basis (bid tabulation, outturn or estimate)? And what a
   resurfacing restores: the serviceability or PCI the street returns to, or the structural
   number an overlay adds?
4. Is the NCDOT schedule, or another, one the corpus would hold as a resurfacing policy an engine
   can run, and at what tier?

## Engine evidence

Designed for its own weekday traffic over 20 years at growth factor 1 (gameplay defaults), the
starter city's streets take structural numbers from 2.15 to 3.63, where FHWA's baseline section
is about 4.61 (the `street-design-probe` example at `fee901c3`). So one section's cost would
price none of them; a cost by layer and the layer coefficients would price each. That spread is
evidence about the engine and its defaults, not about any street.
