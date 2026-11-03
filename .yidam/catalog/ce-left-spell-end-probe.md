---
name: city-engine left-spell-end probe
description: How micro's head left-turner's spells standing with its gap clear end and how it moves off in them, by whether each began on green or amber and by route seed, from the city-engine left-spell-end probe
type: report
location:
  - kind: file
    value: crates/game/examples/left-spell-end-probe.rs
---

# city-engine left-spell-end probe

`crates/game/examples/left-spell-end-probe.rs`, in its own words: "What ends micro's left-turner's spells standing at the head of its left turn with its gap clear, and how it moves off in them, in the permissive part of its green with both crossings free, on a link from a gate to a signal or between signals, over route seeds, in the starter city from empty at the busiest hour over `minutes` of game time (default 60): for each of `seeds` lens route seeds from 1 (default 6), the lens with walkers. Left turns, their states, a left turn's head and its gap clear are the left-clear-head probe's, and so is a spell, the run of steps one left-turner spends within 8 m of its line below 2 m/s with its gap clear. A spell ends as the left-turner reaches 2 m/s, as its gap or headway closes, as the part ends, or otherwise. Over its steps the probe takes the left-turner's speed gained a second, and the share of them micro has it on its free start. It prints, for each seed and on the mean over them, by the kind of link, the spells a left turn, their mean length, the share of them ending each way and their mean length so, the speed gained a second, and the share of steps on a free start. A probe; output is evidence about the engine, never about cities."

At fdfa11f, over 60 minutes and route seeds 1 to 8. The means over the seeds, as the probe prints them:

```
  mean:
    from a gate: 12 left turns
      begun on green: spells a left turn 12.4, mean 0.66 s; speed gained a second 2.71 m/s; share of steps on a free start 0.400
        moves off: share 0.964, mean 0.52 s
        gap or headway closes: share 0.001, mean 0.10 s
        part ends: share 0.035, mean 4.54 s
        otherwise: share 0.000, mean 0.00 s
      begun on amber: spells a left turn 8.8, mean 3.01 s; speed gained a second -0.17 m/s; share of steps on a free start 1.000
        moves off: share 0.000, mean 0.00 s
        gap or headway closes: share 0.000, mean 0.00 s
        part ends: share 1.000, mean 3.01 s
        otherwise: share 0.000, mean 0.00 s
    between signals: 24 left turns
      begun on green: spells a left turn 7.6, mean 0.84 s; speed gained a second 2.00 m/s; share of steps on a free start 0.649
        moves off: share 0.943, mean 0.60 s
        gap or headway closes: share 0.006, mean 0.31 s
        part ends: share 0.050, mean 5.29 s
        otherwise: share 0.001, mean 0.45 s
      begun on amber: spells a left turn 10.9, mean 3.34 s; speed gained a second -0.12 m/s; share of steps on a free start 1.000
        moves off: share 0.000, mean 0.00 s
        gap or headway closes: share 0.000, mean 0.00 s
        part ends: share 1.000, mean 3.34 s
        otherwise: share 0.000, mean 3.65 s
```

Every spell begun with the left turn's own line amber ends only as the part ends: 8.8 spells a left turn of 3.01 s on the mean from a gate, and 10.9 of 3.34 s between signals. Spells begun on green number 12.4 and 7.6 a left turn, lasting 0.66 s and 0.84 s on the mean. They end with the left-turner moving off in 0.964 and 0.943 of them, after 0.52 s and 0.60 s. Over their steps the left-turner gains 2.71 and 2.00 m/s a second, and micro has it on its free start for 0.400 and 0.649 of them, 0.292 to 0.491 and 0.617 to 0.695 seed by seed. On these figures, spells standing on amber come to some 26 s a left turn over the hour from a gate and 36 s between signals, and spells begun on green to some 8 s and 6 s.

The permissive part here, as in the left-head probe's states, takes in the amber of the left turn's own line. A spell that begins on green and runs into the amber counts as begun on green.
