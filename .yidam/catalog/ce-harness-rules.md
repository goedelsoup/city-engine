---
name: city-engine harness rules
description: How the conformance harness runs or judges a fixture where the corpus states no tolerance or definition.
type: document
location:
  - kind: file
    value: conformance/harness.toml
---

Read at commit c17823f. It holds five rules: ring-sample-interval, stopped-threshold,
seyfried-flow-tolerance, land-use-derivation-precision and who-heat-derivation-precision. Each
names its gap, its rationale and the corpus it answers to, and the report names the rule beside
every verdict it touched.
