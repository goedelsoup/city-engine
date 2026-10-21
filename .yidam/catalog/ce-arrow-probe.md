---
name: city-engine arrow probe
description: An example that runs the starter city on the lens and on meso alone and follows each left arrow cycle by cycle, micro's arrivals for it, what it serves, and what each tier has queued for it at its green and at its amber's end.
type: report
location:
  - kind: file
    value: crates/game/examples/arrow-probe.rs
---

Run with `cargo run --release -p game --example arrow-probe`, read at commit 7b64047, over
minutes 10 to 40 of the starter city from its busiest hour, 19 whole cycles of 90 s. An arrow is
a movement green for less than 15 s of the cycle; the city has 36, each 8 s. On the game's seed
the arrows together, per cycle, gave "micro arrived 110.47, served 108.58, at green 120.74, at
amber's end 17.89 | meso at green 115.32, at amber's end 3.82". Link 28's arrow to link 17 read
"micro 5.00 (5.37) 4.32 9.05 5.53 | meso 4.05 0.47 | micro served 1:1 2:2 4:3 5:13": micro's
vehicles for it arrived at 5.00 a cycle with a variance of 5.37, it served no more than 5 in any
cycle, and 5.53 were still bound for it at its amber's end. Over the arrows micro's variance of
arrivals a cycle ran from 1.14 to 5.75 against means of 1.26 to 5.00, and in only 1 of the 684
arrow cycles did micro serve 6. With SEED 2, 5, 6 and 12 the arrows together had micro at
amber's end 14.21, 14.26, 20.63 and 19.58, arriving 114.79, 118.63, 122.16 and 117.05, meso's
figures unchanged, and the arrow that overflowed most moved: link 28 at seed 1, link 46 and
link 28 at 2, link 18 at 6, links 26 and 6 at 12. Meso's served count is not printed, since meso
keeps no flow by movement. Its output is evidence about the engine, never about cities.
