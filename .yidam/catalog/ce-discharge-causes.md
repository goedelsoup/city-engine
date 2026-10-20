---
name: city-engine discharge-causes example
description: An example that reruns the signal-queue-discharge scenario on the Lankershim set with one input varied at a time, and prints what each run discharged.
type: report
location:
  - kind: file
    value: crates/conformance/examples/discharge-causes.rs
---

Run with `cargo run --release -p conformance --example discharge-causes`, read at commit
fd6676e. Each line gives one run's mean headway from the fourth position, the counted headways
and queues, the mean headways at positions 2–6 and the median speed at which counted cars'
rears cross the line. The varied values are probes, not values the engine adopts. Its output
is evidence about the engine, never about cities.
