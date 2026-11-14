---
name: "Draft open question: land-use-activity's design measures"
description: The engine's draft open question for land-use-activity on exporting the design dimension's effects on VMT and walking, on what Clifton's Model I is for in an engine, and on what counts as an intersection.
type: document
location:
  - kind: file
    value: docs/open-questions/land-use-activity-design-measures.md
---

Read at commit 2c6aeb47. It says the pack at f966ab04 exports eight effects and none whose
cause is the design dimension, though the design node carries Ewing and Cervero's −0.12 of
VMT and 0.39 of walking to intersection density, both verified; and that of Clifton's Model I
it exports one parameter, the standardized coefficient on intersection density, −0.117, which
the corpus's own node says is not applied on its own, while β0 to β3, the hour, the land uses
and the half-mile buffer stay in unexported nodes. It asks three things: whether the two
design effects could be exported as the density and accessibility effects were, with the
elasticity, unit 1; what the model is for in an engine, whether β0 to β3 with their unit, the
buffer, the land uses and the hour are exported so an engine could apply it to a matching
use, or whether the corpus says it is compared with and not applied, in which case the
engine's reading of β_std as a comparator stands; and what counts as an intersection, where a
bend, a gate and a dead end are not and three legs is the engine's choice. It says the engine
measures the density and adjusts nothing by it, prints the corpus's two elasticities beside
its own and fits nothing to them. Its engine evidence is the design measures probe at
07e5023d, and the gameplay defaults it reads around the pack are from 7e1e4bbd. Nothing in it
has been written to land-use-activity.

Re-read at df5972c2. Its status says it is answered at e9ee8a9b, the engine's re-pin at
land-use-activity's f4f05c1, the corpus's phase design-effects settled at 42eb3f5: design's
effects exported with their bases, Model I held to apply only to the 5 to 6 p.m. rate at LU
851, 925 and 932 and its coefficients still unexported, and what counts as an intersection
[open] in the design node, so intersection-legs stands on that claim. The engine retired the
two elasticity defaults and reads the pack's effects, fitted to nothing.
