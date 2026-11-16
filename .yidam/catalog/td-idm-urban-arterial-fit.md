---
name: traffic-design finding on the IDM fit to Lankershim's followers
description: traffic-design's finding that the IDM, fitted to car following on Lankershim Boulevard, takes T near 1.1 s and s0 near 3 m and leaves a, b and v0 loosely pinned, read in the sibling corpus at the engine's pin.
type: document
location:
  - kind: file
    value: ../traffic-design/.yidam/corpus/finding/idm-urban-arterial-fit.yml
---

Read at traffic-design 0bd97e7b, the engine's pin, with `git show` and nothing written. It
gives, tagged verified, that the trajectories were "Cut into runs of a car behind one leader
in its lane, at least 15 s long and reaching 5 m/s", 2,015 segments and 86,050 s, in which
"The follower's median speed is 4.2 km/h and its 95th percentile 52.3 km/h, and it stands
still 47% of the time." Of the pooled fit: "The IDM, with δ = 4, was simulated behind each
recorded leader and fitted to the gap over all segments at once. From a city start it gives
T 1.114 s, s0 2.983 m, a 3.814 m/s², b 1.086 m/s² and v0 19.99 m/s (72 km/h), with an RMS gap
error of 4.63 m." At inference it holds that the data "do not pin a or b: following in a
queue seldom shows a car accelerating freely or closing on a stopped one", and that the
fitted v0 "is a setting the data never test, not a desired speed".
