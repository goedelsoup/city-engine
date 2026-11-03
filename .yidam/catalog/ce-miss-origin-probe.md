---
name: city-engine miss-origin probe
description: Which lane micro's vehicles that miss their turn began their link in, and how they came onto it, with and without letting in
type: report
location:
  - kind: file
    value: crates/game/examples/miss-origin-probe.rs
---

# city-engine miss-origin probe

`crates/game/examples/miss-origin-probe.rs`, in its own words: "Where micro's vehicles that miss their turn came onto their link from, on a link from a gate to a signal or between signals, in the starter city from empty at the busiest hour over `minutes` of game time (default 60): for each of `seeds` lens route seeds from 1 (default 6) and each plan, the lens with walkers, as the level has it. The plans are the trials off, and letting in, an off-by-default trial in which the nearest vehicle wholly behind one refused a lane nearer its course holds back from its rear while it comfortably can. A vehicle is watched on each link whose movement to the link its route goes to next is signalled, a left turn, straight on or a right turn as the link probe numbers them. It misses if it goes on to another link. The probe notes how it came onto the link, by a left turn, straight on or a right turn from the link before, or by beginning there, and the lane it was first seen in: the kerb lane, the inner lane or the pocket. It prints, for each seed and on the mean over them, by plan, kind of link and turn, those sent and those missed by how they came on and by their first lane. A probe; output is evidence about the engine, never about cities."

At a0de39f, over 60 minutes and route seeds 1 to 8. The means over the seeds, as the probe prints them:

```
  mean:
   trials off:
    from a gate, left, sent: came on by a left turn 0.00, straight on 0.00, by a right turn 0.00, beginning there 1321.50; first in the kerb lane 0.00, inner lane 0.00, pocket 1321.50
    from a gate, left, missed: came on by a left turn 0.00, straight on 0.00, by a right turn 0.00, beginning there 0.00; first in the kerb lane 0.00, inner lane 0.00, pocket 0.00
    from a gate, straight on, sent: came on by a left turn 0.00, straight on 0.00, by a right turn 0.00, beginning there 1431.62; first in the kerb lane 611.50, inner lane 820.12, pocket 0.00
    from a gate, straight on, missed: came on by a left turn 0.00, straight on 0.00, by a right turn 0.00, beginning there 0.00; first in the kerb lane 0.00, inner lane 0.00, pocket 0.00
    from a gate, right, sent: came on by a left turn 0.00, straight on 0.00, by a right turn 0.00, beginning there 1018.50; first in the kerb lane 1018.38, inner lane 0.12, pocket 0.00
    from a gate, right, missed: came on by a left turn 0.00, straight on 0.00, by a right turn 0.00, beginning there 8.75; first in the kerb lane 0.00, inner lane 8.62, pocket 0.12
    between signals, left, sent: came on by a left turn 619.25, straight on 840.50, by a right turn 831.75, beginning there 0.00; first in the kerb lane 832.00, inner lane 631.38, pocket 828.12
    between signals, left, missed: came on by a left turn 18.88, straight on 2.50, by a right turn 48.50, beginning there 0.00; first in the kerb lane 49.12, inner lane 20.75, pocket 0.00
    between signals, straight on, sent: came on by a left turn 858.00, straight on 958.62, by a right turn 900.00, beginning there 0.00; first in the kerb lane 1001.88, inner lane 1714.75, pocket 0.00
    between signals, straight on, missed: came on by a left turn 0.00, straight on 0.00, by a right turn 0.00, beginning there 0.00; first in the kerb lane 0.00, inner lane 0.00, pocket 0.00
    between signals, right, sent: came on by a left turn 853.75, straight on 880.50, by a right turn 774.88, beginning there 0.00; first in the kerb lane 1618.12, inner lane 891.00, pocket 0.00
    between signals, right, missed: came on by a left turn 52.12, straight on 37.88, by a right turn 0.00, beginning there 0.00; first in the kerb lane 0.00, inner lane 90.00, pocket 0.00
   letting in:
    from a gate, left, sent: came on by a left turn 0.00, straight on 0.00, by a right turn 0.00, beginning there 1306.62; first in the kerb lane 0.00, inner lane 0.00, pocket 1306.62
    from a gate, left, missed: came on by a left turn 0.00, straight on 0.00, by a right turn 0.00, beginning there 0.00; first in the kerb lane 0.00, inner lane 0.00, pocket 0.00
    from a gate, straight on, sent: came on by a left turn 0.00, straight on 0.00, by a right turn 0.00, beginning there 1446.00; first in the kerb lane 627.25, inner lane 818.75, pocket 0.00
    from a gate, straight on, missed: came on by a left turn 0.00, straight on 0.00, by a right turn 0.00, beginning there 0.00; first in the kerb lane 0.00, inner lane 0.00, pocket 0.00
    from a gate, right, sent: came on by a left turn 0.00, straight on 0.00, by a right turn 0.00, beginning there 1022.38; first in the kerb lane 1022.25, inner lane 0.12, pocket 0.00
    from a gate, right, missed: came on by a left turn 0.00, straight on 0.00, by a right turn 0.00, beginning there 5.62; first in the kerb lane 0.00, inner lane 5.62, pocket 0.00
    between signals, left, sent: came on by a left turn 643.75, straight on 839.50, by a right turn 853.25, beginning there 0.00; first in the kerb lane 853.38, inner lane 653.38, pocket 829.75
    between signals, left, missed: came on by a left turn 8.75, straight on 3.50, by a right turn 27.00, beginning there 0.00; first in the kerb lane 28.12, inner lane 11.12, pocket 0.00
    between signals, straight on, sent: came on by a left turn 865.62, straight on 939.12, by a right turn 890.88, beginning there 0.00; first in the kerb lane 1002.38, inner lane 1693.25, pocket 0.00
    between signals, straight on, missed: came on by a left turn 0.00, straight on 0.00, by a right turn 0.00, beginning there 0.00; first in the kerb lane 0.00, inner lane 0.00, pocket 0.00
    between signals, right, sent: came on by a left turn 852.25, straight on 882.62, by a right turn 781.62, beginning there 0.00; first in the kerb lane 1635.12, inner lane 881.38, pocket 0.00
    between signals, right, missed: came on by a left turn 48.50, straight on 34.25, by a right turn 0.00, beginning there 0.00; first in the kerb lane 0.00, inner lane 82.75, pocket 0.00
```

Between signals, every right-turner micro missed was first seen in the inner lane, on every seed under both plans: 90.00 on the mean with the trials off and 82.75 letting in, none of those first in the kerb lane (1618.12 and 1635.12 sent). With the trials off 52.12 of them came on by a left turn, which enters the inner lane, and 37.88 straight on; of the right-turners first in the inner lane 9.2% missed. Of the left-turners micro missed, 49.12 were first in the kerb lane and 20.75 in the inner lane, and 48.50 came on by a right turn, which enters the kerb lane; letting in these fall to 28.12 and 11.12, 27.00 by a right turn. Straight on, no vehicle missed. From a gate only right-turners missed, 8.75 and 5.62, all but 0.12 first in the inner lane.
