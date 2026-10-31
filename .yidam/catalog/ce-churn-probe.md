---
name: city-engine churn probe
description: An example that runs the starter city on the lens and counts micro's lane changes as seen step by step, how many go back to the lane left, and how many a queue's head makes on its free start.
type: report
location:
  - kind: file
    value: crates/game/examples/churn-probe.rs
---

Run with `cargo run --release -p game --example churn-probe -- [minutes]`. A change "is a
vehicle on another lane of the same link than the step before. It is a reversal when the
vehicle's next change on that link takes it back to the lane it left, and that within 10 s."
Changes are split "by the vehicle's speed, standing below 0.1 m/s, by whether its lane's line
was green, and by whether it was a queue's head on its free start the step before". "A probe;
output is evidence about the engine, never about cities."

At 191bf1d, run over 60 minutes on main e412d84: "120869 lane changes seen, micro's log 121125
(2611 for routes), by 2413 vehicles", "by a queue's head on its free start 116240", "back to the
lane left: 115608 in all, 115523 within 10 s, the median after 0.05 s", "most changes by one
vehicle: 38: 261". On sim-core at e750323: "4778 lane changes seen, micro's log 4885 (2632 for
routes), by 2117 vehicles", "by a queue's head on its free start 2737", "back to the lane left:
282 in all, 227 within 10 s, the median after 0.90 s", "most changes by one vehicle: 377: 10".

At 4e89cca the probe takes SEED, drawing the lens's routes from that seed rather than the
game's, with the game's walkers; seed 1 printed what the game's own run prints over 10 minutes,
on sim-core as at 2438c3d: "10 min: 673 lane changes seen, micro's log 689 (411 for routes), by
309 vehicles". At 1acd2e7 it prints too "for a route … of those seen, … of those by a queue's
head on its free start", from micro's own record of each step; the other lines were unchanged at
all twelve seeds. Over 60 minutes with SEED 1 to 12: lane changes seen 4778, 4868, 4869, 4854,
5024, 4819, 5129, 4889, 5010, 4916, 4796 and 4871, against micro's log 4885, 4942, 4964, 4946,
5117, 4903, 5219, 4978, 5090, 4993, 4884 and 4976; "by a queue's head on its free start" 2737,
2881, 2815, 2794, 2896, 2835, 3001, 2868, 2953, 2882, 2812 and 2870, 57.3% to 59.2% of those
seen; of those, for a route 1723, 1876, 1858, 1827, 1905, 1853, 1956, 1859, 1951, 1899, 1809 and
1854, 63.0% to 66.1%; the heads' changes not for a route, 957 to 1045 a seed, were 46.1% to
48.8% of the changes seen not for a route. Every change for a route was seen but one at seed 4
and two at seed 12. Within 10 s, 209 to 245 went back. On an uncommitted copy of the back probe
that printed, from micro's record, each change by a vehicle then gone from micro, by one
first seen that step, and by one no longer on the lane it took: seed 1, "105 first step false",
"1 left link false", "1 left micro false", 107 in all, micro's log less those seen; seed 4, 86,
4 of them one "true", and 2, 92; seed 12, 98, 5 of them two "true", and 2, 105.
