---
name: "Draft open question: Lankershim discharge shape"
description: The engine's draft open question for traffic-design on what the Lankershim queue-discharge fixture should hold the engine to.
type: document
location:
  - kind: file
    value: docs/open-questions/traffic-design-discharge-shape.md
---

Read at commit dc3f108. It sets out the discharge-causes runs and asks three things. Can the
pack export the finding's crossing speed and position headways as measures? What does the
corpus hold on v0 for the Lankershim set? Does it hold a start-up reaction time? Nothing in
it has been written to traffic-design.
Revised for this commit's phase, micro-discharge-headway. It now sets out what traffic-design
already holds at the pin: v0 tied to a speed limit the Lankershim data do not state, the
calculator's released queue, and the inferred late start. It also sets out the engine's runs
against these. Its questions become four:
- the two measures;
- whether the corpus holds the street's limit;
- whether the calculator agrees that a start delay matching the street's move-off leaves the
  mean near 1.74 s;
- whether the released queue's move-off interval should read 0.7–0.84 s or about 0.88 s.

Nothing in it has been written to traffic-design.
Marked answered at commit 6f0a480. traffic-design took up all four questions in its phase
engine-pack-discharge-measures, ending at 3cfc473c. Its pack at c5d4d6b3 adds the line speed
and position headways as fixtures and says the set's v0 is untested. Its phase reads that a
start held to the street's 1.06 s move-off "leaves the fit's queue at 1.70 s, so the late start
no longer stands as the cause". The move-off is 0.88 s, not 0.7–0.84 s.
