---
name: city-engine PET probe
description: An example that runs the starter city on the lens and splits micro's post-encroachment times under SSAM's screen by the two vehicles' movements and how each crossed its line.
type: report
location:
  - kind: file
    value: crates/game/examples/pet-probe.rs
---

Run with `cargo run --release -p game --example pet-probe -- [minutes]`. "For each arrival at a
conflict point under SSAM's 5.0 s screen, the two vehicles' movements, left, straight or right
by their links' directions, whether they went on to the same link, and how each crossed its
line: on green, on amber, on red, or with no line. A left turn on green is on its arrow if
every lane it gives way to is red then, else permissive. For the permissive ones, whether the
turner stood or was moving as the first vehicle was last on the point, and how far it was from
its lane's end." "A probe; output is evidence about the engine, never about cities."

At f0e943c, on main e89e4cf, over 10 minutes: "10 min: 3046 arrivals after the crossing
stream, 89 under 5 s, least 1.25 s"; "right on green, then left on permissive, onto one link:
32, least 1.25 s", "straight on green, then left on permissive: 31, least 1.25 s".
Over 60 minutes: "60 min: 21140 arrivals after the crossing stream, 544 under 5 s, least 1.25
s"; "right on green, then left on permissive, onto one link: 197, least 1.25 s", "straight on
green, then left on permissive: 182, least 1.25 s", "right on amber, then left on arrow: 59,
least 2.90 s", "straight on amber, then left on arrow: 25, least 2.65 s", "straight on amber,
then left on arrow, onto one link: 24, least 2.60 s", "left on amber, then left on arrow: 18,
least 2.85 s", "right on green, then left on amber, onto one link: 14, least 1.30 s",
"straight on green, then left on amber: 7, least 1.30 s", and with a permissive left turn first
"5, least 4.00 s", "5, least 4.35 s", "3, least 4.65 s", "3, least 4.65 s"; "left on arrow,
then left on arrow: 2, least 3.60 s". "of 379 permissive left turns under 5 s, as the first
vehicle was last on the point 169 turners stood, least PET 1.30 s, nearest 2.167 m from their
lane's end, and 210 were moving, least PET 1.25 s; sqrt(2 s0 / a) is 1.251 s". "the moving
turners' shortest: 1.25 s from 0.67 m/s 3.35 m short; 1.25 s from 0.21 m/s 2.97 m short; 1.25 s
from 0.81 m/s 3.50 m short; 1.25 s from 0.44 m/s 3.14 m short; 1.30 s from 0.52 m/s 3.41 m
short; 1.30 s from 1.33 m/s 4.38 m short; 1.30 s from 0.15 m/s 2.94 m short; 1.30 s from 1.77
m/s 5.04 m short".
