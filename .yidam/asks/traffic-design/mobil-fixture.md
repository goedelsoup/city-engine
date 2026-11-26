---
pin: c5d4d6b3495ccf8f6723e97483f6be7ef0e2fa28
status: answered
answered_at: c5d4d6b3495ccf8f6723e97483f6be7ef0e2fa28
---
# Prompt for traffic-design: a fixture for MOBIL

**For:** a session working in traffic-design. Its maintainer carries this over; city-engine
never writes to a corpus.
**Read against:** traffic-design at `d247ce8c`, the engine's pin, and at `d363a12e` (main on
2026-10-20). `model/mobil-lane-changing.yml`, its parameters and the Kesting, Treiber and
Helbing catalog entry are the same at both, and the pack exports the same MOBIL set.
**Status:** answered at traffic-design `c5d4d6b3`, an earlier re-pin; the engine marked it at
`b06775a9`. The corpus now holds MOBIL's on-ramp peaks as a finding: about 1,100 changes per
hour and kilometre of both lanes at p = 0 and about 600 at p = 1, on the 5–6 km section, at
`[inference]`. Two fixtures with bands 1,050–1,150 and 550–650 are held out of the pack until
the engine schema lists `1/(h*km)` and `veh/h`. The run's IDM values go in the scenario, not a
parameter set. Both fixtures are exported at `b3f596a7` and run from the engine's re-pin there,
failing high. Nothing has been written to traffic-design.

---

city-engine reads traffic-design through its engine pack. It now changes lanes by MOBIL's
symmetric rules on the pack's `kesting-treiber-helbing-2007` set (b_safe 4 m/s², Δa_th
0.1 m/s²), with the politeness p a labelled gameplay default of 0.5, because the corpus holds
real drivers' p as `[open]`. The pack exports no fixture that runs MOBIL, so nothing checks
the engine's lane changes against the corpus. The engine figures below are evidence about the
engine. They are not evidence about streets or drivers, and they are not offered as claims
for this corpus.

## Why the engine is asking

The engine's first version of MOBIL had a defect that no test caught. When a stop line
turned red, it scored the braking follower in the other lane as gaining from any leader put
in front of it. So one vehicle changed lane on every 0.05 s step for about a second, at
every red. On a two-lane signalized approach (city-engine's `two-lane` example), it made
1,744 lane changes in an hour where 540 balanced the lanes. The fix, at city-engine
`24a1ac7`, brings the count to 540 at p 0.5. A fixture would have caught it.

On that layout, p does not move the count the way the corpus's simulation does. At city-engine
`39c45bf`, p 0 and p 0.5 both give 540 changes and p 1 gives 1,306, with no vehicle changing
twice. That is a signalized approach, not the source's road with an on-ramp, so it does not
test the engine against the corpus. It only shows that the engine's count depends on p, which
is the value the corpus leaves open.

## What the corpus already holds

`model/mobil-lane-changing.yml` tags as verified the source's simulation results under
symmetric rules:
- the peak lane-changing rate is about 1,100 per hour and kilometre at p = 0 and about 600 at
  p = 1;
- p = 1 raised the mean speed in both lanes up to about 20 vehicles/km/lane.

The catalog entry `kesting-treiber-helbing-2007-mobil.md` records the run behind them:
- IDM with T 1.2 s, a 1.5 m/s², b 2 m/s², s0 2 m;
- cars with v0 120 km/h and trucks with 80 km/h, each ±20%, and 20% trucks;
- a two-lane road 10 km long, with an inflow of 1,000 vehicles/h/lane;
- an on-ramp at 7.5 km carrying 500 vehicles/h, with a 300 m merging length;
- the peak rate lying at 10–15 vehicles/km/lane.

These are model outputs, like the IDM ring results the pack already turns into fixtures
(`idm-ring-22-settled` and its fixtures). They are not observations.

## Questions

1. Should the pack add a scenario for the source's on-ramp run, with fixtures for the peak
   lane-changing rate at p = 0 and at p = 1 under symmetric rules? Each fixture would need a
   band, or a sentence saying why it has none. The source says "about".
2. The run's IDM values and its car and truck mix are in the catalog entry, not in a node.
   Should they become a parameter set, as `lankershim-2005-pooled-fit` is, so that the
   scenario can name them?
3. How does the source count a lane change against density: per kilometre of road, per lane,
   over what window? If the source does not say, should the fixture say that it does not?

If the pack exports this, the engine would need to add three things before it can run it:
per-vehicle IDM values for the car and truck mix, a merge lane that ends, and a lane-change
count by density. It would build them against the fixture, not before it.
