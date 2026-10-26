---
name: traffic-design finding on Lankershim queue discharge
description: traffic-design's finding on queue discharge on Lankershim Boulevard in 2005, read in the sibling corpus at the engine's pin.
type: document
location:
  - kind: file
    value: ../traffic-design/.yidam/corpus/finding/lankershim-queue-discharge.yml
---

Read at traffic-design d247ce8c, the engine's pin, with `git show` and nothing written. It
gives, tagged verified, the mean rear-to-rear headway of queued through cars by position: 2.68
s for the second, 2.39 for the third, 2.21 for the fourth, 2.09 for the fifth and 1.85–2.07 for
the sixth to eighth; 2.09 s from the fourth on; and "Through cars cross the line at a median
9.5 m/s from the fourth position on." The pack exports only the 2.09 s mean, as the fixture
lankershim-discharge-headway. The finding's figures are traffic-design's claims; this corpus
cites them only to compare engine output with.

Read again at b06775a9 for the traffic past the line. Tagged verified: "The traffic is "primarily congested", per the dataset's metadata, though cars held up past the line are dropped." Read with `git
show` and nothing written.

Read again at b3f596a7, the re-pin, for the road past the line. Tagged verified: "As its
front crossed, 47 of the 106 heads had no vehicle within 60 m ahead", and "Northbound into
intersection 2, 57 of 58 heads reached the next line, 208 m on, without standing". Tagged
inference: "the 9.5 m/s crossing speed is the queue's own, not a hold-up beyond it". Read with
`git show` and nothing written.
