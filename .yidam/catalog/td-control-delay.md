---
name: traffic-design performance measure on control delay
description: traffic-design's node on control delay at an intersection, and what its pack exports for delay at a signal, read in the sibling corpus at the engine's pin.
type: document
location:
  - kind: file
    value: ../traffic-design/.yidam/corpus/performance-measure/control-delay.yml
---

Read at traffic-design d247ce8c, the engine's pin, with `git show` and `yidam`, and nothing
written. It defines control delay, as verified, as "that portion of delay equal to the time that
a driver spends decelerating to a queue, queuing, waiting for an acceptable gap in the
circulating flow while at the front of the queue, and accelerating out of the queue", the HCM's
service measure. It gives no formula for it at a signal, uniform or random. The node linked to
it as predicting it, Webster optimum cycle length, gives a cycle length "intended to minimize
delays when arrivals are random", not the delay itself. The pack copied at packs/traffic-design.json
exports no signal delay model: its only delay function is BPR's, over a link. Its figures are
traffic-design's claims; this corpus cites them only to say what the engine does not have.

At b06775a9, the pin from 7e542ee, the pack's twenty models still hold no delay model for a
signal or for a movement that gives way: BPR's is its only delay function, and Fambro's
permitted left-turn model predicts a capacity, not a delay.
