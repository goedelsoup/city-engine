---
name: city-engine TTC encounter probe
description: An example that sets two walkers meeting head on, at right angles and overtaking under traffic-design's time-to-collision power law and under the game's social force model, and prints where each turns aside, how near the two come, how wide they step and how late they arrive.
type: report
location:
  - kind: file
    value: crates/game/examples/ttc-encounter-probe.rs
---

Run with `cargo run --release -p game --example ttc-encounter-probe`, read at commit 977a300.
Each walker sets off 12 m short of the meeting point toward a goal 12 m beyond it, at the law's
mean preferred speed of 1.3 m/s unless named, with no fluctuations and no walls. For each
encounter it prints how far apart the two were when either first turned off its preferred
velocity by more than 0.05 m/s once it had reached it; how near their centres came; the widest
either stepped off its line; and the most either arrived late against walking alone, out of two
minutes. The law runs on traffic-design's data analysis set with k, the driving relaxation time
and the cap gameplay defaults; as probes beside the defaults it runs again with no cap and with
0.3 m discs, the middle of the 2000-body-force set's diameters. The social force model runs on
the game's 1995 set. Nothing is fitted and nothing in the loop walks under the law. It printed:

    TTC (data-analysis): k 1.5 m², τ0 3 s, R 0.1 m, ξ 0.5 s (2000-body-force), push capped at 2.6 m/s²; social force (1995-simulation): τ 0.5 s, V⁰ 2.1 m²/s², σ 0.3 m
    both walk at the law's mean preferred speed, 1.3 m/s, unless named; step 0.05 s
    TTC: turns off at m apart | nearest m | widest aside m | most late s
      head on, in line                           4.32 |   0.02 |   0.00 | 9.15
      head on, 0.1 m apart                       4.02 |   0.23 |   0.06 | 0.05
      head on, 0.3 m apart                      never |   0.30 |   0.00 | 0.00
      head on, 0.6 m apart                      never |   0.60 |   0.00 | 0.00
      at right angles, together                  3.45 |   0.03 |   2.73 | 3.30
      at right angles, 0.5 m behind             never |   0.36 |   0.00 | 0.00
      overtaking, 1.0 by 1.6 m/s, 0.1 m apart    1.02 |   0.30 |   0.20 | 0.20
    TTC uncapped: turns off at m apart | nearest m | widest aside m | most late s
      head on, in line                           4.32 |   0.38 |   0.00 | never arrived
      head on, 0.1 m apart                       4.02 |   0.23 |   0.06 | 0.05
      head on, 0.3 m apart                      never |   0.30 |   0.00 | 0.00
      head on, 0.6 m apart                      never |   0.60 |   0.00 | 0.00
      at right angles, together                  3.45 |   0.37 |   6.19 | never arrived
      at right angles, 0.5 m behind             never |   0.36 |   0.00 | 0.00
      overtaking, 1.0 by 1.6 m/s, 0.1 m apart    1.03 |   0.32 |   0.22 | 0.05
    TTC, R 0.3 m: turns off at m apart | nearest m | widest aside m | most late s
      head on, in line                           4.71 |   0.03 |   0.00 | 8.50
      head on, 0.1 m apart                       4.71 |   0.62 |   0.28 | 0.30
      head on, 0.3 m apart                       5.09 |   0.66 |   0.18 | 0.10
      head on, 0.6 m apart                      never |   0.67 |   0.06 | 0.00
      at right angles, together                  3.82 |   0.02 |   2.80 | 3.40
      at right angles, 0.5 m behind              4.43 |   0.68 |   0.14 | 0.15
      overtaking, 1.0 by 1.6 m/s, 0.1 m apart    2.04 |   0.63 |   0.54 | 0.15
    social force: turns off at m apart | nearest m | widest aside m | most late s
      head on, in line                           2.69 |   0.30 |   0.00 | never arrived
      head on, 0.1 m apart                       2.69 |   0.98 |   0.53 | 0.45
      head on, 0.3 m apart                       2.58 |   0.97 |   0.41 | 0.15
      head on, 0.6 m apart                       2.38 |   0.92 |   0.21 | 0.05
      at right angles, together                  1.27 |   0.06 |   6.10 | never arrived
      at right angles, 0.5 m behind              1.56 |   0.17 |   1.52 | never arrived
      overtaking, 1.0 by 1.6 m/s, 0.1 m apart    3.44 |   0.74 |   0.96 | 0.00

Head on and a little off line, the law turns walkers aside 4.0 to 4.3 m apart, against 2.4 to
2.7 m under the social force, but steps them aside by 6 cm, not 21 to 53 cm, and with the data
analysis's 0.1 m discs lets them brush past 0.23 m apart, centre to centre; walkers 0.3 m or more
off line, or crossing 0.5 m out of step, never turn at all. With 0.3 m discs they turn 4.4 to
5.1 m apart and pass about 0.65 m apart. Exactly in line, or crossing at right angles exactly
together, nothing breaks the symmetry: uncapped, the law and the social force both stall short
of each other for the two minutes, and capped the law lets the discs touch and then pass through
each other, as overlapping discs push nothing. Crossing at right angles 0.5 m out of step, the
two social force walkers circle each other near the meeting point and neither arrives in the
two minutes, where under the law they pass untouched.
