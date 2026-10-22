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
