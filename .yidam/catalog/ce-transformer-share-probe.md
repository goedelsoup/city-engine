---
name: city-engine transformer share probe
description: An example that classes each served transformer by the homes and work floor of its block of street, runs the founded city at the game's load, Central Hudson's sizing and Dominion's modes by bank type, counts homes per unit against KUA's standard, and follows the trip-end share beside a size share through rounds of development.
type: report
location:
  - kind: file
    value: crates/game/examples/transformer-share-probe.rs
---

Run with `cargo run --release -p game --example transformer-share-probe -- [rounds]`, read at
commit cd2af07d. Each unit serves one block of street, two links, and its homes and work floor
are its links' shares of the blocks whose kerbs they are, shared as the trip ends are. A unit is
a home unit when it serves homes only, a work unit when it serves work floor only, and mixed when
both: the engine's reading of Dominion's residential, commercial and mixed banks. It reads three
figures around civic-infrastructure's pack from its peak-load node: Dominion's modes by bank
type, 0.51 residential, 0.53 mixed and 0.41 commercial; KUA's 2 to 3 homes on a 25 kVA unit; and
Central Hudson's sizing of new units at 80% of nameplate.

As founded, 40 units, 24 serving trip ends: 14 home, 2 work, 8 mixed. Steady at the reference
ambient:

    founding load            hottest °C  least life yr  units lost a year
    game 0.85                      95.5           96.1            0.23891
    Central Hudson 0.8             91.0          158.6            0.14262
    Dominion mode 0.46             66.0         3319.0            0.00612
    Dominion by kind               70.3         1901.9            0.00937

The city's 1,560 homes sit on 22 units, 30 to 120 a unit, median 60, and all 22 serve more than
3. KUA's standard would put them on 520 to 780 units. The 22 lose 0.2191 units a year; as many
units as KUA's standard sets, each at the 22's mean life, would lose 5.18 to 7.77.

Through twelve rounds of development the homes grow from 1,560 to 1,572 and the work floor from
42,500 to 42,714 m². On every unit serving one kind only, the trip-end share loads it within 0.1%
of its founding load times its homes, or work floor, now over then; the 8 mixed units have no
common measure and are left out. The 16 single-kind units lose 0.15883 a year founded and 0.16004
by trips at round 12, 0.16013 by size. A probe; output is evidence about the engine, never about
cities.
