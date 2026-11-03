---
name: city-engine left-per-green-probe probe
description: How many left-turners each green of micro's left turn sends, and the queue it leaves standing in the pocket.
type: report
location:
  - kind: file
    value: crates/game/examples/left-per-green-probe.rs
---

# city-engine left-per-green-probe probe

`crates/game/examples/left-per-green-probe.rs`, in its own words: "How many left-turners each green of micro's left turn sends, and the queue it leaves, on a link from a gate to a signal or between signals, over route seeds, in the starter city from empty at the busiest hour over `minutes` of game time (default 60): for each of `seeds` lens route seeds from 1 (default 6), the lens with walkers, as the level has it. Left turns, left-turners and their sends are the left-trials probe's. A left turn's green runs from when the line of its link's pocket turns green until its amber after is out; its sends are the left-turners that cross on to the link it goes to within it, and the queue it leaves is the left-turners standing in the pocket, below 0.1 m/s, as it ends. Greens are counted from the first to begin after 600 s. It prints, for each seed and over all of them, by the kind of link, the greens, the mean sends a green, the share of greens that leave a queue, the mean sends of those that do and of those that do not, the mean queue left by those that do, and how many greens sent each number, 0 to 7 and 8 or more. A probe; output is evidence about the engine, never about cities."

At 72ecf97, over 60 minutes and route seeds 1 to 8. Over all the seeds pooled, as the probe prints them:

```
  all seeds:
    from a gate: 3216 greens, sends a green 2.75; share leaving a queue 0.214; sends a green leaving a queue 2.41, leaving none 2.85; left standing a green leaving a queue 1.56
      greens by sends: 0 628, 1 618, 2 435, 3 392, 4 361, 5 322, 6 234, 7 139, 8+ 87
    between signals: 6432 greens, sends a green 2.44; share leaving a queue 0.296; sends a green leaving a queue 2.70, leaving none 2.33; left standing a green leaving a queue 2.20
      greens by sends: 0 1341, 1 1439, 2 1106, 3 712, 4 641, 5 513, 6 286, 7 204, 8+ 190
```

As the level has it, over all eight seeds, 3216 greens of left turns from a gate send 2.75 left-turners each on the mean, and 6432 between signals 2.44. Of them 0.214 from a gate and 0.296 between signals leave a queue standing in the pocket, 0.187 to 0.246 and 0.277 to 0.327 seed by seed; those send 2.41 and 2.70 on the mean, 2.01 to 2.81 and 2.54 to 2.89 seed by seed, and leave 1.56 and 2.20 standing, against 2.85 and 2.33 sent by those that leave none. Of the greens from a gate, 628 send none, 618 one, 435 two, 392 three, 361 four, 322 five, 234 six, 139 seven and 87 eight or more; between signals 1341, 1439, 1106, 712, 641, 513, 286, 204 and 190.
