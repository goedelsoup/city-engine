---
name: "Draft open question: the scale of Model 26W's employment density, and what its time terms count"
description: The engine's draft open question for travel-demand on whether Model 26W's employment density entered its estimation per employee a square mile, and whether its travel times include out-of-vehicle time.
type: document
location:
  - kind: file
    value: docs/open-questions/travel-demand-employment-density-scale.md
---

Read at commit 89ee4ef. It says the five density nodes give 0.0014 to 0.0023 "per (employees /
square mile)", so that "the term is 0.0023 × 10,000 = 23 on walk and transit at a work zone of
10,000 employees a square mile", where every other coefficient moves a utility "by a few units
at most over an ordinary commute". It tables the mode probe's shares and says, of the printed
unit, that from about 10,000 "no one drives alone, shares a ride or bikes, whatever the trip's
times and costs", a reading it calls "the engine's". It asks whether employees per square mile
is the scale "as it entered the estimation", whether the course gives the variable's mean or
range, whether the density nodes could say the scale is unstated, and whether Model 17W's or
26W's travel time counts out-of-vehicle time. Nothing in it has been written to travel-demand.

Answered at e6b5260, the engine's re-pin, but for the pack: the density nodes say "The label
is not the variable's scale" and that the scale "is not stated", and the pack still gives
1/(employees/mi^2). The draft keeps one question, that the pack say the scale is unstated.
