---
name: traffic-design performance measure on post-encroachment time
description: traffic-design's node defining post-encroachment time and what is known of its thresholds, read in the sibling corpus at the engine's pin.
type: document
location:
  - kind: file
    value: ../traffic-design/.yidam/corpus/performance-measure/post-encroachment-time.yml
---

Read at traffic-design d247ce8c, the engine's pin, with `git show` and nothing written. It
defines PET, tagged verified from FHWA-HRT-08-051, as "the time between when the first vehicle
last occupied a position and the time when the second vehicle subsequently arrived to the same
position. A value of zero indicates a collision." It records, verified, that "FHWA's SSAM
screens at 5.0 s", that a drone study "saw minima of 0.8 s at the end of yellow", and holds
"Which PET value separates a serious conflict from ordinary close following" as [open]. The
pack does not export it. Its definition is traffic-design's; this corpus cites it for what the
engine's conflict log measures, and no threshold from it is adopted.

Read again at b06775a9, the engine's pin, with `git show` and nothing written. It still says
"Which PET value separates a serious conflict from ordinary close following is still [open]."
