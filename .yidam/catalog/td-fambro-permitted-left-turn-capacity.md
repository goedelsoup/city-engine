---
name: traffic-design model of Fambro's 1977 permitted left-turn capacity
description: traffic-design's node on the gap-acceptance capacity of a left turn without a protected arrow, read in the sibling corpus at the engine's pin for the bounds its pack does not carry.
type: document
location:
  - kind: file
    value: ../traffic-design/.yidam/corpus/model/fambro-1977-permitted-left-turn-capacity.yml
---

Read at traffic-design b3f596a7, the engine's pin, with `yidam query` and `yidam neighbors` and
nothing written; the node is the same at the sibling's head, 998433a1. Its pack exports the
model's critical gap of 4.5 s and turn headways; the node's bounds are not in the pack. It
describes "a left turn that has no protected arrow at a pretimed signal and must yield to
oncoming vehicles", whose capacity is "the share of the cycle open to turning, after the longest
opposing queue has cleared, times Drew's capacity across random opposing traffic", and gives its
bounds, verified: "Pretimed signals, opposing arrivals random once the queue has cleared, Texas
drivers filmed in 1974–75, opposing flow of 200–1,000 automobiles an hour, and no pedestrians in
the turner's path." Its mechanism node, mechanism/opposing-flow-limits-permitted-left-turn.yml,
says the turner "cannot start until the opposing queue that built up during red has cleared".
Neither node says how a driver treats an opposing queue still held at red. This corpus cites the
node for where its critical gap is meant to apply.
