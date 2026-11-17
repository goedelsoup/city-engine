---
name: land-use-activity's trip-rate and screen omissions
description: What land-use-activity's engine-pack capability left out for units the engine's schema did not list, and the capability's unit table, read in the sibling corpus at the engine's pin.
type: dataset
location:
  - kind: file
    value: ../land-use-activity/.yidam/computed/engine-pack-omissions.yml
---

Read at land-use-activity 54799133, the engine's pin, with `git show`, and nothing written,
together with the `UNITS` table in `.yidam/capabilities/engine-pack.py`, the ITE average-rate
and Clifton 2015 model nodes, and the parameter nodes named. 44 parameters are left out for
"has no engine unit". 27 are Clifton's intercepts and land-use coefficients, nine models of
three each, in "vehicles per 1000 sq. ft. area"; the Clifton nodes say "Table 9 writes no unit
for the coefficient" and give that unit at `[inference]`, with no floor-area basis. Nine are
Clifton's built-environment coefficients, in that unit "per unit of" a measure. Three are ITE
average rates: `r_210_weekday_daily` 9.43 "vehicle trip ends per dwelling unit",
`r_710_weekday_pm_peak` 1.44 "vehicle trip ends per 1,000 sq ft GFA", and
`r_820_weekday_pm_peak` 3.4 "vehicle trip ends per 1,000 sq ft GLA". Three are NCHRP 684
screens, in "acres", "sq ft" and "land uses", and two NCHRP 758 screens, in "minutes" and
"hours a day". The ITE model's formulation is "T = r × X, where r is the average rate for the
land use, period and setting, and X the site's intensity in that land use's unit". The
capability maps a corpus unit to an engine unit only through its `UNITS` table.

Read again at city-engine 19fac922, at the pin f4f05c166a0634ce, for the unit-series census. Its
input commit is f966ab04. It exports 9 models, 29 sets, 648 parameters, 5 scenarios, 6 fixtures
and 8 effects, omits no model, and omits 45 parameters, every one for a unit: 27 of Clifton's
intercepts and land-use coefficients in "vehicles per 1000 sq. ft. area", nine of its
built-environment slopes in that unit "per unit of" a measure, and nine ITE rates, three each in
"vehicle trip ends per employee", "per student" and "per vehicle fueling position". The three
rates per dwelling, per 1,000 sq ft GFA and per GLA, and the NCHRP screens, read out at 54799133
are no longer among them. The engine's schema lists none of the 45's units, and the `UNITS`
table's comment at the pin says the leaving out is the corpus's own: "Vehicles per 1000 sq. ft.
area, whose area Clifton et al. do not name with the rate, its per-measure slopes, and trip ends
per employee, student or fueling position have none, and are left out."
