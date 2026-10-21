---
name: traffic-design flow phenomenon on queue discharge at a signal
description: traffic-design's node on how a queue leaves a stop line when the signal turns green, its start-up and its steady rate, read in the sibling corpus at the engine's pin.
type: document
location:
  - kind: file
    value: ../traffic-design/.yidam/corpus/flow-phenomenon/signal-queue-discharge.yml
---

Read at traffic-design d247ce8c, the engine's pin, with `git show` and `yidam`, and nothing
written. It says that when a signal turns green "The first few vehicles are slow to start, and
then the rest pass the line at a near-constant headway". From Kentucky stop-bar headways it
gives, as verified, "2.9 s for the first car, 2.6 s for the second and 2.4 s for the third", and
as inference "Measured against 2.2 s, the first three cars use about 1.3 s more than steady flow
would"; and, as verified, "The report's own lost-time figures for three city groups are 1.2–1.7
s." These are time at the line beyond the steady headway, not time lost on the way against a
desired speed. The pack exports none of them: its Webster model takes lost time L as an input
with no value, and its Lankershim fixture holds positions and headways, not a lost time. Its
figures are traffic-design's claims; this corpus cites them only to say what the engine does not
use.
