---
name: city-engine came-on probe
description: How micro's vehicles bound right between signals with walkers, letting in and falling in came on off course, by the turn they came by and the lane their path named
type: report
location:
  - kind: file
    value: crates/game/examples/came-on-probe.rs
---

# city-engine came-on probe

`crates/game/examples/came-on-probe.rs`, in its own words: "How micro's vehicles bound right between signals came on to the link they miss from, with letting in and falling in, in the starter city from empty at the busiest hour over `minutes` of game time (default 60): for each of `seeds` lens route seeds from 1 (default 8), the lens with walkers, as the level has it, letting in as the game has it, falling in, an off-by-default trial, on, and the whole city in view. A vehicle is watched on each link between signals whose signalled movement to the link its route goes to next is a right turn, as the link probe numbers them; it misses if it goes on to another link. As it comes on, the probe notes the turn it came by from the link it left, as the link probe numbers them, or none if it was not on one; whether it is off course, in no lane of the link leading to that next link; whether the lane it came on in is the one its path named; whether that named lane leads to the next link; and whether any lane it could have come on in from the lane it left leads there. It prints, for each seed and on the mean over them, for the vehicles sent and missed that came on off course, their count by the turn they came by, and the shares in the lane their path named, with a named lane on course, and that could have come on on course. A probe; output is evidence about the engine, never about cities."

At fb26386, over 60 minutes and route seeds 1 to 8. The means over the seeds, as the probe prints them:

```
  mean:
   sent, off course: came by left 864.62, straight on 33.50, right 0.00, none 0.00; in the lane their path named 1.000, the named lane on course 0.000, could have come on on course 0.000
   missed, off course: came by left 44.50, straight on 18.12, right 0.00, none 0.00; in the lane their path named 1.000, the named lane on course 0.000, could have come on on course 0.000
```

With walkers, letting in and falling in, on the mean of eight seeds over the hour, the vehicles bound right between signals that came on off course came by a left turn or straight on, never by a right turn or from no link: of those sent, 864.62 by a left turn and 33.50 straight on; of those that missed, 44.50 by a left turn and 18.12 straight on. Every one came on in the lane its path named, that lane never led to the link it went to next, and no lane it could have come on in from the lane it left led there.
