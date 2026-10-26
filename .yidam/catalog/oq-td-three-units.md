---
name: "Draft open question: three units the engine schema now lists"
description: The engine's draft open question for traffic-design on exporting the values its pack held out for want of 1/m, veh/h and 1/(h*km), and on the scenario for its MOBIL on-ramp fixtures.
type: document
location:
  - kind: file
    value: docs/open-questions/traffic-design-three-units.md
---

Read at commit c6cf5af. It asks four things. Should the pack map m⁻¹ to `1/m` and export the
Zgonnikov distance terms and the optimal-velocity tanh slope? Should it export the two MOBIL
fixtures in `1/(h*km)` with the inflows in `veh/h`, saying whether they are per lane? Would the
scenario take the engine's `onramp` kind and its parameter names, set out in a table with the
decision's values? And "Does the source's on-ramp run use the symmetric rules or the asymmetric
ones?", since the pack's set "carries Δa_bias 0.3 m/s², which belongs to the asymmetric,
keep-right rules" and the engine runs the symmetric ones. It gives the engine's peaks on four
seeds, 1,625–1,799 at p 0 and 800–824 at p 1, against bands 1,050–1,150 and 550–650, as
evidence about the engine, and says "the two fixtures would land as two failing outcomes".
Not carried over.

Read again at 0b1a5df. The question on symmetric or asymmetric rules is withdrawn: "the
finding answers it". It adds the keep-right probe's peaks, 1,882–2,077 at p 0 and 574–592 at
p 1, says the p 1 figure "falls inside its band, but the source's run is symmetric, so the
fixtures stay on the symmetric rules and this is not a match", and leaves the cause "open on
the engine's side". Not carried over.

Read again at 8ea56ec. It gives the peaks under both merge readings, 1,631–1,794 and 794–825
by incentive, quotes the source's asymmetric maxima, and says "the engine runs high under both
sets of rules, by about 30–60% in each of the four cases". It concludes that "the engine's
excess sits in free-flowing traffic, among vehicles of mixed speeds, upstream of the merge.
Neither the merge nor the spacing of arrivals explains it." Not carried over.

Read again at e720625. It adds a fourth question, whether the source "keeps a vehicle from
changing lane again soon after a change, beyond MOBIL's threshold Δa_th", noting that "an
answer could not close the p 1 gap alone", and a table of who changes lane at 1,000 an hour
and lane. It says the quick changes back "are the engine's MOBIL doing what its incentive
criterion asks, not a fault in how it applies it", and that at p 1 "the engine still runs
about a third above the band". Not carried over.

Read again at 32408c1. It adds a fifth question, whether the source gives "the IDM's δ and s1
for the run, and say whether the dynamic part of the desired gap s* is floored at zero", and a
table of peaks under each replaced. It says "the p 1 fixture cannot tell the engine's MOBIL
from these readings of the IDM until the run's IDM is known, while the p 0 excess holds under
every reading tried". Not carried over.

Read again at 01056c7. It adds the section "The update, on the engine", with peaks under
forward Euler and a 0.1 s step, and says "on the engine, as in the source, the update and its
step make only a marginal difference, and they do not explain the excess. This asks nothing
new of this corpus." Not carried over.

Read again at b7ab3dd. Its status: "answered at traffic-design `b3f596a7`, the engine's
re-pin". The two MOBIL fixtures are exported "on two scenarios of kind `onramp`", and both run
from the re-pin.
