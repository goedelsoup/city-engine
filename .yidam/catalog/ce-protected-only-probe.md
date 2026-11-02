---
name: city-engine protected-only probe
description: An example that builds the starter city with its left turns permissive too and protected only, and counts each tier's left-turners waiting as each arrow begins and sent on by the second since it began, on links from a gate and between signals, over lens route seeds.
type: report
location:
  - kind: file
    value: crates/game/examples/protected-only-probe.rs
---

# city-engine protected-only probe

`crates/game/examples/protected-only-probe.rs`, in its own words: "Each tier's left-turners waiting as their arrow begins and sent on by the seconds since it began, with the starter city's left turns permissive too, as the level has them, and protected only, on a link from a gate to a signal or between signals, over route seeds, from empty at the busiest hour over `minutes` of game time (default 60): for each plan and each of `seeds` lens route seeds from 1 (default 6), the lens with walkers and meso alone held for the crossings it has in use, stepped as the link probe steps them, both built from the level with only its permissive_left set. A left turn is a movement with a signal from a link whose end is not at the city's edge on to the link to its left; its arrow begins each time its line's green begins, and the seconds since are read off its line's cycle. Micro's left-turners are the vehicles on the link bound for the link the left turn goes to, as their routes have them, counted on the lens's step the arrow begins and as they cross on to that link, put by the seconds since at that step; meso's are the left movement's vehicles on the link, read as meso steps into the arrow, and its sends from its log, put by the seconds since at the start of the step that sent them, as meso reads its lines then. It prints the cycle, the arrow, amber and all-red, and meso's step, and, for each plan, for each seed and on the mean over them, by the kind of link, the left turns watched, each tier's left-turners waiting as an arrow began and sent on a cycle for each left turn, and each tier's sends a cycle for each left turn in each whole second since the arrow began up to 14 and beyond. A probe; output is evidence about the engine, never about cities."

At f84d33a, over 60 minutes and route seeds 1 to 8, the cycle is 90 s, the left arrow 8 s, the amber 5 s and the all-red 1 s, and meso's step is 1.00 s. Means over the seeds, 12 left turns from a gate and 24 between signals, each left turn a cycle: left-turners waiting as its arrow began (micro / meso), and sent on (micro / meso). Meso has no route seed, so its figures are the same on every seed; the range is of micro's less meso's waiting, seed by seed:

| plan | link kind | waiting micro / meso | micro less meso, by seed | sent on micro / meso |
|---|---|---|---|---|
| permissive too | from a gate | 2.249 / 1.815 | 0.281 to 0.610 | 2.753 / 2.755 |
| permissive too | between signals | 2.331 / 1.888 | 0.327 to 0.562 | 2.387 / 2.522 |
| protected only | from a gate | 1.641 / 1.585 | −0.020 to 0.121 | 1.566 / 1.560 |
| protected only | between signals | 1.762 / 1.733 | −0.054 to 0.098 | 1.676 / 1.680 |

Sent on in the seconds 8 to 14 since the arrow began, the arrow's amber and all-red, each left turn a cycle (micro / meso), the sum of six whole-second figures: permissive too, from a gate 0.154 / 0.229, between signals 0.211 / 0.147; protected only, from a gate 0.105 / 0.101, between signals 0.077 / 0.004. In the seconds 10 to 14, permissive too: from a gate 0.008 / 0.144, between signals 0.006 / 0.062.

Output is evidence about the engine, never about cities.
