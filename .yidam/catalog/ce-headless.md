---
name: city-engine headless runs
description: The game crate's headless example driving the starter city at 60 frames a second.
type: report
location:
  - kind: file
    value: crates/game/examples/headless.rs
---

Run with `cargo run --release -p game --example headless`, read at commit c3b13c3. At speed 10
for 10 game minutes it printed 216 vehicles in the city after minute 1 and 240 from minute 2
on; 2,424 entered and 2,184 left by minute 10, none waited at the edge, 72 crossings a minute
were on red, there were no lane changes, and the smallest gap was 2.98 m. The latest crossing
on red came 3.30 s into red, against the 4 s all-red. It ran 3,600 frames and 12,000 steps and
dropped no game time. At speed 2,000 the same city ran 30 frames of 400 steps each and dropped
400 game seconds, with the same counts at minute 10. With the all-red at 3 s, before
c3b13c3, the latest crossing on red came 3.35 s in. Wall-clock speed varied between runs, about
5,000 game seconds a real second on the machine it was run on. Its output is evidence about
the engine, never about cities.
