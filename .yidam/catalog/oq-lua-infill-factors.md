---
name: "Draft open question: NCHRP 758 for the game's land uses and period"
description: The engine's draft open question for land-use-activity on NCHRP 758's residential factors, whether its PM-peak factors hold for a weekday, and weekday-daily rates for office and retail.
type: document
location:
  - kind: file
    value: docs/open-questions/land-use-activity-infill-factors.md
---

Read at commit 2709dd6. It says the game makes each site's trips from ITE's weekday-daily rates
for LU 210, 215, 220, 221 and 130 from cea2699. It says NCHRP 758's exported factors, sets
`table-4-3` and `table-5-1`, cover only 710 and 820, that the model node calls them "the
report's PM-peak values", and that at the pin no `trip-generation-rate/` node holds a
weekday-daily rate for 710 or 820. It asks three things: whether the corpus means to hold the
report's LU 220 factors, "as it holds 710 and 820's"; whether the report gives its factors for
the weekday or only the PM peak hour; and whether the corpus means to hold ITE's weekday-daily
rates for 710 and 820. It leaves the baseline occupancy, 1.02–1.05, to an engine default, and
whether a site lies near transit to the engine. Its status is open.

Marked answered at commit 1ba9104, at land-use-activity 1e4c97d0. The `table-5-1` set carries
LU 220's factors near bus and near rail; the model node says the report gives factors only for
the a.m. and p.m. peak hours and none for a whole day; and the pack exports daily rates for
LU 710, 10.84, and 820, 37.01. Nothing has been written to land-use-activity.
