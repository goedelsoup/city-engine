---
name: city-engine bend probe
description: An example that builds a street through a home block bent 53° at a point off its line, at the default radius and at 15 m, beside the same street run straight, and reads the fastest-path relation in SI, the caps on the pieces either side, meso's free speed, the speed cars reach the bend at, the vehicles a day on each, that the grid has no bends, and the refusals, quoting the corpus's warning and TTI's advice.
type: report
location:
  - kind: file
    value: crates/game/examples/bend-probe.rs
---

Run with `cargo run --release -p game --example bend-probe`, read at commit 324f27a4, the game at
c868c17c. Each street is built by Game::build_street with no works time and opened at once; the
relation is MicroDefaults' bend.speed, the caps are read through Game::link_cap and meso's free
speed through MesoSim::link_flow_density, and each game runs 1800 s at LENS_MAX_SPEED with
every micro vehicle on the pieces sampled each frame: the vehicle-seconds, the share under
0.5 m/s, the fastest anywhere on a piece, the fastest in the last 5 m of a piece leading into
the point, and whether every set's v0 was the cap's. Its output:

    the fastest-path speed–radius relation, cross slope set "cross-slope-e-minus-0-02" (a gameplay default): V = 2.3940 R^0.3673, V in m/s and R in m
      at 100 ft: 18.8 mph, as Eq. 6-2 gives; the coefficient 3.4614 mph is quoted from the pack's node, which exports only the exponent
      by radius, 5 m: 15.6 km/h, 10 m: 20.1 km/h, 15 m: 23.3 km/h, 30 m: 30.1 km/h, 50 m: 36.3 km/h, 100 m: 46.8 km/h, 200 m: 60.3 km/h
      the corpus warns: "the relation predicts the speed on a curve that drivers actually hold, and overpredicts on a curve they are slowing into" [inference]
      and, of a corner: "The TTI right-turn study advises against using horizontal-curve equations for right turns" [verified]; using it at a bend is the engine's choice
    the default radius where a street gives none: 30 m (a gameplay default), capping at 30.1 km/h
    the cars' desired speed with no limit: 72.0 km/h
    a street bent 30 m east of the block's middle: 1 bend(s) in the city
      turning 53.1°, radius the default 30 m
      link 84 (67 m): cap 30.1 km/h, meso loads it at 30.1 km/h free
      link 85 (67 m): cap 30.1 km/h, meso loads it at 30.1 km/h free
      link 86 (67 m): cap 30.1 km/h, meso loads it at 30.1 km/h free
      link 87 (67 m): cap 30.1 km/h, meso loads it at 30.1 km/h free
      micro over 1800 s: 560 vehicle-seconds on them, 98% standing; the fastest 50.1 km/h on a piece, where a car enters it, and 30.0 km/h in the last 5 m into the point; every set's v0 the cap's: true
      637 vehicles a day on them
      links capped elsewhere: 0
    the same with a radius of 15 m given: 1 bend(s) in the city
      turning 53.1°, radius 15 m given
      link 84 (67 m): cap 23.3 km/h, meso loads it at 23.3 km/h free
      link 85 (67 m): cap 23.3 km/h, meso loads it at 23.3 km/h free
      link 86 (67 m): cap 23.3 km/h, meso loads it at 23.3 km/h free
      link 87 (67 m): cap 23.3 km/h, meso loads it at 23.3 km/h free
      micro over 1800 s: 736 vehicle-seconds on them, 98% standing; the fastest 37.2 km/h on a piece, where a car enters it, and 23.3 km/h in the last 5 m into the point; every set's v0 the cap's: true
      613 vehicles a day on them
      saved as: bends = [15.0]
    the same street straight through the block's middle: 0 bend(s) in the city
      link 84 (60 m): cap none, meso loads it at 72.0 km/h free
      link 85 (60 m): cap none, meso loads it at 72.0 km/h free
      link 86 (60 m): cap none, meso loads it at 72.0 km/h free
      link 87 (60 m): cap none, meso loads it at 72.0 km/h free
      micro over 1800 s: 736 vehicle-seconds on them, 97% standing; the fastest 63.9 km/h on a piece, where a car enters it, and 52.1 km/h in the last 5 m into the point; every set's v0 the cap's: true
      3910 vehicles a day on them
    the founded grid: 0 bend(s); its corners are junctions, whose turning speed stays open
    a street with two radii for one bend: a street through 3 points has 1 bends, not 2
    a street with a radius of 0: a bend's radius is more than 0 m, not 0
    a street with a radius of 200 m: the bends either side of the stretch from [260.0, 200.0] to [290.0, 260.0] need 100 m of it, and it runs 67 m

