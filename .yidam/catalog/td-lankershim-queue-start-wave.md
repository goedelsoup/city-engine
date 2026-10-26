---
name: traffic-design finding on the Lankershim queue start wave
description: traffic-design's finding on how fast the start of motion ran back through Lankershim queues, and on what the pooled IDM fit does with a released queue, read in the sibling corpus at the engine's pin.
type: document
location:
  - kind: file
    value: ../traffic-design/.yidam/corpus/finding/lankershim-queue-start-wave.yml
---

Read at traffic-design d247ce8c, the engine's pin, with `git show` and nothing written. It
gives, tagged verified, that in 115 Lankershim queues the start of motion ran back at a median
24.2 km/h, and "Standing fronts were a median 7.46 m apart and moved off a median 1.05 s
apart." Of its own calculator it gives, tagged verified: "Fifteen cars 4.42 m long, the queued
cars' median, stood s0 apart and were released together with nothing ahead. Under the pooled
fit to the Lankershim followers the start ran back at 30.4 km/h, each car moving off about
0.7–0.84 s after the one ahead, and the queue discharged at 1.66 s". It infers that the set
"discharges the queue about a fifth faster than the 2.09 s these drivers kept", and that
"Moving off from a standstill, these drivers waited about 0.2–0.4 s per car longer than the
model does." Across queues, a faster wave goes with a shorter discharge headway only weakly,
r = −0.22, and it infers that "how a queue's drivers start explains little of how fast it then
flows." The pack exports none of it. Its figures are traffic-design's claims; this corpus
cites them only to compare engine output with.

Read again at b3f596a7, the re-pin. Under "A gentler head", the 1.90 m/s² of the free-start
fits on the head and 3.814 behind give "second to sixth headways were 2.37, 1.97, 1.81, 1.73
and 1.69 s. It discharged at 1.71 s from the fourth position", tagged verified. It ends: "what
sets the discharge, the set's v0 and a or the model's form, is [open]". Read with `git show`
and nothing written.
