---
name: city-engine release probe
description: An example that releases a standing queue on the game's micro IDM set and prints when each place in it crosses the line, its headway, and how far micro is ahead of what meso's line lets out by then.
type: report
location:
  - kind: file
    value: crates/game/examples/release-probe.rs
---

Run with `cargo run --release -p game --example release-probe`, read at commit e12b985. "Meso
passes the curve's capacity from the green's start, less the game's head lag while the head is
slower." It printed a capacity of 0.536 veh/s, one every 1.867 s. With the head on the
free-start a, 1.9 m/s², and the rest on 3.814, the second to sixth cars crossed 3.890, 2.197,
1.929, 1.811 and 1.755 s behind the car ahead; the eleventh 1.745 s, the forty-first 1.833, the
three-hundred-and-first 1.863 and the four-hundredth 1.864. Micro was ahead of meso by 0.50 cars
when the fifth crossed at 9.83 s, 1.05 when the eleventh did at 20.25 s, 1.58 at the
twenty-first at 38.05 s, 2.10 at the forty-first at 74.46 s, 2.62 at the eighty-first, 3.13 at
the hundred-and-sixty-first, 3.59 at the three-hundred-and-first and 3.79 at the four-hundredth
at 741.65 s. With SETA, every car on the set's a and no lag, the second to sixth headways were
3.089, 1.950, 1.766, 1.689 and 1.662 s, and micro was ahead by 1.03 at the eleventh car, 2.09 at
the forty-first and 3.81 at the four-hundredth. "A probe; output is evidence about the engine,
never about cities."
