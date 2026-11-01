---
name: city-engine queue-start probe
description: An example that releases a standing queue of 18 on micro on to 3000 m and on to a city block, and prints what each car loses against v0 beyond the line beside the lone-car loss meso's start-up charges, and each tier's seconds lost per vehicle beyond the line under three start charges.
type: report
location:
  - kind: file
    value: crates/game/examples/queue-start-probe.rs
---

Run with `cargo run --release -p game --example queue-start-probe`. "On the 3000 m lane, for
each car stood in the queue when the line turns green, in order from the line, it prints its
speed at the line and the seconds it loses against v0 from crossing the line, ∫(1 − v/v0) dt,
at each 500 m and the far end, beside what the IDM set loses accelerating on an empty road from
its speed at the line ... A probe; output is evidence about the engine, never about cities."

At 9dba467, on the IDM set (a 3.814, free-start a 1.900, v0 19.99 m/s), 18 cars stood at the
green. The head crossed at 3.42 m/s and lost 4.32 s, against 4.308 for a lone car from that
speed at the free-start a. The followers crossed at 6.44 to 12.40 m/s and lost 4.50 to 9.24 s
by 500 m and 7.17 to 27.20 s by 3000 m, rising with their place in the queue, against 1.35 to
3.10 s for a lone car from their speeds at the free-start a; the second car's loss grew by
0.88, 0.61, 0.48, 0.40 and 0.30 s in each 500 m after the first. Seconds lost beyond the line
for each of the 18, the vehicle-seconds less the length at v0: on 3000 m micro 18.236, meso
with its start-up as the game charges it 21.824, at the set's a 18.848 and with none 16.100;
on 120 m micro 2.078, meso 6.502, 3.566 and 1.636. Its output is evidence about the engine,
never about cities.

At 6a0b85e, by a trial with meso-start-up set to micro-idm-free-acceleration-with-slowing,
uncommitted, meso with its start-up as the game charges it lost 28.620 s for each of the 18 on
3000 m against micro's 18.236, and 13.372 on 120 m against 2.078.

At d891d08, meso with the start as the game charges it and the set's slowing to a stand charged
each vehicle that stood queued at the line lost 31.606 s for each of the 18 on 3000 m against
micro's 18.236, and 16.363 on 120 m against 2.078. The other runs are as before.

At 08080c0, meso with the start as the game charges it and the set's slowing back from a stand
charged each vehicle crossing on while a queue stands ahead of a link's first cell lost 21.824 s
for each of the 18 on 3000 m and 6.502 on 120 m, the same as without it. The other runs are as
before.

At 768699b, meso with the start as the game charges it and the set's free-start head lag taken
against the curve's capacity and carried past it lost 23.686 s for each of the 18 on 3000 m and
8.365 on 120 m, against 21.824 and 6.502 with the lag as the game charges it. The other runs are
as before.
