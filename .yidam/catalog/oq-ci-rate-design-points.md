---
name: "Draft open question on the design points of civic-infrastructure's rate lines"
description: The engine's draft open question for civic-infrastructure asking for one field on each revenue-rate line that carries the design points its source prints beside the rate, the rate's split, the PAYGo portion and its lane-miles, the Charter's cap, the billed average and winter volumes and the fixed revenue target, which would retire six comparator defaults and the one use the game plays by.
type: document
location:
  - kind: file
    value: docs/open-questions/civic-infrastructure-rate-design-points.md
---

Read at its first commit, 06d269ab. It gathers what four earlier drafts asked for piecemeal, the
debt service draft's question 3, the revenue draft's questions 2 and 5 and the outstanding
draft's item 8, with the fixed revenue target and the Charter's cap no draft asked for, into one
question to civic-infrastructure at 9db9476: would the corpus export, on each revenue-rate
line, the design points its source prints beside the rate, each as a keyed value with its unit,
year, tier and span. It names the figures: the general operating and debt service parts of the
ad-valorem rate, the PAYGo portion and the Charter's cap in dollars per $100, the lane-miles the
portion's ceiling is spread over, the billed average and billed winter volumes of the
residential volume line, 10.09 and 6.00 CCF a month, and the service charge line's 30 percent
target. It says the engine's half comes first, since city-engine's pack schema gives a revenue
line a value, values by key or block, a unit, a year note, a tier, a source and a scope and no
field for a design point, so the draft waits on the schema as traffic-design's ft/s and mph
items do. It lists what the field would close, the six comparator defaults property-tax-rate-split,
property-tax-rate-cap, street-paygo-rate, street-paygo-per-lane-mile, water-indoor-use-per-account
and water-fixed-revenue-share and the water-use-per-account the game plays by, and what it
would not: a borrowing rate, term and debt stock, the portion's street spend, how a
master-metered building is billed and ENR's 2023 to 2025 averages, claims the corpus does not
hold rather than fields it lacks; quarterly-index-year has no gap and asks nothing. Its engine
evidence reads the four probes together at bb72f4ab: the game's city lands on the same side of
every comparator, 107.5% of the levy to debt service against Fort Worth's 21.9% of the rate,
0.1090 and 0.0769 per $100 on streets against the portion's 0.0725 and 22.5 and 11.1 thousand a
lane-mile against the ceiling's 10, a 34.0% fixed share against 30 percent and a ring 30.2%
dearer by the NHCCI, and it reads the three levy comparators to one cause, a ring of 14,172.7
thousand that is 4.9 years of the whole levy repaid with no term over a base of 1,560
dwellings, while the fixed share and the index measure other things. city-engine wrote nothing
to civic-infrastructure; its status says it is drafted and not yet carried over.

Re-read at 3e810dea. Its status now says the engine half is done: the field exists from
city-engine ca8bf504, design_points on a revenue line, and from e6ba169b the binding refuses each
default the day a line carries a point read from its node; ready to carry over, not yet carried
over. The paragraph that said the engine's half comes first describes the field as the schema
holds it, key, value, unit, year, tier and source, the units a point may be in on each of the
three lines, that a point's tier and source are its own, what the loader refuses, and that which
fields of the rate nodes hold the figures as values is the corpus's to decide; a second paragraph
says what the binding does when the field is filled. The engine evidence is unchanged.
