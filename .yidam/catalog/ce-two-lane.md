---
name: city-engine two-lane example
description: An example that runs one unbalanced two-lane signalized approach on the game's micro defaults, with and without MOBIL lane changes, and at p 0 and 1 as probes.
type: report
location:
  - kind: file
    value: crates/conformance/examples/two-lane.rs
---

Run with `cargo run --release -p conformance --example two-lane`, read at commit 39c45bf, after
the fix at 24a1ac7. With the defaults (60 s cycle, 30 s green, a car every 2.5 s on the kerb
lane and every 10 s on the outer), it printed: without lane changes, kerb 1,080 and outer 360
veh/h served after 600 s, 337 cars waiting to enter at 3,600 s, 120 crossing on red; with
lane changes at p 0.5, 900 and 900 veh/h, none waiting, 540 lane changes with no car changing
more than once on the approach, 180 crossing on red. Under "probes, not adopted", p 0 gave the
same as p 0.5, 540 changes; p 1 gave 840 and 960 veh/h and 1,306 changes, again with no car
changing more than once, and 121 crossing on red. The smallest gap was 2.98 m in every run.
Read at aa08241, before the fix, the p 0.5 run had made 1,744 changes, with 60 cars changing
more than once. Its output is evidence about the engine, never about cities.
