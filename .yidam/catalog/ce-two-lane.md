---
name: city-engine two-lane example
description: An example that runs one unbalanced two-lane signalized approach on the game's micro defaults, with and without MOBIL lane changes.
type: report
location:
  - kind: file
    value: crates/conformance/examples/two-lane.rs
---

Run with `cargo run --release -p conformance --example two-lane`, read at commit aa08241. With
the defaults (60 s cycle, 30 s green, a car every 2.5 s on the kerb lane and every 10 s on the
outer), it printed: without lane changes, kerb 1,080 and outer 360 veh/h served after 600 s,
337 cars waiting to enter at 3,600 s, 120 crossing on red; with lane changes, 900 and 900
veh/h, none waiting, 1,744 lane changes with 60 cars changing more than once on the approach,
180 crossing on red, and a smallest gap of 2.98 m in both. Its output is evidence about the
engine, never about cities.