The relation in SI is 2.3940 R^0.3673 m/s, 0.44704 × 3.4614 over 0.3048^0.3673, and gives
18.8 mph at 100 ft as NCHRP 672's Eq. 6-2 does. The bent street's four pieces, two each way
from the founded streets to the bend, are 67 m, and each is capped at 30.1 km/h at the default
radius, meso loading it at that speed; no other link is capped. Over 1800 s a car's speed in
the last 5 m into the bend reaches 30.0 km/h and no more, every set on the pieces carries the
cap's v0, and the fastest seen anywhere on a piece is 50.1 km/h, a car entering off the founded
street and slowing along the piece. With 15 m given the cap and the speed into the bend are
23.3 km/h, and the save carries `bends = [15.0]`. The straight street's pieces are 60 m, carry
no cap, and a car reaches the middle point at 52.1 km/h. 97 or 98% of the vehicle-seconds on
the pieces are spent standing on all three streets, in the queue at the signalled T where the
street meets the founded one, so a mean speed on the pieces says nothing of the cap and the
probe reports the fastest instead. The bent street carries 637 vehicles a day, 613 at 15 m,
where the straight one carries 3910: the assignment prices four slow pieces and 14 m of extra
length. The founded grid has no bends, its corners being junctions; two radii for one bend, a
radius of 0 and a radius of 200 m, whose arc would need 100 m of a 67 m stretch, are refused.

At dd6ea99c the gameplay default kerb-split is frontage, from 9257b845, and the probe's micro
lines and counts read:

    a street bent 30 m east of the block's middle: 1 bend(s) in the city
      micro over 1800 s: 351 vehicle-seconds on them, 97% standing; the fastest 60.3 km/h on a piece, where a car enters it, and 30.1 km/h in the last 5 m into the point; every set's v0 the cap's: true
      573 vehicles a day on them
    the same with a radius of 15 m given: 1 bend(s) in the city
      micro over 1800 s: 211 vehicle-seconds on them, 95% standing; the fastest 35.2 km/h on a piece, where a car enters it, and 23.3 km/h in the last 5 m into the point; every set's v0 the cap's: true
      548 vehicles a day on them
    the same street straight through the block's middle: 0 bend(s) in the city
      micro over 1800 s: 901 vehicle-seconds on them, 97% standing; the fastest 63.9 km/h on a piece, where a car enters it, and 52.1 km/h in the last 5 m into the point; every set's v0 the cap's: true
      3823 vehicles a day on them

The street cuts home block (2, 1) in two, so under frontage its halves' long kerbs take a third
of each half's trips and the new street's kerbs a sixth, where each took a quarter, and the
counts fall from 637, 613 and 3910 to 573, 548 and 3823. The caps, the speeds into the point
and the relation do not move. The v0 check at 9257b845 read false on the bent street at the
default radius: a cap is signed at the start of a micro step, so a frame can end with a car
just across the line onto a piece, carrying the set of the street it came off, and the probe
sampled one. From dd6ea99c the check excepts a vehicle whose distance along the piece is no
more than one step's travel, and reads true on all three streets.
