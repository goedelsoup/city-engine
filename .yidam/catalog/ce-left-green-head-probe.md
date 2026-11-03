---
name: city-engine left-green-head-probe probe
description: What holds micro's left turn in a green that ends with a queue, by the green's parts, arrow, permissive with a crossing in use or free, and amber.
type: report
location:
  - kind: file
    value: crates/game/examples/left-green-head-probe.rs
---

# city-engine left-green-head-probe probe

`crates/game/examples/left-green-head-probe.rs`, in its own words: "What holds micro's left turn in a green that ends with a queue, on a link from a gate to a signal or between signals, over route seeds, in the starter city from empty at the busiest hour over `minutes` of game time (default 60): for each of `seeds` lens route seeds from 1 (default 6), the lens with walkers, as the level has it. Left turns, left-turners and their sends are the left-trials probe's; a green and the queue it ends with are the left-per-green probe's. Within it, the left turn is on an arrow while its own line is green and no line of the movements it gives way to, by meso's, is green or amber; permissive with a crossing in use or with both free, as the left-head probe has it, while one of them is; and on amber while its own line is amber. Over each part, its seconds, the seconds some left-turner stands below 0.1 m/s in the pocket within 8 m of its end, and the sends are summed. It prints, for each seed and over all of them, by the kind of link, for greens that end with a queue and those that end with none, the greens and, a green on the mean, each part's seconds, the seconds its head stood, and its sends. A probe; output is evidence about the engine, never about cities."

At b94084a, over 60 minutes and route seeds 1 to 8. Over all the seeds pooled, as the probe prints them:

```
  all seeds:
    from a gate:
      ending with a queue: 689 greens; a green on the mean:
        arrow: seconds 13.77, head standing 1.03, sends 2.19
        permissive, crossing in use: seconds 18.79, head standing 8.94, sends 0.01
        permissive, crossings free: seconds 6.20, head standing 4.18, sends 0.22
        amber: seconds 5.00, head standing 4.35, sends 0.00
      ending with none: 2527 greens; a green on the mean:
        arrow: seconds 13.73, head standing 0.16, sends 1.96
        permissive, crossing in use: seconds 13.70, head standing 1.56, sends 0.01
        permissive, crossings free: seconds 11.29, head standing 1.15, sends 0.73
        amber: seconds 5.00, head standing 0.00, sends 0.15
    between signals:
      ending with a queue: 1906 greens; a green on the mean:
        arrow: seconds 13.80, head standing 0.48, sends 2.50
        permissive, crossing in use: seconds 18.74, head standing 6.36, sends 0.00
        permissive, crossings free: seconds 6.25, head standing 3.73, sends 0.20
        amber: seconds 5.00, head standing 4.37, sends 0.00
      ending with none: 4526 greens; a green on the mean:
        arrow: seconds 13.72, head standing 0.05, sends 1.77
        permissive, crossing in use: seconds 13.15, head standing 0.79, sends 0.00
        permissive, crossings free: seconds 11.83, head standing 0.45, sends 0.49
        amber: seconds 5.00, head standing 0.00, sends 0.07
```

As the level has it, over all eight seeds, of the greens of left turns from a gate, 689 end with a queue in the pocket and 2527 with none; between signals 1906 and 4526. A green from a gate that ends with a queue spends on the mean 13.77 s on an arrow, 18.79 s permissive with a crossing in use, 6.20 s permissive with both crossings free and 5.00 s on amber, and sends 2.19, 0.01, 0.22 and 0.00 in each; one that ends with none 13.73, 13.70, 11.29 and 5.00 s, sending 1.96, 0.01, 0.73 and 0.15. Between signals, a green ending with a queue 13.80, 18.74, 6.25 and 5.00 s, sending 2.50, 0.00, 0.20 and 0.00; one ending with none 13.72, 13.15, 11.83 and 5.00 s, sending 1.77, 0.00, 0.49 and 0.07. Seed by seed, with a crossing in use a green sends 0.00 to 0.03, and a green ending with a queue spends 18.41 to 19.22 s that way against 12.96 to 13.96 s for one ending with none. The pocket's head stands within 8 m of the line, in a green ending with a queue, 1.03, 8.94, 4.18 and 4.35 s of the four parts from a gate and 0.48, 6.36, 3.73 and 4.37 s between signals.
