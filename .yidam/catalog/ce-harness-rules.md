---
name: city-engine harness rules
description: How the conformance harness runs or judges a fixture where the corpus states no tolerance or definition.
type: document
location:
  - kind: file
    value: conformance/harness.toml
---

Read at commit b5254a0. It holds thirteen rules: ring-sample-interval, stopped-threshold,
seyfried-flow-tolerance, land-use-derivation-precision, who-heat-derivation-precision, and
eight for the signal-queue-discharge runner: signal-discharge-cycle, -green,
-arrival-headway, -approach-length, -exit-length, -duration, -time-step and
-stop-decision-set. Each names its gap, its rationale and the corpus it answers to, and the
report names the rule beside every verdict it touched.

Read again at 0fcb103. It holds 24 rules: the thirteen above, and eleven for the onramp kind,
onramp-acceleration-exponent (4), -jam-distance-sqrt-term (0 m), -ramp-length (200 m),
-arrivals ("regular"), -ramp-merge ("change-when-safe"), -inflow-step (100 veh/h), -warm-up
(900 s), -duration (3600 s), -seed (1), -density-interval (0.002 1/m, "2 vehicles per km and
lane, the width the markers suggest") and -min-cells (5). For onramp-ramp-merge the rationale
says ramp vehicles change out of the merge lane "whenever MOBIL's safety criterion allows,
whatever the incentive. That is the engine's reading of p = 0 merging, at [inference]".

At 6ecf6d5, `onramp-ramp-merge` is `by-incentive-at-p0`: ramp vehicles "change out of it by
MOBIL's incentive with p = 0, in place of the scenario's p; nothing else moves them", read as
"the plainer reading of the run, at [inference]". The earlier `change-when-safe` "stood while
the engine's MOBIL took one politeness for a whole run, and remains a value the harness can
run". `onramp-arrivals` may also be `random`; it stays `regular`.

Read again at 5b73837. signal-discharge-cycle, onramp-acceleration-exponent and
onramp-jam-distance-sqrt-term are gone, since the pack's scenarios now state the cycle, δ and
s1, and 21 rules remain. signal-discharge-green is 50.25 s, its gap "The scenario states the
cycle the street's queue heads moved off on, 100.5 s, but no green", its rationale "Half the
scenario's cycle: the whole standing queue, about 20 cars on the Lankershim set, discharges in
it".

Read again at d547824. It holds 22 rules. signal-discharge-free-start-clear-distance, 60 m,
gap_kind unexported, omits nothing from the scenario: its span is the finding's "One is free
when no vehicle is within 60 m ahead throughout it", at verified, and its rationale says "On
the harness's clear exit the previous queue has gone, so every head moves off free." check-spans
holds it to finding/idm-red-light-start-stop.yml from this commit.
