---
name: city-engine politeness probe
description: An example that runs the starter city on the lens with MOBIL's politeness set by P and prints what micro's vehicles did, to see what the engine's output leans on that gameplay default.
type: report
location:
  - kind: file
    value: crates/game/examples/polite-probe.rs
---

Run with `[P=p] cargo run --release -p game --example polite-probe -- [minutes]`. "The game's p
is a gameplay default; this sweeps it over the 0–1 range its sources ran to see what the
engine's output leans on it, not to choose it." "A probe; output is evidence about the engine,
never about cities." It sets `MicroDefaults::mobil`'s politeness before the game is built,
leaving every other default as loaded, and prints micro's log at the end: "took on", "left"
(exited and handed off), "lane changes", "for a route", "missed turns", "smallest gap",
"hardest braking", and the "mean speed of those that left", their metres over their seconds.

At ebdd87d, sim-core as at 553193a, START=17 SEED=1 over 60 minutes gave "60 min at p = 0.5:
took on 3849, left 3633; lane changes 6506, for a route 3514; missed turns 135; smallest gap
2.13 m, hardest braking 18.28 m/s²; mean speed of those that left 3.70 m/s", its missed turns
the miss probe's at the same seed and hour.

Over 60 minutes with walkers and SEED 1 to 36, at P 0, 0.25, 0.5, 0.75 and 1, the means over
the seeds were, from 17:00: took on 3,849 at every p; left 3,640.7, 3,640.3, 3,636.9, 3,637.8
and 3,638.5; lane changes 6,234.2, 6,392.3, 6,558.1, 6,796.5 and 6,861.6; for a route 3,558.7,
3,539.0, 3,534.0, 3,530.1 and 3,517.0; missed turns 159.0, 167.9, 164.3, 166.1 and 167.3;
smallest gap 2.15, 2.14, 2.14, 2.14 and 2.13 m, its least over the seeds 2.12, 2.12, 2.12, 2.08
and 2.01 m; hardest braking 23.05, 23.86, 23.72, 23.96 and 23.93 m/s², its most 29.64 at every
p; mean speed 3.55, 3.54, 3.52, 3.52 and 3.52 m/s. From 07:00: took on 3,000 at every p; left
2,863.6, 2,862.5, 2,862.0, 2,861.9 and 2,861.4; lane changes 4,723.0, 4,895.0, 5,031.8, 5,182.8
and 5,234.6; for a route 2,839.0, 2,844.7, 2,841.4, 2,841.4 and 2,844.4; missed turns 59.3,
62.1, 62.3, 62.3 and 63.4; smallest gap 2.16, 2.16, 2.17, 2.16 and 2.15 m; hardest braking
22.08, 21.99, 22.51, 22.51 and 22.51 m/s², its most 29.64 at every p; mean speed 4.04, 4.02,
4.01, 4.01 and 4.01 m/s.

Paired by seed against p = 0.5, mean difference ± its standard error over the 36 seeds: from
17:00, p = 0 gave lane changes −324.0 ± 12.9, for a route +24.7 ± 8.5, missed turns −5.3 ±
4.0, left +3.8 ± 3.1, mean speed +0.03 ± 0.02 m/s; p = 1 gave lane changes +303.5 ± 6.8, for a
route −17.0 ± 5.4, missed turns +2.9 ± 1.7, left +1.5 ± 1.0, mean speed −0.00 ± 0.01 m/s. From
07:00, p = 0 gave lane changes −308.8 ± 9.4, for a route −2.4 ± 5.2, missed turns −3.0 ± 0.5,
left +1.6 ± 0.8, mean speed +0.04 ± 0.01 m/s; p = 1 gave lane changes +202.8 ± 5.9, for a route
+3.0 ± 4.7, missed turns +1.1 ± 1.0, left −0.6 ± 0.5, mean speed +0.00 ± 0.00 m/s.
