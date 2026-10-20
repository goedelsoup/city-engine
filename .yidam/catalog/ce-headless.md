---
name: city-engine headless runs
description: The game crate's headless example driving the starter city at 60 frames a second.
type: report
location:
  - kind: file
    value: crates/game/examples/headless.rs
---

Run with `cargo run --release -p game --example headless`, read at commit 86ba7d0, with the
5 s amber and 1 s all-red. At speed 10 for 10 game minutes it printed 228 vehicles in the
city after minute 1 and 252 from minute 2 on; 2,424 entered and 2,172 left by minute 10, none
waited at the edge, 480 crossings came on amber and none on red, there were no lane changes,
and the smallest gap was 2.98 m. The latest crossing on amber came 4.40 s into the 5 s amber.
At the conflict points, 2,736 arrivals followed the crossing stream; their post-encroachment
times had a least of 2.70 s and a median of 5.20 s, and 896 were under SSAM's 5.0 s screen. It
ran 3,600 frames and 12,000 steps and dropped no game time. At speed 2,000 it ran 30 frames,
dropped 400 game seconds, and printed the same city.
At c3b13c3, with no amber and a 4 s all-red, it printed 240 vehicles from minute 2, 720
crossings on red and a latest crossing 3.30 s into red; with a 3 s all-red before that, 3.35 s.
Wall-clock speed varies by machine, about 4,600–5,700 game seconds a real second on the one it
was run on. Its output is evidence about the engine, never about cities.
