---
name: city-engine amber-left-pair probe
description: An example that times, with micro's yield-on-amber trial in the starter city, the line crossings of the two left-turners in each of micro's close conflicts between left-turners, by line state, by when each crossed in its line's cycle, by post-encroachment time and with their speeds, over lens route seeds.
type: report
location:
  - kind: file
    value: crates/game/examples/amber-left-pair-probe.rs
---

# city-engine amber-left-pair probe

`crates/game/examples/amber-left-pair-probe.rs`, in its own words: "When the two left-turners in micro's close conflicts with yield on amber (`Game::set_yield_on_amber`) crossed their lines, in the starter city from empty at the busiest hour over `minutes` of game time (default 60): for each of `seeds` lens route seeds from 1 (default 6), the lens with walkers. A close conflict is an arrival at a conflict point by the other stream with a post-encroachment time under 1 s, from micro's log, and turns are noted as the amber-conflict probe notes them. For each close conflict between two left-turners, from micro's log of crossings, each one's last crossing of its line by then, it takes the state of each one's line as it crossed it, green, amber or red, the first to use the point against the second. Where one crossed on green and the other not, it takes whether the one off green was first on the point; how long after its line's green ended it crossed, under 5 s, 5 to 5.5 s, 5.5 to 6 s, 6 to 7 s or 7 s or more; how long after its line's green began the one on green crossed, under 1 s, 1 to 2 s, 2 to 4 s or 4 s or more; the speed of each as it crossed; the seconds from the one off green crossing to the one on green; and the post-encroachment time, 0 (the first still on the point), under 0.5 s, or 0.5 to 1 s. It prints, for each seed and on the mean over them, the close conflicts, those between two left-turners, those by the line states, and of those with one on green and one off it, the one off green first, by when each crossed, by post-encroachment time, and the mean speeds and seconds between the crossings. A probe; output is evidence about the engine, never about cities."

At 9efe6bc, over 60 minutes and route seeds 1 to 8. The means over the seeds, as the probe prints them:

```
  mean:
    close conflicts 34.2; between two left-turners 33.9
      the first on green: the second on green 0.0, amber 0.0, red 11.0
      the first on amber: the second on green 0.0, amber 0.0, red 0.0
      the first on red: the second on green 22.9, amber 0.0, red 0.0
      one on green and one off it 33.9: the one off green first 22.9
        the one off green after its green ended: under 5 s 0.0, 5 to 5.5 s 0.0, 5.5 to 6 s 0.0, 6 to 7 s 15.2, 7 s or more 18.6
        the one on green after its green began: under 1 s 0.0, 1 to 2 s 33.0, 2 to 4 s 0.9, 4 s or more 0.0
        by post-encroachment time: 0 s 13.4, under 0.5 s 10.1, 0.5 to 1 s 10.4
        mean speed crossing, off green 17.1 m/s, on green 4.9 m/s; mean seconds from the one off green crossing to the other 0.30
```

With yield on amber, all 33.9 close conflicts an hour between two left-turners have one that crossed its line on green and one that crossed it on red, and none one that crossed it on amber. The one on red crossed 6 to 7 s after its line's green ended in 15.2 of them and 7 s or more after it in 18.6, and at 17.1 m/s on the mean, 16.8 to 17.5 seed by seed; the one on green crossed 1 to 2 s after its line's green began in 33.0 and 2 to 4 s after it in 0.9, at 4.9 m/s on the mean, 4.4 to 5.5 seed by seed. The one on red crossed 0.30 s before the one on green on the mean, 0.10 to 0.41 seed by seed, and was the first on the point in 22.9 of the 33.9, 14 to 32 seed by seed. The post-encroachment time was 0 in 13.4, under 0.5 s in 10.1 and 0.5 to 1 s in 10.4. A vehicle's turn from a lane is the last it made from that lane in the run, so one that left a lane twice by different turns is sorted by the later.
