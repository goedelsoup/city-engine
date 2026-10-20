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
