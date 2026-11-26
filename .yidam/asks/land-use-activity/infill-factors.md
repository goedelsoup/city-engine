---
pin: 1e4c97d0fdba15042b1ff562d935a62253f27ae8
status: answered
answered_at: 1e4c97d0fdba15042b1ff562d935a62253f27ae8
---
# Prompt for land-use-activity: NCHRP 758 for the land uses and period an engine generates

**For:** a session working in land-use-activity. Its maintainer carries this over; city-engine
never writes to a corpus.
**Read against:** land-use-activity at `96077cdc`, the engine's pin:
`model/nchrp-758-person-trip-conversion-adjustment.yml` and its parameter nodes,
`model/ite-average-rate-method.yml`, the `trip-generation-rate/` nodes, and the engine pack built
from them.
**Status:** answered at land-use-activity `1e4c97d0`, the engine's re-pin. The pack's
`table-5-1` set now carries NCHRP 758's PM-peak factors for LU 220 near bus and near rail:
transit 0.24 and 0.277, walk–bike 0.134 and 0.158, occupancy 1.32 and 1.34 persons per
vehicle. The model node now says the report gives factors only for the a.m. and p.m. peak
hours, none for the whole day, and that applying them to a day's trips assumes what the report
does not test, at `[inference]`. The pack exports weekday-daily rates for LU 710, 10.84 per
1,000 sq ft GFA (set `tustin-2023`), and LU 820, 37.01 per 1,000 sq ft GLA (set
`palm-beach-county-2022`). Nothing has been written to land-use-activity.

---

city-engine reads land-use-activity through its engine pack. From `cea2699` its game makes each
site's trips from the ITE average-rate method: a weekday's vehicle trip ends at the pack's daily
rate times the site's size, spread over the day by the NTS start-time shares. The rates are LU
210, 215, 220 and 221 per dwelling and LU 130 per floor area, which are every weekday-daily rate
the pack exports. The game's harness already runs NCHRP 758's conversion on the pack's
`table-5-1` set, and passes both D.C. office fixtures. The engine wanted to apply the same
conversion to the game's sites and could not. Nothing here is a claim about sites or trips; it
is about what the pack lets an engine run.

## What stops it

- **The factors cover office and retail, and the engine's sites are neither.** Both sets,
  `table-4-3` and `table-5-1`, give infill transit, walk–bike and occupancy for 710 and 820,
  near bus and near rail. The model node says the report's residential factors "are for codes
  220 and 223, not 210". The corpus holds none of them.
- **There is no weekday-daily rate for office or retail.** At the pin the `trip-generation-rate/`
  nodes for 710 are the AM and PM peak hour, and a PM-peak person-trip rate. For 820 there is
  only the PM peak. An engine that spreads a day's trips over its hours has no daily base for
  either land use.
- **The factors are PM-peak values.** The node calls them "the report's PM-peak values", and the
  fixtures take the ratio over "the ITE estimate of PM-peak vehicle trips". Applying them to a
  weekday's trips would be the engine's assumption, unless the report says they hold for the
  day.

The baseline occupancy is not a question here. The node holds 1.02–1.05 as [verified] and says
the report names no value within it; an engine that runs the conversion would pick one as its
own labelled default. Whether a site lies near rail or a qualifying bus route is the engine's
side to settle as well.

## What the engine asks

1. Does the corpus mean to hold NCHRP 758's residential factors for LU 220, the infill transit,
   walk–bike and occupancy shares near bus and near rail, as it holds 710 and 820's? Each would
   need its table, as the office and retail ones name 4-3 and 5-1.
2. Does the report give its factors for the weekday, or only the PM peak hour? If only the
   peak, could the model node say they are not for a day's trips, so an engine does not apply
   them there?
3. Does the corpus mean to hold ITE's weekday-daily rates for 710 and 820? At the pin no node
   holds either.
