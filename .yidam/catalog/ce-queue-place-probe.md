---
name: city-engine queue-place probe
description: An example that splits micro's queued time on links from a gate and between signals, by the way its vehicles turn off them, into where they queue (off course, at red, giving way, held for walkers, behind others) over lens route seeds.
type: report
location:
  - kind: file
    value: crates/game/examples/queue-place-probe.rs
---

# city-engine queue-place probe

`crates/game/examples/queue-place-probe.rs`, in its own words: "Where micro's vehicles queue on a link from a gate to a signal or between signals, by the way they turn off it, over route seeds, in the starter city from empty at the busiest hour over `minutes` of game time (default 60): for each of `seeds` lens route seeds from 1 (default 6), the lens with walkers and meso alone held for the crossings it has in use, stepped as the link probe steps them. A vehicle is queued on a step while its speed is below 2 m/s, as the queue-time probe counts it, and its queued seconds are summed by the way it turns off its link, by the next leg its route takes, into where it is: off course, on a lane that does not lead to its next link; on course at a line that is red; on course and named by micro's log as waiting to give way; on course and named as held for walkers; or on course with its line green or amber and none of these, behind others. Each is over the vehicles sent on by that turn, counted as the turn-time probe counts them. It prints, for each seed and on the mean over them, the seconds each by the kind of link and turn and where they were queued. A probe; output is evidence about the engine, never about cities."

At 90c8984, over 60 minutes and route seeds 1 to 8; micro's queued seconds over vehicles sent on, means over the seeds:

| | queued | off course | at red | giving way | held for walkers | behind others | sent on |
|---|---|---|---|---|---|---|---|
| from a gate, left | 24.19 | 0.00 | 18.32 | 1.97 | 0.24 | 3.66 | 1321.5 |
| from a gate, straight on | 35.24 | 0.00 | 27.83 | 0.12 | 0.11 | 7.17 | 1431.6 |
| from a gate, right | 69.71 | 0.28 | 47.11 | 0.00 | 4.35 | 17.97 | 1027.2 |
| between signals, left | 30.50 | 0.91 | 21.52 | 1.71 | 0.17 | 6.19 | 2361.4 |
| between signals, straight on | 28.45 | 0.00 | 23.73 | 0.03 | 0.09 | 4.60 | 2716.6 |
| between signals, right | 71.96 | 0.94 | 48.52 | 0.00 | 4.01 | 18.49 | 2599.1 |

Seed ranges, between signals: left queued 28.48–32.99, at red 20.57–23.22, giving way 1.59–1.84, behind others 5.32–6.89; straight on queued 25.65–30.53, at red 21.61–25.07, behind others 3.91–5.34; right queued 66.23–77.73, at red 44.72–52.19, behind others 16.73–20.54. The queued totals are the queue-time probe's to the hundredth.

The description's "queue-time" and "turn-time" were split across lines at their hyphens at 90c8984, and are quoted whole as 3c05d51 rewraps them.

Its output is evidence about the engine, never about cities.
