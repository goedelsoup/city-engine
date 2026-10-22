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
At 86147fa the probe also counts all of micro's vehicles arriving on each arrow's approach a
cycle, n, and prints the variance of those bound for the arrow that independent draws with the
share p measured would give, "E[n] p (1 - p) + p² Var(n)", beside the variance measured. Run
with SEED 1 to 12, 432 arrows in all, the measured variances summed to 0.935 of the predicted,
and 0.987 with the measured ones made unbiased for 19 cycles; p less meso's share averaged
-0.0008 with a spread of 0.023, against 0.023 expected of 19 cycles' sampling. On the game's
seed link 28's arrow read "n 15.00 (0.00) | p 0.333, meso's share 0.279 | variance predicted
3.33, measured 5.37"; the approaches in from the gates take a steady 15 a cycle. Last it prints
the seconds a vehicle that draws with meso's shares would add held over an arrow serving at most
CAPS a cycle, from an empty city, a held vehicle waiting the 90 s cycle more. Over the twelve
seeds these averaged 6.04 s over 10 minutes and 6.90 s over 30 at a cap of 5, and 3.34 and
3.46 s at 5.56. With CAPS 7,6.74, what micro and meso serve a cycle on a 10 s arrow, and the
8 s arrows' arrivals, it gave 0.55 and 0.53 s at 7, and 0.84 and 0.82 s at 6.74.

At 76d5dd1 it makes the level's left turns protected-only, "as they were when this probe was
written", since it finds arrows by their short green. On the game's seed it gives 0.90 s over
10 minutes and 0.90 over 30 at a cap of 5, and 0.50 and 0.49 s at 5.56.
