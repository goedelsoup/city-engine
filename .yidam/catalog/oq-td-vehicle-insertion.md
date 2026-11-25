---
name: "Draft open question: what test puts a vehicle onto a lane ahead of a follower"
description: The engine's draft open question for traffic-design on whether a source the corpus holds gives a rule for placing a vehicle at a modelled road's boundary, whether MOBIL's b_safe is the test a placed vehicle meets, and what the IDM asks when a leader appears inside the desired gap.
type: document
location:
  - kind: file
    value: docs/open-questions/traffic-design-vehicle-insertion.md
---

Read at commit 4250ac5f. Written in city-engine's one-step-braking-peak Assessment against
traffic-design at 0bd97e7b. It quotes the IDM node's desired gap and its "collision-free" at
verified, and MOBIL's safety criterion of b_safe, 4 m/s², on the layout after a change, at
verified, with the on-ramp finding's merges. It says the corpus holds no node on bringing a
vehicle onto a modelled road at its boundary. Of the engine it says the lens refuses an insert
only on a kinematic test, even braking at b within the gap less s0, and that the braking-peak
probe at dcfcfce8 reads the simulator rule's one 115 m/s² ask as an insert that test passed: 2.14
m/s to close within 2.33 m, 0.99 m/s² evenly, against a desired gap near 33 m. It asks for a
boundary rule with its span, whether b_safe holds for any vehicle that comes onto a lane, and
what the model does when a leader appears inside the desired gap.
