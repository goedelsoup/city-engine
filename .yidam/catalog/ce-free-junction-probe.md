---
name: city-engine free junction probe
description: An example that builds a diagonal across the starter city at 45°, asks for signals at the crossing it makes and reads its phases, crossings and kerb walks, makes a five-leg junction that gives way and reads who yields to whom, and meets two refusals for a street's angle; it lays no traffic.
type: report
location:
  - kind: file
    value: crates/game/examples/free-junction-probe.rs
---

Run with `cargo run --release -p game --example free-junction-probe`, read at commit 262d0c36, the
game at dca6c918. Each street is built by Game::build_street with no works time and opened at
once; a junction's legs are printed by bearing, degrees anticlockwise from east, with the control
the game gives it; signals are asked for through Game::signals_refusal_at and switched through
Game::set_control and Game::set_control_at; the phases are the plan's by approach leg
(Game::legs_at and the lane graph), the crossings and kerb walks are read from Game::walkway,
who gives way from Game::yields_at, and no traffic is laid. Its output:

    least junction spacing 40 m and least meeting angle 45° (gameplay defaults)
    a diagonal from [260.0, 200.0] to [440.0, 380.0], 254.56 m: links 80 -> 94, junctions built [[260.0, 200.0], [320.0, 260.0], [380.0, 320.0], [440.0, 380.0]]
      at [260.0, 200.0]: legs at 0°, 45°, 180°, Signals
      at [320.0, 260.0]: legs at -135°, -90°, 45°, 90°, Signals
      at [380.0, 320.0]: legs at -135°, 0°, 45°, 180°, Signals
      at [440.0, 380.0]: legs at -135°, -90°, 90°, Signals
      signals at [320.0, 260.0]: allowed, the founded street's axis first, and the grid's default
        phases by approach leg: -135° NorthSouth; -135° NorthSouthLeft; -90° EastWest; -90° EastWestLeft; 45° NorthSouth; 45° NorthSouthLeft; 90° EastWest; 90° EastWestLeft
        crossings by leg: -135° 18.0 m on EastWest, 25.3 m out; -90° 18.0 m on NorthSouth, 25.3 m out; 45° 18.0 m on EastWest, 25.3 m out; 90° 18.0 m on NorthSouth, 25.3 m out
        between the legs at -135° and -90°, 45° apart: the two crossings' feet meet at the corner
        between the legs at -90° and 45°, 135° apart: 42.00 m round the kerb
        between the legs at 45° and 90°, 45° apart: the two crossings' feet meet at the corner
        between the legs at 90° and -135°, 135° apart: 42.00 m round the kerb
    a street from [380.0, 200.0] to [380.0, 320.0], signalled as the grid's junctions are; then one to [440.0, 260.0]: the street would make a junction at [380.0, 200.0] whose legs at 45°, 90° do not pair up across it cannot be signalled on two axes
    giving way, three streets from [380.0, 200.0] to [[380.0, 320.0], [440.0, 260.0], [320.0, 260.0]]: links 94, junctions built [[320.0, 260.0], [380.0, 200.0], [380.0, 320.0], [440.0, 260.0]]
      at [380.0, 200.0]: legs at 0°, 45°, 90°, 135°, 180°, GiveWay
      signals at [380.0, 200.0]: the junction at [380.0, 200.0] with 5 legs cannot be signalled on two axes
      lanes from the leg at 45° give way to lanes from 0°, 180°
      lanes from the leg at 90° give way to lanes from 0°, 45°, 180°
      lanes from the leg at 135° give way to lanes from 0°, 45°, 90°, 180°
      lanes from the leg at 180° give way to lanes from 0°
    a street off a founded street at 30°: the street would meet another at [250.0, 320.0] at 30°, shallower than the least 45° between streets
    a street from one founded junction to the next: the street would make a junction at [200.0, 200.0] with 5 legs cannot be signalled on two axes

The diagonal from the founded street at y = 200 to the one at x = 440 makes four junctions: a
T at each end, with legs 45° and 135° apart, and a crossing on each founded street it passes,
with legs 45° and 135° apart in turn; every one can be signalled, the founded street's axis
taken first as the game's rule has it. At the crossing at [320, 260] each leg's crossing is
18 m, kerb to kerb over five lanes as the lattice's are, square to its leg, and 25.3 m out from
the junction's point along the leg: the corners between legs 45° apart lie 25.35 m out, half a
sidewalk from both kerbs, 10.5 m over the tangent of 22.5°, and a crossing is laid from the
further of its leg's two corners, where at a right angle it would lie 10.5 m out. Between two
legs 45° apart the two crossings' feet meet at that corner, so a walker turns from one straight
onto the next; between two legs 135° apart the corner lies 4.35 m out and the walk round the
kerb from one crossing's foot to the other's is 42 m, 21 m in and 21 m out. The skew shows in
the setback and the kerb walk, never in a longer crossing.

Three streets from the founded street at [380, 200] make five legs, 0°, 45°, 90°, 135° and
180°. Under the grid's default of signals the second spoke is refused, since the legs at 45°
and 90° do not pair up across the junction; switched to give way, all three build, and signals
are then refused for the five legs. Each spoke's lanes give way to the founded street's two
legs, and a spoke further round gives way to each spoke before it, so the leg at 135° yields
to all four others; the founded street's leg at 180° yields to its leg at 0°, which is its
left turns giving way to the oncoming through lanes. A street leaving a founded street at 30°
is refused for the least meeting angle, and one from the founded junction at [200, 200] to the
next at [320, 320], which would give each a fifth leg, is refused for the signals that control
them, so a founded junction keeps four legs or less while it runs signals.
