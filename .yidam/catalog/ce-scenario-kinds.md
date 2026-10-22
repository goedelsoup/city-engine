---
name: city-engine scenario kinds
description: The scenario kinds city-engine's conformance harness runs, the inputs each reads and the measures it gives.
type: document
location:
  - kind: file
    value: docs/scenario-kinds.md
---

This repository's own documentation of its scenario kinds, read at commit b5254a0. It covers
the six traffic kinds (idm-ring, speed-density-curve, speed-density-point, level-bottleneck,
level-bottleneck-widths, signal-queue-discharge), smart-growth-site, infill-site and
active-travel-volume, and states the rule that a fixture whose scenario lacks an input is
recorded as not runnable.

Read again at c6cf5af. It adds the onramp kind on model/mobil-lane-changing.yml, "built for
the source run behind traffic-design's held-out fixtures `mobil-onramp-peak-rate-p0` and
`-p1`, and no fixture in the pinned pack names it yet". It reads MOBIL's b_safe and delta_a_th
from the set ("the symmetric rules do not read `delta_a_bias`") and 22 parameters from the
scenario: road, ramp and merge-lane geometry, the inflow sweep and ramp inflow in `veh/h`,
politeness, time step, the measuring section and its cells, the shared IDM values, and two
vehicle classes. Its measures are peak_lane_change_rate, "the highest interval rate",
density_at_peak, cells and vehicles_left_waiting.

At 0b1a5df the `onramp` section says the kind "runs the symmetric rules, which the source's
run used, so it does not read `delta_a_bias`".

At 8ea56ec the `onramp` section says ramp vehicles "change out of it by MOBIL's incentive at
p = 0, in place of the scenario's p", by `onramp-ramp-merge`'s `by-incentive-at-p0`, and that
`random` arrivals make each entry a Poisson stream.
