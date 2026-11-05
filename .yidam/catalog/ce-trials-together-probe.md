---
name: city-engine trials-together probe
description: What letting in, falling in, any-lane turns and keeping clear do together to micro's time a vehicle, missed turns and conflicts with walkers
type: report
location:
  - kind: file
    value: crates/game/examples/trials-together-probe.rs
---

# city-engine trials-together probe

`crates/game/examples/trials-together-probe.rs`, in its own words: "What the off-by-default trials do together with letting in, in the starter city from empty at the busiest hour over `minutes` of game time (default 60): for each of `seeds` lens route seeds from 1 (default 8) and each plan, the lens with walkers, as the level has it, and the whole city in view. The plans are letting in, the game's default; letting in with falling in, an off-by-default trial in which a vehicle off course refused a lane nearer its course slows to fall in behind that lane's rearmost vehicle ahead of its rear; letting in with any-lane turns, an off-by-default trial in which a turn may enter any through lane of the street it turns onto, and keeping clear, an off-by-default trial in which a vehicle does not enter a junction it has no room beyond; and all three. Micro's log gives its missed turns, its conflicts under 1 s of post-encroachment time, its crossings of a line on red and its smallest gap; a vehicle's braking in a step is its loss of speed over the step, and a vehicle stands on a junction while below 1 m/s within its own length of the start of a link not from a gate. It prints, for each seed and on the mean over them, by plan: the vehicle-seconds in the city over the vehicles entered, the vehicles entered and gone out, those counts, the hardest braking, and the vehicle-seconds standing on a junction. A probe; output is evidence about the engine, never about cities."

At 62baa79, over 60 minutes and route seeds 1 to 8. The means over the seeds, as the probe prints them:

```
  mean:
   letting in: 190.172 s a vehicle entered; entered 3850.0, gone out 3625.4; missed 127.62, conflicts under 1 s 0.25, crossings on red 0.00, smallest gap 2.12 m, hardest braking 20.36 m/s², standing on a junction 94.9 vehicle-s
   letting in and falling in: 193.760 s a vehicle entered; entered 3850.0, gone out 3624.6; missed 103.75, conflicts under 1 s 0.62, crossings on red 0.00, smallest gap 2.13 m, hardest braking 20.80 m/s², standing on a junction 101.3 vehicle-s
   letting in, any-lane turns and keeping clear: 199.726 s a vehicle entered; entered 3850.0, gone out 3618.6; missed 87.50, conflicts under 1 s 0.25, crossings on red 0.00, smallest gap 2.11 m, hardest braking 20.61 m/s², standing on a junction 99.4 vehicle-s
   all three: 200.815 s a vehicle entered; entered 3850.0, gone out 3611.2; missed 67.25, conflicts under 1 s 0.75, crossings on red 0.00, smallest gap 2.10 m, hardest braking 16.61 m/s², standing on a junction 101.9 vehicle-s
```

With walkers, on the mean of eight seeds over the hour, by plan, letting in gave 190.172 s a vehicle entered and 127.62 missed turns; with falling in 193.760 s and 103.75; with any-lane turns and keeping clear 199.726 s and 87.50; with all three 200.815 s and 67.25. All three missed fewer than letting in on every seed and took longer a vehicle on every seed. Conflicts under 1 s were 0.25, 0.62, 0.25 and 0.75 a run, no plan crossed a line on red, the smallest gap was 2.10 to 2.13 m, and the hardest braking 16.61 to 20.80 m/s². The first two plans match the fall-in probe.

Run as `-- 60 4` at e63e0128 with micro-give-way-at-b-safe at b-safe and again at none: with
walkers, on the mean of four seeds, letting in and falling in gave 222.025 s a vehicle entered,
181.25 missed, conflicts under 1 s 0.25 and the hardest braking 64.39 m/s² with it, and
218.058 s, 181.75, 0.75 and 38.89 m/s² without; letting in alone 212.526 s, 240.50 missed and
0.25 conflicts with it, and 209.949 s, 232.50 and 1.75 without. No plan crossed a line on red.
