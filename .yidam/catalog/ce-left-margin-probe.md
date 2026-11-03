---
name: city-engine left-margin probe
description: An example that asks micro's left-turners on the link to their left turn in the starter city, while they give way at the line or approaching it, what they wait on, the gap or the turn headway, and on the gap by the gap in hand, by the left turn's signal state, over lens route seeds.
type: report
location:
  - kind: file
    value: crates/game/examples/left-margin-probe.rs
---

# city-engine left-margin probe

`crates/game/examples/left-margin-probe.rs`, in its own words: "What micro's left-turners on the link to their left turn wait for while they give way, at the line or approaching it, by the state of the left turn's signal, on a link from a gate to a signal or between signals, over route seeds, in the starter city from empty at the busiest hour over `minutes` of game time (default 60): for each of `seeds` lens route seeds from 1 (default 6), the lens with walkers, as the link probe runs it. Left turns and their states are the left-head probe's, by micro's own crossings. On each step, each left-turner micro's log names giving way, on the link and bound for the link the left turn goes to, at the line, within 8 m of its lane's end, or approaching it, farther back and able to stop short of it, is asked what it judges (`MicroSim::yield_margins`): the seconds after it would reach the point that the first vehicle bound across does, against the critical gap, and the seconds after the last to cross its lane's end that it would, against the turn headway. Its step is counted, times the step, as waiting on the gap alone, on the headway alone, on both, or on neither; and its time waiting on the gap by the gap in hand, below 0 s (the vehicle across arriving first), 0 to 2 s, 2 s to the critical gap, and none bound across; approaching, also its speed times the step. It prints, for each seed and on the mean over them, by the kind of link, the left turns watched, the critical gap and turn headway, and, by state and place, the seconds of the state a left turn, the seconds a left turn left-turners gave way on each, and on the gap by the gap in hand, and the mean speed of those approaching. A probe; output is evidence about the engine, never about cities."

At f33ee78, over 60 minutes and route seeds 1 to 8. Micro alone is stepped; meso is built only to find the left turns. The probe first prints "critical gap 4.50 s, turn headway 2.50 s". The means over the seeds, as the probe prints them:

