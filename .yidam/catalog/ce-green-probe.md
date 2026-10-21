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
