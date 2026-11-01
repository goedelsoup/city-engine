---
name: city-engine green probe
description: An example that feeds one signalized lane on the game's micro and meso defaults and prints the vehicles each lets out per cycle for several greens, and the time each takes a vehicle at a steady arrival.
type: report
location:
  - kind: file
    value: crates/game/examples/green-probe.rs
---

Run with `cargo run --release -p game --example green-probe`, read at commit 07342af. One lane,
a 200 m approach and a 200 m exit, a fixed-time line with a 90 s cycle and a 5 s amber. Fed a
vehicle a second, over cycles 3 to 23 it printed "meso capacity 0.536 veh/s per lane at 13.0
m/s" and, per cycle, micro against meso: green 6 s 4.00 and 4.62, 8 s 5.00 and 5.75, 10 s 7.00
and 6.86, 12 s 8.00 and 7.95, 15 s 10.00 and 9.59, 25 s 16.00 and 14.99, 40 s 24.00 and 23.05.
With DETAIL, on an 8 s green micro's vehicles cross 1.30 s after the green at 5.0 m/s, then at
3.50 s at 8.6, 5.35 s at 10.8, 7.10 s at 12.3 and 8.75 s at 13.1 on the amber; the sixth, still
accelerating, stops. Micro's queue discharges at about 1.75 s a vehicle against meso's 1.87 s.
The mean seconds a vehicle over the two links, micro against meso, over 200 cycles: with no line,
one every 8.3 s, 20.1 and 20.1; green 25 s, one every 8.3 s, 48.8 and 48.0, every 29.3 s, 43.6 and
42.2; green 8 s, every 87.1 s, 56.2 and 54.2, every 41.3 s, 57.6 and 55.4, every 29.3 s, 59.0
and 56.4, every 23.7 s, 59.7 and 57.1; green 12 s, every 29.3 s, 54.9 and 52.7. Headways that divide the
cycle were left out: every vehicle then meets the line at the same point in the
cycle and the delay swings by up to 15 s with that point. Its output is evidence about the
engine, never about cities.
Re-run at 4e28d95, meso charging each start by the gameplay default meso-start-up. The vehicles
per cycle are unchanged. The mean seconds a vehicle, micro against meso: with no line, one every
8.3 s, 20.1 and 20.1; green 25 s, one every 8.3 s, 48.8 and 50.7, every 29.3 s, 43.6 and 44.0;
green 8 s, every 87.1 s, 56.2 and 54.7, every 41.3 s, 57.6 and 57.5, every 29.3 s, 59.0 and
59.2, every 23.7 s, 59.7 and 60.0; green 12 s, every 29.3 s, 54.9 and 55.4. With NOSTART the
figures are those read at 07342af. Its output is evidence about the engine, never about cities.
At b5594b6 SWEEP runs greens from 5 to 14 s by half seconds. With meso as at 8d30388, judging
the amber at the speed at capacity, micro let out 3 vehicles a cycle at 5 s, 4 from 5.5 to 6.5,
5 from 7 to 8, 6 from 8.5 to 9.5, 7 from 10 to 11, 8 from 11.5 to 12.5 and 9 from 13 to 14,
and meso 4.04 at 5 s rising evenly to 9.04 at 14 s: "mean shortfall +0.256 vehicles a cycle
over 19 greens", +0.53 a cycle over the greens from 5 to 9.5 s and −0.04 over those from 10 to
14 s. At b5594b6, meso judging a queue still leaving on its curve's wave, micro's counts are the
same and meso's 3.47 at 5 s, 5.56 at 8 s, 6.74 at 10 s and 8.96 at 14 s: "mean shortfall +0.042
vehicles a cycle over 19 greens", +0.21 over the greens from 5 to 9.5 s and −0.15 over those
from 10 to 14 s. Over the fixed greens meso lets out 4.17 at 6 s, 5.56 at 8, 6.74 at 10, 7.85
at 12, 9.51 at 15, 14.94 at 25 and 23.02 at 40, against micro's 4, 5, 7, 8, 10, 16 and 24. The
mean seconds a vehicle are those read at 4e28d95. Its output is evidence about the engine,
never about cities.

Run again at 70f41c1, where micro takes "Micro as the game builds it, its queue heads on the
set's free-start a; NOFREE runs every vehicle on the set's a", and SETSTART reckons meso's
start-up "at the set's a, as the game did before micro's queue heads took the free-start a".
With the heads on 1.9 m/s² and meso charging at the set's a, micro lets out 3, 4, 6, 7, 9, 15
and 23 a cycle at the fixed greens, one fewer than before at each, and SWEEP gives a mean
shortfall of +0.990 vehicles a cycle over 19 greens, against +0.042 under NOFREE. At 8 s greens
micro takes +3.4 to +5.9 s a vehicle longer than meso, where it took −0.3 to +1.5 s; at a 25 s
green, +0.3 and +1.7 s. With meso's start-up at the free-start a, the default from 9658a63, the
vehicles a cycle are unchanged and micro takes +0.7 to +1.0 s longer at 8 s greens, +5.3 s
with one vehicle every 87.1 s, and −2.6 and −0.4 s at a 25 s green.

Run again at 22f364d, where "Meso holds a queue back for its slower head by the game's
default; NOLAG runs it without". Micro's counts are unchanged; meso lets out 3.37 a cycle at a
6 s green, 4.65 at 8, 5.93 at 10, 7.01 at 12, 8.63 at 15, 14.01 at 25 and 22.05 at 40, and
SWEEP gives a mean shortfall of +0.146 vehicles a cycle over 19 greens, against +0.990 under
NOLAG. Micro is short by 0.69 and 1.20 s of meso's capacity at 6 and 8 s greens and ahead by
0.70, 1.85 and 1.76 s at 15, 25 and 40 s. Run with NOFREE and SETSTART, every car on the
set's a, micro lets out 4, 5, 7, 8, 10, 16 and 24 against meso's 4.17, 5.56, 6.74, 7.85, 9.51,
14.94 and 23.02, ahead by 0.92, 1.98 and 1.84 s at 15, 25 and 40 s. The mean seconds a
vehicle move by 0.1 s at most.

Run again at eca0d98, which adds "HEADLAG=standing or rising as the probes' head-lag switch has
it". The game's lag gives the counts recorded at 22f364d. HEADLAG=standing: meso lets out 3.05 a
cycle at a 6 s green, 4.36 at 8, 5.69 at 10, 6.78 at 12, 8.41 at 15, 13.80 at 25 and 21.85 at 40,
micro short by 0.10 and 0.68 s of meso's capacity at 6 and 8 s and ahead by 0.59, 0.40, 1.10,
2.24 and 2.15 s at 10, 12, 15, 25 and 40 s; SWEEP gives a mean shortfall of −0.117 vehicles a
cycle over 19 greens. HEADLAG=rising: 2.94, 4.33, 5.72, 6.86, 8.49, 13.88 and 21.93, SWEEP
−0.120. At a 25 s green with one vehicle every 8.3 s meso takes 54.6 s a vehicle under standing
against 53.6 under the game's lag, micro 51.0.
