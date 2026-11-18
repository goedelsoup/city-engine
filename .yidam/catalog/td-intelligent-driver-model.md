---
name: traffic-design model node on the intelligent driver model
description: traffic-design's node on the IDM, read in the sibling corpus at the engine's pin for what it holds on v0 and on a reaction time for drivers moving off in a queue.
type: document
location:
  - kind: file
    value: ../traffic-design/.yidam/corpus/model/intelligent-driver-model.yml
---

Read at traffic-design d247ce8c, the engine's pin, with `git show` and nothing written. It
says, as inference, "So v0 belongs to the street's speed limit, not to a fit." It holds that
the model "has no reaction time, and real following does not ask for one", tagged verified
from the Lankershim fit, and as inference that "the delay-free form stands for drivers whose
anticipation covers their reaction time. Starting from a standstill, it does not cover it."
From its released Lankershim queue it infers "So a set fitted to following discharges a signal
queue about a fifth too fast." Its finding on the Lankershim fit says, tagged verified, "no
speed limit is stated in the metadata", and that the fitted v0 "is a setting the data never
test, not a desired speed" as inference. The pack exports the node's model and sets, not these
sentences. They are traffic-design's claims; this corpus cites them only to compare the
engine with.

Read again at b06775a9 for the form of the desired gap. Its formulation, tagged verified,
writes "s* = s0 + s1·√(v/v0) + T·v + v·Δv / (2√(a·b))", with no floor on the dynamic part,
and the parameter nodes intelligent-driver-model-delta and -s1 give the Table I values 4 and
0 m. Read with `git show` and nothing written.

Read again at b06775a9 for Table I on the ring and a behind the first car. Tagged verified:
"Run on Sugiyama's 230 m ring with the Table I parameters unchanged, it forms jams that move upstream at 10–14 km/h. But the cars average about 7 km/h, not 30", and "Whether any car stops depends on the random draw of the start." It infers "So a city street is described by a of about 2 for the first car away and 2.5–4 behind it", from one arterial's morning peak. Read with `git show` and
nothing written.

Read again at 0bd97e7b, the engine's pin, for the floor and the authors' simulator. Tagged
verified: "The authors' simulator code floors it as the corpus's calculators do: s* = s0 +
max(0, v·T + v·Δv/(2√(a·b))), with the gap in the interaction term floored at s0. Above v0 its
free term is linear, a(1 − v/v0), not the power law, and the result is clipped at −18 m/s²",
with its source traffic-simulation.de at d8966b40, models.js lines 176–183; as inference, "That
is the code of 2026, not of the 2006 runs, so it shows how the authors run the model now, not
that the papers' figures used the floor"; and "How far the floor moves a published run's figures
is [open]". Its first paragraph calls the model "collision-free" at verified, and its
formulation writes the acceleration with no bound. Read with `git show` and nothing written.
