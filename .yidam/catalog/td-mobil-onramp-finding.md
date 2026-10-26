---
name: traffic-design finding on MOBIL's on-ramp lane-changing rate
description: traffic-design's finding on Kesting, Treiber and Helbing's two-lane on-ramp simulation, read in the sibling corpus at the engine's pin for which MOBIL rules the run behind the held-out fixtures used.
type: document
location:
  - kind: file
    value: ../traffic-design/.yidam/corpus/finding/mobil-onramp-lane-changing-rate.yml
---

Read at traffic-design b06775a9, the engine's pin, with `git show` and nothing written. Its
label says MOBIL "under symmetric rules peaks at about 1,100 lane changes per hour and
kilometre with p = 0 and about 600 with p = 1", and its description, tagged verified, gives the
peaks "Under symmetric rules". Its conditions list ∆a_th and b_safe and no ∆a_bias. Its figures
are traffic-design's claims; this corpus cites them only to say which rules the source's run
used.

Read again at the pin for how often a vehicle may change. Its conditions say "Changes are
instantaneous, checked every step of an explicit 0.25 s update", tagged verified, and name no
least time between one vehicle's changes and no other rule beyond ∆a_th and b_safe.

Read again at b3f596a7, the re-pin. "δ is 4, written into the IDM's equation rather than
listed with the other values", tagged verified, and "So s1 is 0. [inference]". "Whether the
authors' code floored the gap is not stated." And: "No least time between one vehicle's changes
and no delay before a change takes effect is stated. ∆a_th is the only inertia named.
[verified]" The pack's `mobil-onramp-p0` and `-p1` scenarios carry the run, and its fixtures
run on them. Read with `git show` and nothing written.
