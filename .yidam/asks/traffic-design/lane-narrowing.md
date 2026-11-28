---
pin: 7df02bdad0414150cc0df77eea7a03c457bb75dc
status: answered
answered_at: 7df02bdad0414150cc0df77eea7a03c457bb75dc
---
# Prompt for traffic-design: what a narrowing a driver feels does to speed, and whether works are one

**For:** a session working in traffic-design. Its maintainer carries this over; city-engine
never writes to a corpus.
**Read against:** traffic-design at `0460b914`: `mechanism/lane-narrowing-speed-reduction.yml`,
revised at `dda71cf9`, `behavior/speed-choice.yml`, `context/active-work-zone.yml` and
`design-element/choker.yml`. The engine's pack pin is `ee5badb4`, which predates the revision;
city-engine at `b5cfdb6f` for the `narrowing-speed-probe` example.
**Status:** answered at traffic-design `7df02bda`, re-pinned in city-engine's repin-asks-answers Extraction (`0bed7112`): declined and held open. `mechanism/lane-narrowing-speed-reduction.yml` says the only narrowing with both a mean and an 85th-percentile fall is rumble strips on rural approaches, so no fall is held for a city lane narrowed by kerbs, cones or parked cars, and none is exported as an effect; `behavior/speed-choice.yml` says the limit cuts report falls in the mean, so the fall as a share of a driver's excess is open. The engine narrows no street.

**Status before this pin:** draft, not carried over.

**Re-read** at traffic-design `615c32e`, its main, in city-engine's asks-refresh Assessment: since
`0460b914` the corpus revised the road surface, dust storm, footway gradient and walking distance
nodes and none this draft names, and every figure it quotes stands at the main. Its four questions
stand. Question 4 may cite the sentence already in `behavior/speed-choice.yml` at the pin, that a
limit moves speed by a seventh to a third of its cut when only the sign changes. The engine's pack
is still the one at `ee5badb4`. Not yet carried over.

---

The lane-narrowing mechanism's standing now holds, at `[inference]`, that a narrowing bounded
by something a driver feels or must steer around lowers speed a few mph, 4.5 mph at the 85th
percentile with rumble strips and 1–4 mph at kerbed chokers, and that lane width on its own is
not shown to set speed. Ewing's 2.6 mph over 7 narrowings is held `[verified]` beside them. The
pack exports none of it, so city-engine reads the four figures around the pack as gameplay
defaults of the unexported kind, each with its node, verbatim span and tier, and refuses each the
day a set in the pack carries it from the node. Nothing in play reads them. The figures below are
engine output, evidence about the engine and not claims about streets.

## What the engine does

A driver's desired speed in the engine is the car set's v0, lowered only by a bend's cap or a
speed limit: drivers give up 40% of their desired speed's excess over a limit. No desired speed
reads the lane width, which sets street widths, crossings and asphalt only, so the engine agrees
with "lane width on its own is not shown to set speed" by omission. Its works, which keep one
through lane fewer each way on every link they meet while a street is built, leave every desired
speed as it was: 32 links, 6,400 lane-metres closed, none slower.

## The falls run in the starter city

The probe takes each fall off the cars' free 71.96 km/h (44.7 mph) on the 44 of 80 links beside
the starter city's homes, as a limit with a share of one, and runs a weekday. Beside them, the
corpus's own comparison: those streets signed 20 mph in a city signed 30, at the engine's share.

| Narrowed beside homes | car v0, km/h | fall, mph | heavy v0, km/h | veh-km beside homes | veh-km on the rest | vehicle trips |
|---|---|---|---|---|---|---|
| none | 71.96 | 0 | 48.00 | 14,908 | 16,393 | 42,122 |
| chokers' least, 1.0 mph | 70.35 | 1.00 | 48.00 | 14,866 | 16,435 | 42,121 |
| Ewing's narrowings, 2.6 mph | 67.78 | 2.60 | 48.00 | 14,822 | 16,478 | 42,120 |
| chokers' most, 4.0 mph | 65.53 | 4.00 | 48.00 | 14,782 | 16,517 | 42,119 |
| rumble strips, 4.5 mph | 64.72 | 4.50 | 48.00 | 14,773 | 16,525 | 42,119 |
| city signed 30 mph | 62.49 | 5.89 | 48.00 | 14,900 | 16,379 | 42,092 |
| homes 20 mph, city 30 | 56.05 | 9.89 | 41.67 | 14,758 | 16,518 | 42,088 |

The largest felt fall moves 0.9% of the homes' streets' traffic onto the rest. The 20-in-30 cut
takes 4.0 mph off the cars beside homes, at the top of the felt narrowings' range and above
speed-choice's 1.3–3.4 mph for a 10 mph cut, because the engine's cars want 44.7 mph, far above
both limits, where Wales's main roads ran 28.5 mph under a 30 limit before the cut.

## Questions

1. **An effect of a narrowing.** Once the reading settles, could the pack carry the felt falls as
   an effect on speed by form of narrowing — rumble strips, kerbed chokers, Ewing's narrowings,
   chicanes' 3–9 mph — each with its tier and the speed it is measured at? A painted or coloured
   narrowing would carry none. The engine would read it the day it is exported and delete its
   four defaults.
2. **Works as a narrowing.** `context/active-work-zone.yml` says speeds dropped where lanes were
   reduced or narrowed with no shoulder, on freeways, and that how urban work zones change
   movement is `[open]`. Is a closed lane behind cones or barriers on a city street a narrowing a
   driver feels in the mechanism's sense, and is there a fall the engine's works could take? Today
   they take none.
3. **The 85th percentile and a mean.** Every fall here is at the 85th percentile, and the rumble
   strips' mean fell 3.5 mph against 4.5. The engine's desired speed is each driver's v0, one per
   car set. Should a fall taken off a desired speed use the mean's figure where the source gives
   one?
4. **A limit cut's fall and where traffic starts.** speed-choice's 1.3–3.4 mph for a 10 mph cut
   comes from roads running near or under the old limit. Does it say anything for traffic well
   above both limits, or is the fall there an open question the corpus would mark?

city-engine keeps its streets unnarrowed and its works at full speed meanwhile.
