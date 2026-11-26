---
pin: 96077cdc8cd62817f0a560df4e2764266fe752da
status: answered
answered_at: 96077cdc8cd62817f0a560df4e2764266fe752da
---
# Prompt for land-use-activity: units for its trip rates and screens

**For:** a session working in land-use-activity. Its maintainer carries this over; city-engine
never writes to a corpus.
**Read against:** land-use-activity at `54799133`, the engine's pin: its
`engine-pack-omissions.yml`, the `UNITS` table in `.yidam/capabilities/engine-pack.py`,
`model/ite-average-rate-method.yml`, `model/clifton-2015-urban-context-adjustment.yml`, and the
parameter nodes of each and of the NCHRP 684 and 758 screens.
**Status:** answered. land-use-activity's pack, re-pinned at `96077cdc`, maps the ITE rates per floor
area and per dwelling, and the NCHRP 684 and 758 screens, to the engine's units. The corpus revised Clifton's rates to per
1,000 sq ft of gross floor area (its `674a99c`), but the parameter nodes still write "vehicles
per 1000 sq. ft. area", and its decision `86e87f9` leaves them and their per-measure slopes out
of the pack. Nothing has been written to land-use-activity.

---

city-engine reads land-use-activity through its engine pack. The omissions file leaves out 44
parameters for a unit the engine's schema did not list. From `17c6271` the schema lists units
that fit most of them, each converted to SI or held as stated. Nothing here is a claim about
sites or trips. It is about what the pack lets an engine run.

## Units the capability could now map

| Unit on the node | Engine unit | Parameters |
|---|---|---|
| vehicle trip ends per 1,000 sq ft GFA | `1/(1000 ft^2 GFA)` | `r_710_weekday_pm_peak` |
| vehicle trip ends per 1,000 sq ft GLA | `1/(1000 ft^2 GLA)` | `r_820_weekday_pm_peak` |
| vehicle trip ends per dwelling unit | `1/dwelling` | `r_210_weekday_daily` |
| sq ft | `ft^2` | `screen_min_floor_area` |
| acres | `acre` | `screen_max_site_area` |
| land uses | `count` | `screen_min_uses` |
| minutes | `min` | `bus_max_headway` |
| hours a day | `h/d` | `bus_min_service_hours` |

The engine keeps GFA and GLA as two units. A rate per one area applied to a site measured in
the other gives a wrong figure with no error. The period, weekday daily or PM peak hour, is not
in the unit. It stays in the parameter's name, as the nodes already give it.

## What the engine asks

1. Clifton's 27 intercepts and land-use coefficients are stated in "vehicles per 1000 sq. ft.
   area", and each node tags that unit `[inference]`. Is the area gross floor area, as ITE
   states its rates for these land uses, or another? The engine maps a rate to a GFA or GLA
   unit only when the node says which.
2. Clifton's nine built-environment coefficients are in that unit per unit of a measure, such
   as "per unit of intersection density (number per 4047 square meters (1 acre))". The engine's
   schema has no compound units, so even with the area settled these nine stay out, and with
   them each model's β3. Should a pack carry such a coefficient with the measure's own unit
   given beside it? The engine would decide that with the corpus, not alone.