```
  mean:
    from a gate: 12 left turns
      red, 1840 s a left turn:
        at the line: giving way 0.0 s; on the gap alone 0.0, the headway alone 0.0, both 0.0, neither 0.0
          on the gap, in hand below 0 s 0.0, 0 to 2 s 0.0, 2 s to the critical gap 0.0; met with none bound across 0.0
        approaching: giving way 0.0 s; on the gap alone 0.0, the headway alone 0.0, both 0.0, neither 0.0
          on the gap, in hand below 0 s 0.0, 0 to 2 s 0.0, 2 s to the critical gap 0.0; met with none bound across 0.0
          at 0.0 m/s on the mean
      arrow, 560 s a left turn:
        at the line: giving way 9.8 s; on the gap alone 9.8, the headway alone 0.0, both 0.0, neither 0.0
          on the gap, in hand below 0 s 0.8, 0 to 2 s 6.9, 2 s to the critical gap 2.1; met with none bound across 0.0
        approaching: giving way 96.5 s; on the gap alone 95.1, the headway alone 0.0, both 1.3, neither 0.0
          on the gap, in hand below 0 s 65.4, 0 to 2 s 17.9, 2 s to the critical gap 13.2; met with none bound across 0.0
          at 14.7 m/s on the mean
      permissive, crossing in use, 562 s a left turn:
        at the line: giving way 138.1 s; on the gap alone 138.1, the headway alone 0.0, both 0.0, neither 0.0
          on the gap, in hand below 0 s 90.9, 0 to 2 s 40.2, 2 s to the critical gap 7.0; met with none bound across 0.0
        approaching: giving way 108.0 s; on the gap alone 107.9, the headway alone 0.1, both 0.0, neither 0.0
          on the gap, in hand below 0 s 102.1, 0 to 2 s 2.4, 2 s to the critical gap 3.4; met with none bound across 0.0
          at 12.5 m/s on the mean
      permissive, crossings free, 638 s a left turn:
        at the line: giving way 86.7 s; on the gap alone 85.9, the headway alone 0.5, both 0.1, neither 0.2
          on the gap, in hand below 0 s 71.2, 0 to 2 s 10.3, 2 s to the critical gap 4.5; met with none bound across 0.5
        approaching: giving way 67.0 s; on the gap alone 59.8, the headway alone 6.6, both 0.4, neither 0.2
          on the gap, in hand below 0 s 49.3, 0 to 2 s 6.0, 2 s to the critical gap 4.9; met with none bound across 5.2
          at 12.3 m/s on the mean
    between signals: 24 left turns
      red, 1840 s a left turn:
        at the line: giving way 0.0 s; on the gap alone 0.0, the headway alone 0.0, both 0.0, neither 0.0
          on the gap, in hand below 0 s 0.0, 0 to 2 s 0.0, 2 s to the critical gap 0.0; met with none bound across 0.0
        approaching: giving way 0.0 s; on the gap alone 0.0, the headway alone 0.0, both 0.0, neither 0.0
          on the gap, in hand below 0 s 0.0, 0 to 2 s 0.0, 2 s to the critical gap 0.0; met with none bound across 0.0
          at 0.0 m/s on the mean
      arrow, 560 s a left turn:
        at the line: giving way 15.0 s; on the gap alone 14.7, the headway alone 0.0, both 0.3, neither 0.0
          on the gap, in hand below 0 s 0.8, 0 to 2 s 11.8, 2 s to the critical gap 2.4; met with none bound across 0.0
        approaching: giving way 9.6 s; on the gap alone 6.3, the headway alone 0.0, both 3.3, neither 0.0
          on the gap, in hand below 0 s 0.0, 0 to 2 s 3.3, 2 s to the critical gap 6.3; met with none bound across 0.0
          at 5.2 m/s on the mean
      permissive, crossing in use, 546 s a left turn:
        at the line: giving way 97.1 s; on the gap alone 97.1, the headway alone 0.0, both 0.0, neither 0.0
          on the gap, in hand below 0 s 65.2, 0 to 2 s 29.9, 2 s to the critical gap 2.0; met with none bound across 0.0
        approaching: giving way 122.6 s; on the gap alone 122.5, the headway alone 0.0, both 0.0, neither 0.0
          on the gap, in hand below 0 s 116.8, 0 to 2 s 3.8, 2 s to the critical gap 2.0; met with none bound across 0.0
          at 9.2 m/s on the mean
      permissive, crossings free, 654 s a left turn:
        at the line: giving way 71.6 s; on the gap alone 70.9, the headway alone 0.4, both 0.0, neither 0.1
          on the gap, in hand below 0 s 62.9, 0 to 2 s 6.0, 2 s to the critical gap 2.1; met with none bound across 0.4
        approaching: giving way 52.2 s; on the gap alone 45.3, the headway alone 6.2, both 0.5, neither 0.2
          on the gap, in hand below 0 s 39.6, 0 to 2 s 3.6, 2 s to the critical gap 2.6; met with none bound across 4.7
          at 8.6 m/s on the mean
```

At the line, micro's left-turners give way 138.1 vehicle-seconds a left turn in the permissive part with a crossing in use and 86.7 with the crossings free from a gate, 224.8 in all, and 97.1 and 71.6 between signals, 168.7 in all; on the arrow 9.8 and 15.0, nearly all with 0 to 2 s in hand; never at red. Almost all of it is on the gap: in the permissive part at the line, 162.1 of the 224.8 from a gate and 128.1 of the 168.7 between signals have the first vehicle bound across due at the point before the left-turner would be, 50.5 and 35.9 have 0 to 2 s in hand, and 11.5 and 4.1 have 2 s up to the critical gap; the turn headway alone holds 0.5 and 0.4 and none bound across 0.5 and 0.4. Approaching, farther back, they give way 108.0 and 67.0 vehicle-seconds a left turn in the permissive part from a gate and 122.6 and 52.2 between signals, at 12.3 to 12.5 m/s and 8.6 to 9.2 m/s on the mean, and 96.5 on the arrow from a gate at 14.7 m/s. Over the seeds, giving way at the line in the permissive part runs 198.6 to 251.9 vehicle-seconds a left turn from a gate and 156.7 to 184.6 between signals.
