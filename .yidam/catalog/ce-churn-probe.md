---
name: city-engine churn probe
description: An example that runs the starter city on the lens and counts micro's lane changes as seen step by step, how many go back to the lane left, and how many a queue's head makes on its free start.
type: report
location:
  - kind: file
    value: crates/game/examples/churn-probe.rs
---

Run with `cargo run --release -p game --example churn-probe -- [minutes]`. A change "is a
vehicle on another lane of the same link than the step before. It is a reversal when the
vehicle's next change on that link takes it back to the lane it left, and that within 10 s."
Changes are split "by the vehicle's speed, standing below 0.1 m/s, by whether its lane's line
was green, and by whether it was a queue's head on its free start the step before". "A probe;
output is evidence about the engine, never about cities."

At 191bf1d, run over 60 minutes on main e412d84: "120869 lane changes seen, micro's log 121125
(2611 for routes), by 2413 vehicles", "by a queue's head on its free start 116240", "back to the
lane left: 115608 in all, 115523 within 10 s, the median after 0.05 s", "most changes by one
vehicle: 38: 261". On sim-core at e750323: "4778 lane changes seen, micro's log 4885 (2632 for
routes), by 2117 vehicles", "by a queue's head on its free start 2737", "back to the lane left:
282 in all, 227 within 10 s, the median after 0.90 s", "most changes by one vehicle: 377: 10".
