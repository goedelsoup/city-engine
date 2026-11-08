---
name: traffic-design's speed choice under a signed limit
description: traffic-design's behavior node on driver speed choice and its control-scheme node on a signed area-wide low speed limit, read in the sibling corpus at the engine's pin, for how far mean speed fell when a limit was cut on unchanged streets.
type: document
location:
  - kind: file
    value: ../traffic-design/.yidam/corpus/behavior/speed-choice.yml
    description: the speed choice node
  - kind: file
    value: ../traffic-design/.yidam/corpus/control-scheme/signed-area-wide-low-speed-limit.yml
    description: the signed limit node
---

Read at traffic-design d51c46fb, the engine's pin, with `git show`, and nothing written. The
speed choice node holds, as verified, that a cut in the signed limit on unchanged streets
"lowered mean speed by 1.34 mph (95% CI 0.95–1.72) in Edinburgh, from 23.63 mph", and that in
Wales a cut from 30 to 20 mph "lowered the weighted mean on 38 main roads from 28.5 to 25.1
mph". It infers "So a 10 mph cut in the limit brought about 1.3–3.4 mph, a seventh to a third
of the cut." The signed limit node holds, as verified, "Streets that averaged at least 24 mph
before fell 2.03 mph, and those below 24 mph fell 0.72 mph.", that "Weekly volume fell 2.4%,
which was not significant.", and infers "So the sign shifts speed choice without bringing the
typical street to the limit." Neither node says how the speed a driver chooses follows a limit
set below it, and the pinned pack exports neither node.

Read as shares of the excess over the new limit, which is the engine's reading, the Welsh mean
fell 3.4 mph of the 8.5 mph by which 28.5 mph stood over 20 mph, 0.40, and Edinburgh's 1.34 mph
of the 3.63 mph by which 23.63 mph stood over 20 mph, 37%.
