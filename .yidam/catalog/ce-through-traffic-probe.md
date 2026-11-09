---
name: city-engine through traffic probe
description: An example that divides the vehicles a day on each link past the starter city's office blocks by their trips' ends, between two gates, to or from an office block, between a gate and another block, and between two other blocks, with the streets beside homes unsigned and signed 30 km/h.
type: report
location:
  - kind: file
    value: crates/game/examples/through-traffic-probe.rs
---

Run with `cargo run --release -p game --example through-traffic-probe`, read at commit
5cfdf0cd, the game at fb726313. A weekday stands for every day and the city is as founded. The
office blocks are those with ITE land use 710, and the links past them are their kerbs and the
links back along the same streets, less those beside homes. The links' vehicles are the
equilibrium's, and their division among trips is the one the assignment's marking gives. Its
output:

    offices [(2, 2), (3, 2), (2, 3)]; 4 links past them, not beside homes
    no limit
      link  past              vehicles a day  gate to gate  to or from an office  a gate and another block  two other blocks
        67  2,2 east kerb               3066          1564                  1166                       327                10
        62  2,2 east back               2729          1814                   578                       326                11
        77  3,2 east kerb               3410          2733                   472                       202                 2
        72  3,2 east back               3108          2611                   219                       270                 8
      all past the offices             12312          8722                  2434                      1125                31
    streets beside homes signed 30 km/h
      link  past              vehicles a day  gate to gate  to or from an office  a gate and another block  two other blocks
        67  2,2 east kerb               3654          2060                  1167                       415                13
        62  2,2 east back               3258          2259                   602                       385                12
        77  3,2 east kerb               3793          3072                   488                       231                 2
        72  3,2 east back               3456          2934                   228                       287                 8
      all past the offices             14162         10325                  2485                      1317                35

With no limit 8722 of the 12312 vehicles a day past the office blocks, 71%, travel between two
gates, 2434 go to or from an office block, 1125 between a gate and another block, and 31
between two other blocks. With the streets beside homes signed the links past the offices carry
14162 vehicles a day, 1850 more, and 10325 of them, 73%, travel between two gates: 1603 of the
1850 added are trips between gates, 51 to or from an office, 192 between a gate and another
block, and 4 between two other blocks. On 3,2's east kerb 3072 of 3793 travel between gates.
