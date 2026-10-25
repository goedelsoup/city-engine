---
name: traffic-design finding on starts and stops on Lankershim
description: traffic-design's finding on cars starting from a standstill and stopping on Lankershim, free and led, and the IDM's free-road start, read in the sibling corpus at the engine's pin.
type: document
location:
  - kind: file
    value: ../traffic-design/.yidam/corpus/finding/idm-red-light-start-stop.yml
---

Read at traffic-design b06775a9, the engine's pin, with `git show` and nothing written. A start
runs from a standstill to 8 m/s. "One is free when no vehicle is within 60 m ahead throughout it, as for the first car at a red light or on the green, and led otherwise." Tagged verified, "A free start's mean acceleration to 8 m/s has a median of 1.78 m/s² (1.33–2.67 from the 10th to the 90th percentile), against 1.60 led (0.94–2.29)." Fitted to each free start alone,
the IDM's free-road start takes, tagged verified, a "with a of 1.90 m/s² at the median (1.32–2.46)". The pack exports none of these. They
are traffic-design's claims; this corpus cites them only to compare the engine with.
