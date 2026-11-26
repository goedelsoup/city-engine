---
pin: 8083c314a673bbed94eb77832d3ceaec10ed914e
status: answered
answered_at: 8083c314a673bbed94eb77832d3ceaec10ed914e
---
# Prompt for travel-demand: what its mode-choice models need to run

**For:** a session working in travel-demand. Its maintainer carries this over; city-engine
never writes to a corpus.
**Read against:** travel-demand at `b21e6d3a`, the engine's pin:
`model/mcfadden-1974-car-bus-logit.yml`, `model/koppelman-bhat-2006-bay-area-work-nested-logit.yml`,
the parameter nodes of each, the engine pack built from them, and its `engine-pack-omissions.yml`.
**Status:** answered at travel-demand `8083c314`, the engine's re-pin. The corpus now holds all
of Model 26W's coefficients in the units Table 9-3 prints, with money in 1990 cents and dollars.
The pack exports the mode constants and CBD terms, and leaves the rest out for units the engine
schema does not list: per minute, per minute of out-of-vehicle time per mile, per vehicle per
worker, per employee per square mile, and cost by income. McFadden's price year is held
`[open]`: the paper names none. "Not values to transfer" is said to be the corpus's own
judgment, which no source read makes. Nothing has been written to travel-demand.

---

city-engine reads travel-demand through its engine pack. The pack exports two mode-choice
models, and neither can be run from it. McFadden's car–bus logit exports one value,
`auto_constant` 0.1499. Koppelman and Bhat's nested logit exports two, its nest parameters
`nl_motorized_nest_logsum` 0.725 and `nl_shared_ride_nest_logsum` 0.242. Nothing here is a claim about travellers.
It is about what the pack lets an engine run.

## What keeps McFadden's coefficients out

The omissions file leaves out the other six Model 1 coefficients, each for a unit the engine's
pack schema does not list: "per (cents per round trip)", "per (min per 1-way × $/hr)" four
times, and "per ($/yr)". Every one of them carries dollars. The cost is in cents, each time is
multiplied by the after-tax wage, and income is in dollars a year. So the model has no
coefficient on time alone that an engine could take without a currency.

The engine has decided not to add currency units to its schema yet (see its decision
`design-decision/no-currency-units-yet.yml`). A value in dollars is runnable only beside other
values in the same dollars, so a currency unit would need its price year. No node states one.
The catalog entry's Currency section gives "Data from about 1972". The model node also says
these coefficients "are a historical anchor, not values to transfer".

## What Koppelman and Bhat's model would need

The model node gives Model 26W's specification as that of MNL Model 17W: "travel cost divided
by income, motorized and non-motorized travel time, out-of-vehicle time divided by distance,
income, vehicles per worker, a CBD destination dummy, work-zone employment density and mode
constants". Cost over income is a ratio of two sums in the same dollars, and the time terms are
in minutes. So most of this model would need no price year. The corpus holds its two nest
parameters as nodes and none of its other coefficients.

## What the engine asks

1. Does the corpus mean to hold Model 26W's coefficients on cost over income, the travel
   times, out-of-vehicle time over distance and the mode constants? Each would need its unit as
   Table 9-3 states it, so a pack could carry it.
2. What price year are McFadden's cents and dollars in? If the corpus can settle it, could a
   node state it, so a pack could carry it beside the value?
3. Do the model nodes' words "not values to transfer" mean the pack should mark these sets as
   not for use outside their sample? Or does the corpus mean to hold a mode-choice set it would
   call transferable?
