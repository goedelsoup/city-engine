---
name: city-engine give-way-wait probe
description: An example that follows each of micro's waits to give way on a left lane into a signal, by whether it got its gap or the green ran out, with the oncoming passes and gaps during it, the first oncoming vehicle at each step, the oncoming lines' state when the green ran out, and the vehicles leaving a lane that gives way by its line's state.
type: report
location:
  - kind: file
    value: crates/game/examples/give-way-wait-probe.rs
---

Run with `cargo run --release -p game --example give-way-wait-probe -- [minutes]`, read at
commit de215d7. "On each lane that gives way at the end of a link from a gate to a signal or
between signals, a vehicle's wait begins on the first step micro's log names it waiting to give
way and ends on the first step it is not named: it got its gap if its line is still green then,
or the green ran out on it if not. Each time a vehicle leaves a lane given way to for the next
link, it passes the point; the passes on the lanes a waiting vehicle gives way to, during its
wait, give how many came, the longest gap between passes, counting the wait's start and end as
bounds, and whether any gap between two passes was as long as the critical gap." Each step of a
wait is also named by "the first vehicle on the lanes given way to, the one nearest its lane's
end: none there; moving, at or above 0.1 m/s; or standing, and then turning right with the
crossing over the start of the link it goes to in use, where the waiting vehicle goes too,
turning right with only another crossing over its turn in use, ... turning right with none in
use, going straight on, or otherwise." A pass is timed as the vehicle leaves its lane, not as it
reaches the point.

At de215d7, on the game's defaults with walkers, over 60 minutes: the critical gap is 4.50 s and
the turn headway 2.50 s. Each left-turn lane (index 2) is green 0.0 to 39.0 s, or 45.0 to 84.0
s, of the cycle, and the two oncoming lanes it gives way to 14.0 to 39.0 s, or 59.0 to 84.0 s:
the left green ends with the oncoming green.

Vehicles leaving a lane that gives way, by its line: from a gate, 1240 on green, 52 on amber, 0
on red; between signals, 2219, 50 and 0.

| link kind | wait ended | waits | s each | passes | longest gap, s | with a gap of 4.5 s between passes |
|---|---|---|---|---|---|---|
| gate to signal | got its gap | 310 | 11.16 | 2.82 | 6.12 | 92 |
| gate to signal | the green ran out | 119 | 18.99 | 3.71 | 9.51 | 51 |
| between signals | got its gap | 473 | 8.58 | 1.97 | 5.58 | 108 |
| between signals | the green ran out | 256 | 17.41 | 2.79 | 10.83 | 92 |

Seconds each wait spent by the first oncoming vehicle:

| link kind | wait ended | none there | moving | standing, right, crossing into the shared link in use | standing, right, only its own link's crossing in use | standing, right, none in use | standing, straight on | standing, otherwise |
|---|---|---|---|---|---|---|---|---|
| gate to signal | got its gap | 0.68 | 5.48 | 2.06 | 0.04 | 0.74 | 1.99 | 0.16 |
| gate to signal | the green ran out | 0.24 | 6.19 | 9.15 | 0.00 | 1.73 | 1.68 | 0.00 |
| between signals | got its gap | 0.67 | 4.89 | 2.36 | 0.00 | 0.22 | 0.43 | 0.01 |
| between signals | the green ran out | 0.11 | 5.90 | 9.62 | 0.04 | 0.50 | 1.24 | 0.00 |

Where the green ran out, the oncoming lines were amber every time (119 from a gate, 256 between
signals); the vehicle then stayed 52.99 s on the lane from a gate, over 115 that left, and 52.52 s
between signals, over 239.

Its output is evidence about the engine, never about cities.
