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

Re-read at d80f821. A near exit line splits the exit 50 or 100 m past the junction and signals it, so traffic past the line queues; it runs at 50 and 100 m, with
offsets of 0, 10 and 20 s and a 30 s green, and 10 s with a 20 s green. At 50 m, offset 10 s,
the mean is 2.127 s, positions 2–6 run 2.08, 2.11, 2.41, 2.93 and 3.26 s, and cars cross at
9.9 m/s; at 100 m, offset 10 s, 1.851 s and 11.0 m/s; at 100 m, offset 20 s, 2.667 s and 7.6
m/s. Offset 20 s at 50 m counts no queue, and a 20 s green counts one at either distance. Three
rows change two inputs: a 1.0 or 1.2 s start delay with the line at 100 m, offset 10 s, gives
1.876 s at 11.9 m/s and 1.960 s at 13.5 m/s, and a of 2 m/s² with it gives 1.939 s, positions
2–6 at 2.68, 2.37, 2.21, 2.12 and 2.05 s, and 12.8 m/s. One row runs a 100 s cycle: "The street's heads moved off on a cycle of about 100 s; the green keeps the base's half." It
gives 1.754 s over 35 queues, the positions unchanged and 12.9 m/s.

Re-read at c052127. A third block "times starts from a standstill to 8 m/s, free and led, as traffic-design counts them on the street". On the base run the 59 heads start free at 3.72
m/s², and 1,624 led starts take a median 1.02 (0.69–1.82 from the 10th to the 90th
percentile); at a of 2.5 and 2.0, the heads take 2.46 and 1.98 and led starts 0.88 and 0.89; a
1 s start delay leaves the heads at 3.72 and led starts at 1.24. The released queue runs once
more: "The head at traffic-design's free-start fit, a median 1.90 m/s² over 240 starts with no one ahead". With its head at 1.90 and the rest at the set's a it gives 29.2 km/h, a 0.92 s
move-off, 1.710 s from position 4, and positions 2–6 at 2.36, 1.97, 1.81, 1.73 and 1.69 s,
against 2.04, 1.78, 1.67, 1.63 and 1.61 s with every car at 3.814. The signal rows are as at
d80f821.

Run again at 5b73837, the base now at the scenario's 100.5 s cycle with 50.25 s of green:
1.754 s from the fourth position over 935 headways in 35 queues, positions 2–6 at 1.95, 1.77,
1.68, 1.65 and 1.65 s, 12.9 m/s at the line. The old timing, a 60 s cycle with 30 s of green,
gives 1.718 s over 873 in 59 queues and 13.1 m/s, positions alike. a 2 m/s² still gives
positions 2–5 at 2.67, 2.36, 2.19 and 2.08 s; v0 13 m/s gives 2.106 s and 9.0 m/s at the line.
The heads' free starts take 3.72 m/s², led starts 0.78 (0.48–1.65) over 1,793. The released
queue is as at the last read.

Run again at 7a86e35, the base with each queue's head at the set's free-start a, 1.9 m/s²,
within the harness's 60 m: 1.773 s from the fourth position over 901 headways in 35 queues,
positions 2–6 at 2.20, 1.92, 1.80, 1.74 and 1.72 s, 12.5 m/s at the line. A "no free start"
row, the harness before this commit, gives 1.754 s, 1.95, 1.77, 1.68, 1.65 and 1.65 s and
12.9 m/s. A 1000 m exit matches the base; a 100 m exit gives 1.718 s and 14.1 m/s, its
positions unchanged. The released queue is as at the last read.
