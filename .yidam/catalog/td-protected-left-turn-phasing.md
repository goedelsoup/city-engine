---
name: traffic-design control scheme on protected left-turn phasing
description: traffic-design's node on giving the turn across oncoming traffic its own arrow, read in the sibling corpus at the engine's pin.
type: document
location:
  - kind: file
    value: ../traffic-design/.yidam/corpus/control-scheme/protected-left-turn-phasing.yml
---

Read at traffic-design d247ce8c, the engine's pin, with `git show` and nothing written. It
describes "a signal phase in which drivers turning across the opposing traffic have a green
arrow while opposing traffic and the crossing pedestrians they would meet are held. In
right-hand traffic this is the left turn." It records, inferred, that "Under protected-only
phasing, that arrow is the only time the turn may be made", and that "Taking the turn out of
the permissive period removes the gap choice against oncoming traffic and the conflict with
pedestrians crossing on the same green". It records verified crash modification factors for
adding protection (0.942 for vehicle–vehicle injury crashes) and holds whether protected-only
phasing reduces pedestrian crashes as [open]. Its maneuver node,
maneuver/far-side-turn-across-oncoming.yml, says a permissive turn's choice "is a gap
acceptance", and the pack exports no vehicle gap-acceptance model. This corpus cites the node
for what protected phasing takes out of the driver's task; no crash factor from it is adopted.

Read again at b06775a9, the engine's pin, with `git show` and nothing written. It still says
"Whether protected-only phasing, kept apart from protected/permissive, reduces pedestrian
crashes is still [open] here." The starter city's turns have been protected/permissive since
4d28028, so this corpus now cites the node for that question on the permissive decision.

Read again at b3f596a7, the engine's pin, with `yidam query` and nothing written, for the
arrow's end. It holds, verified to the manual, "A red clearance after the protected arrow is
permitted but not required." Of what drivers do as the arrow ends it gives only the authors'
guess, "pedestrians crossing against the signal during the arrow, or drivers turning fast as the
arrow ends", and "Neither is observed. [open]".

Read again at 0bd97e7, the engine's pin from f9b44eba, with nothing written. The node now holds
Chen, Chen and Ewing's study of 68 New York City intersections. Its abstract says "the
protected-only signal phasing does reduce the left-turn crashes and pedestrian crashes" and that
"this reduction was offset by a possible increase in over-taking crashes", verified. The node
reads that as the pedestrian benefit's direction under protected-only, for New York. It gives no
size, no interval and no split of the 68 sites by form, and holds the size and its reach outside a
city that bans right turn on red open.
