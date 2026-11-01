---
name: city-engine slow probe
description: An example that runs one lane from a gate into a signal on the starter city's through timing on both tiers and prints micro's loss against v0 stood, slowing and not and on the lane after, the IDM set's loss slowing to a stand on an empty road, and meso's loss with its start-up as the game charges it and at the set's a, beside what a slowing charge derived from the set would add.
type: report
location:
  - kind: file
    value: crates/game/examples/slow-probe.rs
---

Run with `cargo run --release -p game --example slow-probe`. "One lane from a gate, `length` m,
a link from a gate (200 m) and a city block (120 m), ends at a line on the starter city's
east–west through timing, 25 s green and 5 s amber in 90, and leads on to a lane of 200 m; a
vehicle comes on one every 10 s ... A probe; output is evidence about the engine, never about
cities."

At 613e4dc, on 200 m: micro lost 30.128 s a vehicle on the link, 19.724 stood, 6.600 slowing
and 3.804 not, and 3.079 on the lane after, 33.207 in all, 0.663 of its vehicles standing, and
9.956 s slowing for each that stood; the IDM set slowing from v0 to a stand 200 m ahead on an
empty road loses 8.647 s, 1000 m ahead 9.377. Meso lost 25.707 s on the link; with its start-up
as the game charges it, 6.249 on the lane after, 4.124 of it start-up, 31.956 in all, its
starts 0.693 stands, so a slowing charge from the set would add 5.990 s; at the set's a, 3.526
after, 1.565 start-up, 29.234 in all, 0.528 stands, adding 4.563. On 120 m: micro 24.871 on the
link (15.867, 5.704, 3.300), 2.839 after, 27.709 in all, 0.661 stood, 8.629 s slowing for each;
the set to a stand 120 m ahead 8.149; meso 25.653 on the link, 31.894 in all and 5.637 added as
the game charges its start, 29.175 and 4.294 at the set's a. Its output is evidence about the
engine, never about cities.

At 6a0b85e, by a trial with meso-start-up set to micro-idm-free-acceleration-with-slowing,
uncommitted, meso's start-up as the game charges it charged 10.615 s a vehicle on the lane after
on 200 m, 38.664 in all against micro's 33.207, and 10.601, 38.593 against 27.709 on 120 m.

At d891d08, meso with the start as the game charges it and the set's slowing to a stand, 9.827 s,
charged each vehicle that stood queued at the line charged 13.588 s of start-up a vehicle on 200 m
against 4.124 without it, 0.963 of a slowing for each vehicle sent where 0.663 of micro's stood;
it lost 15.928 on the lane after, 41.635 in all against micro's 33.207; on 120 m 13.570, 15.907,
41.560 against 27.709. The probe does not part the vehicles charged as stood from those held
behind them. The other runs are as before.

At 08080c0, meso with the start as the game charges it and the set's slowing back from a stand,
3.874 s, charged each vehicle crossing on while a queue stands ahead of the link's first cell
held 2.815 s a vehicle on the link before its first cell, and lost 26.159 s on the link against
25.707 without it, 5.880 on the lane after against 6.249, 32.039 in all against 31.956 and
micro's 33.207; on 120 m 25.930, 5.964 and 31.894, the same in all as without it, against
27.709. The other runs are as before.

Its micro source sends a vehicle every 10 s from the run's start and its line's cycle is 90 s, so
micro's vehicles arrive at the same seconds of every cycle, where meso's fluid source spreads its
arrivals over the cycle. At 5d904d8 the discharge probe runs the same road with micro's first vehicle
sent 0 to 9 s into the run, on the mean (see ce-discharge-probe).
