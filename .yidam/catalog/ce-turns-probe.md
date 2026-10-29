---
name: city-engine turns probe
description: An example that runs the starter city on the lens and counts the turns micro's vehicles take, their lane changes and missed turns, and how far their turning shares are from meso's.
type: report
location:
  - kind: file
    value: crates/game/examples/turns-probe.rs
---

Run with `cargo run --release -p game --example turns-probe`. It "Runs the starter city on the
lens, counting the turns micro's vehicles take, their lane changes and the turns they miss, and
how far their turning shares are from meso's". "A probe; output is evidence about the engine,
never about cities."

At main 487c62a it printed "lane changes 55784, for routes 1692, missed turns 14; micro's turns
differ from meso's by 0.047". On sim-core at dfcefb5, "lane changes 71220, for routes 1778,
missed turns 20; micro's turns differ from meso's by 0.047".
On sim-core at e750323, "lane changes 3195, for routes 1768, missed turns 17; micro's turns
differ from meso's by 0.047".
