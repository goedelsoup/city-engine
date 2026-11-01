---
name: city-engine heavy-green probe
description: An example that bands each signalled movement's greens by micro's vehicles left on the link as they end and prints, for each band, what the greens had about them, with meso's left on the same greens and the right-turn greens that left five or more by link and by ten minutes.
type: report
location:
  - kind: file
    value: crates/game/examples/heavy-green-probe.rs
---

Run with `cargo run --release -p game --example heavy-green-probe`, read at commit 2198242. "For
each band, by the kind of link and the way the movement turns, it prints the greens; micro's
vehicles left as the green before ended; those it sent on by the movement from that end to this
one; the share of the green's seconds a crossing held the movement, the one over its link's end
or over the start of the link it goes to; the seconds of the green, not so held, that micro's
vehicle nearest the end bound for the movement stood within 10 m of the end of a lane leading on
to it with none ahead of it; the vehicles on the link it goes to a kilometre of its lanes, over
the green's seconds; and meso's vehicles left on the link bound for the movement as it steps over
the same green's end." The bands, none, one to four and five or more, are those the [left-behind
probe](ce-left-behind-probe.md) reported.

At 2198242, on the game's defaults with walkers over 60 minutes, each movement's greens by
micro's vehicles left on the link bound for it as they end, with the means for each band:

| link kind | turn | micro left as it ends | greens | left as the green before ended | sent | walkers held | head stood with its way open, s | next link, veh/km a lane | meso left |
|---|---|---|---|---|---|---|---|---|---|
| gate to signal | left | none left | 249 | 0.51 | 2.05 | 0.309 | 0.68 | 8.4 | 0.27 |
|  |  | one to four left | 227 | 0.96 | 3.36 | 0.347 | 4.20 | 12.3 | 0.51 |
|  |  | five or more left | 4 | 3.00 | 4.75 | 0.522 | 5.90 | 17.6 | 1.67 |
| gate to signal | straight on | none left | 259 | 0.42 | 2.89 | 0.001 | 0.07 | 11.0 | 0.33 |
|  |  | one to four left | 199 | 0.92 | 3.32 | 0.007 | 0.91 | 11.6 | 0.47 |
|  |  | five or more left | 22 | 4.91 | 3.09 | 0.203 | 0.41 | 11.8 | 2.15 |
| gate to signal | right | none left | 253 | 0.36 | 1.72 | 0.399 | 0.06 | 9.2 | 0.20 |
|  |  | one to four left | 192 | 1.25 | 2.56 | 0.483 | 0.41 | 13.1 | 0.50 |
|  |  | five or more left | 35 | 8.17 | 2.54 | 0.647 | 1.62 | 18.2 | 2.81 |
| between signals | left | none left | 649 | 0.36 | 2.13 | 0.265 | 0.33 | 10.0 | 0.08 |
|  |  | one to four left | 288 | 0.86 | 2.77 | 0.402 | 6.36 | 9.2 | 0.27 |
|  |  | five or more left | 23 | 6.04 | 3.87 | 0.542 | 6.81 | 6.5 | 4.50 |
| between signals | straight on | none left | 819 | 0.11 | 3.08 | 0.002 | 0.08 | 6.0 | 0.36 |
|  |  | one to four left | 135 | 1.07 | 2.99 | 0.050 | 0.33 | 12.7 | 0.38 |
|  |  | five or more left | 6 | 3.67 | 3.00 | 0.000 | 9.76 | 29.8 | 0.69 |
| between signals | right | none left | 584 | 0.50 | 2.50 | 0.368 | 0.08 | 13.0 | 0.18 |
|  |  | one to four left | 282 | 1.26 | 2.91 | 0.573 | 0.33 | 8.2 | 0.96 |
|  |  | five or more left | 94 | 5.59 | 1.87 | 0.734 | 0.95 | 3.3 | 4.87 |

Right-turn greens from a gate that left five or more, by the link they are out of, of 12 such
movements: link 4, 21; link 24, 8; links 20 and 32, 2 each; links 12 and 36, 1 each. By ten
minutes of the hour: 0 in the first, then 6, 5, 9, 10 and 5. Between signals, of 24 such
movements: 14 links, the most 15 each on links 2 and 42 and 14 on link 41; by ten minutes 0, 9,
22, 25, 17 and 21.

Micro's and meso's sources feed vehicles at a steady headway. Its output is evidence about the
engine, never about cities.
