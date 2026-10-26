---
name: traffic-design finding on the Lankershim signal cycle
description: traffic-design's finding that Lankershim's queue heads moved off on one cycle of about 100 s, read in the sibling corpus at the engine's pin for the signal discharge run's cycle.
type: document
location:
  - kind: file
    value: ../traffic-design/.yidam/corpus/finding/lankershim-signal-cycle.yml
---

Read at traffic-design b06775a9, the engine's pin, with `git show` and nothing written. Tagged
verified, "the heads' move-off times line up best at a cycle of 100.5 s" over the six entry lines, and it infers one cycle of about 100 s "as signals coordinated along an arterial do." The
harness's signal discharge run uses 60 s. The pack exports neither sentence. They are
traffic-design's claims; this corpus cites them only to compare the engine with.

Read again at b3f596a7, the re-pin. Under "Between lines": "The next line's green onset falls
after this one's by 56.4, 14.6, 24.8 and 74.8 s of the cycle", tagged verified, the next line
lying 208 m past northbound 2. "Whether these signals ran a progression for that direction is
[open]." The pack's `lankershim-queue-discharge` scenario now carries the cycle, 100.5 s. Read
with `git show` and nothing written.
