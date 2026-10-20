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
Re-read at 83d1648. Each line also gives the median time between move-offs of counted cars,
and the start delays run 0.5, 0.8, 1.0, 1.2 and 1.5 s. A second block releases a standing queue
of fifteen 4.42 m cars with nothing ahead, as traffic-design's calculator did, at start delays
of 0, 0.8, 1.0 and 1.2 s, and gives the wave's speed, the median move-off and the mean headway
from the fourth position. With no delay: 30.4 km/h, 0.89 s and 1.663 s. A 0.8 s delay gives the
signal run a 1.05 s median move-off and a mean of 1.744 s, crossing at 13.6 m/s, and the
released queue 25.4 km/h, 1.05 s and 1.694 s. The base run's median move-off is 0.90 s.
