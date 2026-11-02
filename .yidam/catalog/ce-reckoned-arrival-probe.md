---
name: city-engine reckoned-arrival probe
description: An example that reckons, as micro's drivers do, the first oncoming vehicle bound across for each step a micro left-turner waits to give way in the permissive part of its green, on links from a gate and between signals, and sets when it was reckoned to reach the point against when it crossed, with where it was and whether it was held for walkers or turning right, over lens route seeds.
type: report
location:
  - kind: file
    value: crates/game/examples/reckoned-arrival-probe.rs
---

# city-engine reckoned-arrival probe

`crates/game/examples/reckoned-arrival-probe.rs`, in its own words: "When micro's left-turners named as waiting to give way in the permissive part of their green reckon the first oncoming vehicle will reach the point, against when it does, on a link from a gate to a signal or between signals, over route seeds, in the starter city from empty at the busiest hour over `minutes` of game time (default 60): for each of `seeds` lens route seeds from 1 (default 6), the lens with walkers and meso alone held for the crossings it has in use, stepped as the link probe steps them. Each step a left-turner is named waiting in the permissive part and not within a turn headway of the last to go, it is put by hindsight as the gaps-let-go probe puts it, the stream too close, the spell ending within the critical gap or after it, or a gap let go. As each step begins the probe reckons, as micro's drivers do, the first vehicle bound across each lane the left lane gives way to: on that lane, or on a lane before it whose route's next link is that lane's and which leads to it, at the soonest it could reach the lane's end accelerating by the run's IDM set, and, while that lane's line is not green, no sooner than it turns green if the vehicle has decided to stop there or can still; a vehicle's rear still on the point is not seen, and a lane before is taken as leading to the lane given way to if it leads to it at all. The reckoned lag is when that vehicle would reach the point less when the left-turner would at the soonest reach its line, and the actual lag is when that vehicle crosses the end of the lane given way to, as it comes on to the next link, less the same. It prints, for each seed and on the mean over them, by the kind of link and what holds the left-turner by hindsight, the seconds named a green, the mean reckoned and actual lag over those whose reckoned vehicle crossed, the share whose reckoned lag is below the critical gap, the share whose vehicle crossed more than 2 s after it was reckoned, and the share whose reckoned vehicle was on the lane given way to rather than before it, behind another on its lane, below 2 m/s, named by micro's log as held for walkers, or bound to turn right after it. A probe; output is evidence about the engine, never about cities."

At 2a7c1ad, over 60 minutes and route seeds 1 to 8, means over the seeds, by what holds the left-turner by hindsight; seconds are a green's, lags are in seconds after the left-turner's soonest reach of its line, and shares are of the steps named:

| between signals | seconds | lag reckoned | lag actual | reckoned below the critical gap | crossed late | on the lane | below 2 m/s | held for walkers | turning right |
|---|---|---|---|---|---|---|---|---|---|
| stream too close | 5.58 | -1.31 | 3.39 | 1.000 | 0.298 | 0.997 | 0.443 | 0.379 | 0.685 |
| spell ending within the critical gap | 0.05 | 0.76 | 104.20 | 0.956 | 1.000 | 0.907 | 0.691 | 0.466 | 0.744 |
| spell ending after it | 0.67 | -0.08 | 121.36 | 0.962 | 0.997 | 0.948 | 0.909 | 0.734 | 0.785 |
| a gap let go | 1.82 | -1.11 | 14.62 | 0.985 | 0.975 | 0.986 | 0.897 | 0.943 | 0.958 |

| from a gate | seconds | lag reckoned | lag actual | reckoned below the critical gap | crossed late | on the lane | below 2 m/s | held for walkers | turning right |
|---|---|---|---|---|---|---|---|---|---|
| stream too close | 7.33 | -1.25 | 2.53 | 1.000 | 0.225 | 0.991 | 0.374 | 0.289 | 0.588 |
| spell ending within the critical gap | 0.10 | -0.61 | 91.13 | 0.984 | 0.996 | 0.701 | 0.704 | 0.536 | 0.896 |
| spell ending after it | 0.58 | 0.21 | 96.06 | 0.926 | 0.956 | 0.890 | 0.859 | 0.846 | 0.676 |
| a gap let go | 1.40 | 0.20 | 13.62 | 0.938 | 0.872 | 0.951 | 0.799 | 0.833 | 0.848 |

The reckoned vehicle is behind another on its lane in at most 0.186 of any row's steps, and crossed in 0.872 or more of them; its actual lag is over those that crossed. Seed ranges between signals: a gap let go 1.67–2.00 s, its reckoned vehicle held for walkers 0.927–0.966 and turning right 0.941–0.978; the stream too close, its reckoned vehicle held for walkers 0.360–0.398. Steps with no vehicle reckoned are not put, so a row's seconds fall short of the gaps-let-go probe's.

Its output is evidence about the engine, never about cities.
