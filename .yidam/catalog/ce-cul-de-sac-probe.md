---
name: city-engine cul-de-sac probe
description: An example that builds a spur into the starter city's south-west block and stops the free city's Cross Lane short of Hill Street, and sets each beside the same city without it, the head's block with its kerbs, shares, trip ends and vehicles a day, the day's trips, walk share, vehicle-km and mean drive, the intersections counted, the walkway's nodes, ends and walls, and the cap on the head's two links, with the head's gameplay default before them and the refusals a street's end still meets after.
type: report
location:
  - kind: file
    value: crates/game/examples/cul-de-sac-probe.rs
---

Run with `cargo run --release -p game --example cul-de-sac-probe`, read at commit 3570e579, the
game at 69a55cc2. The spur is built by Game::build_street with no works time and framed until
the works are empty; the free city is Game::load_text on free-city.toml with Cross Lane's last
point moved from [640, 514] to [640, 400]. The kerb table reads the end whose kerbs hold the
link out of the head, their lengths from the plan and their shares, Game::trip_ends and
Game::vehicles_a_day; the day is the sum over 24 hours of Game::travel's persons and walkers
and of the vehicle trip rates and vehicle-kilometres, and the mean drive is the deterrence's
time between every pair of blocks in the busiest hour; the intersections are
StarterCity::design_measures over a 400 m buffer and three legs, and the walkway is
StarterCity::walkway. Its output:

    the head's radius is the gameplay default cul-de-sac-radius, 6 m; the pack's relation (cross-slope-e-minus-0-02) caps the turn there at 4.62 m/s, 16.6 km/h, and the half circle takes 4.1 s
    starter city, with a spur from [260.0, 200.0] up to [260.0, 260.0] in the south-west block:
      the head at [260.0, 260.0] lies in block (1, 1) Whole, which had 4 kerbs and has 7:
        kerb  length m   share  trip ends a day  vehicles a day
          81      60.0  0.1429            159.0          1367.0
          83      60.0  0.1429            159.0           194.9  out to the head
          82      60.0  0.1429            159.0           197.5  back from the head
           8      60.0  0.1429            159.0          1411.5
          58     120.0  0.1429            159.0          2068.2
          11     120.0  0.1429            159.0          3408.0
          41     120.0  0.1429            159.0          3451.4
      without: 46671 person trips, walk share 0.0984, 42122 vehicle trips, 155411.4 vehicle-km, busiest hour's mean drive block to block 36.92 s; 16 intersections; walkway 96 nodes, 32 ends, 180 walls, 64 crossings
      with   : 46671 person trips, walk share 0.0985, 42118 vehicle trips, 155385.0 vehicle-km, busiest hour's mean drive block to block 36.92 s; 17 intersections; walkway 104 nodes, 32 ends, 188 walls, 67 crossings
      the head turns 3.1416 rad; the last piece out, link 83, and back, link 82, are capped at 16.64 km/h and no other link is capped: true
    free city, with Cross Lane stopped at [640, 400] short of Hill Street: 3 blocks instead of 4
      the head at [640.0, 400.0] lies in block (2, 0) Whole, which had 4 kerbs and has 8:
        kerb  length m   share  trip ends a day  vehicles a day
          20     228.0  0.1250            556.0          3119.0
          13     223.6  0.1250            556.0           851.3  out to the head
          12     223.6  0.1250            556.0           854.6  back from the head
          19     100.1  0.1250            556.0          3151.8
          43     335.0  0.1250            556.0          3497.9
          24     186.0  0.1250            556.0          5351.9
          35     197.3  0.1250            556.0          2046.8
          36     164.8  0.1250            556.0          3225.3
      without: 30805 person trips, walk share 0.0827, 28560 vehicle trips, 113203.4 vehicle-km, busiest hour's mean drive block to block 43.41 s; 10 intersections; walkway 93 nodes, 22 ends, 111 walls, 37 crossings
      with   : 30818 person trips, walk share 0.0820, 28579 vehicle trips, 113310.4 vehicle-km, busiest hour's mean drive block to block 41.78 s; 9 intersections; walkway 92 nodes, 22 ends, 109 walls, 34 crossings
      the head turns 3.1416 rad; the last piece out, link 13, and back, link 12, are capped at 16.64 km/h and no other link is capped: true
    refusals a street's end still meets, in the starter city:
      [200.0, 260.0] to [100.0, 260.0]: the street would end at [100.0, 260.0] outside the blocks
      [260.0, 200.0] to [260.0, 300.0]: the street would end at [260.0, 300.0], too near the streets round its block for its turning head
      [260.0, 200.0] to [260.0, 295.0]: allowed

The head's radius is MicroDefaults' bend.head_radius, read through the binding from the
gameplay default cul-de-sac-radius, and the cap on the two links is Game::link_cap; no other
link is capped on either map. On the starter city the spur's piece back carries three more
vehicles a day than its piece out, the trips that start on the piece out and leave by the
piece back; the day's figures move in the fourth place and the intersections by the T at the
mouth. On the free city stopping Cross Lane short takes a through street out, so the blocks
go from four to three, the intersections from ten to nine, and the busiest hour's mean drive
between blocks from 43.4 to 41.8 s. All of it is evidence about the engine's plan, walkway and
assignment, not about cul-de-sacs in any city.

At 9257b845 the gameplay default kerb-split is frontage and the probe's tables read:

    starter city, with a spur from [260.0, 200.0] up to [260.0, 260.0] in the south-west block:
      the head at [260.0, 260.0] lies in block (1, 1) Whole, which had 4 kerbs and has 7:
        kerb  length m   share  trip ends a day  vehicles a day
          81      60.0  0.1000            111.3          1345.6
          83      60.0  0.1000            111.3           136.9  out to the head
          82      60.0  0.1000            111.3           138.7  back from the head
           8      60.0  0.1000            111.3          1376.8
          58     120.0  0.2000            222.6          2099.0
          11     120.0  0.2000            222.6          3448.2
          41     120.0  0.2000            222.6          3476.4
      without: 46671 person trips, walk share 0.0984, 42122 vehicle trips, 155411.4 vehicle-km, busiest hour's mean drive block to block 36.92 s; 16 intersections; walkway 96 nodes, 32 ends, 180 walls, 64 crossings
      with   : 46671 person trips, walk share 0.0985, 42118 vehicle trips, 155388.4 vehicle-km, busiest hour's mean drive block to block 36.92 s; 17 intersections; walkway 104 nodes, 32 ends, 188 walls, 67 crossings
      the head turns 3.1416 rad; the last piece out, link 83, and back, link 82, are capped at 16.64 km/h and no other link is capped: true
    free city, with Cross Lane stopped at [640, 400] short of Hill Street: 3 blocks instead of 4
      the head at [640.0, 400.0] lies in block (2, 0) Whole, which had 4 kerbs and has 8:
        kerb  length m   share  trip ends a day  vehicles a day
          20     228.0  0.1375            611.5          3185.1
          13     223.6  0.1348            599.6           897.1  out to the head
          12     223.6  0.1348            599.6           900.6  back from the head
          19     100.1  0.0604            268.5          3061.1
          43     335.0  0.2020            898.4          3669.1
          24     186.0  0.1121            498.8          5355.8
          35     197.3  0.1190            529.2          2062.8
          36     164.8  0.0994            442.0          3174.0
      without: 30805 person trips, walk share 0.0822, 28573 vehicle trips, 113299.5 vehicle-km, busiest hour's mean drive block to block 43.40 s; 10 intersections; walkway 93 nodes, 22 ends, 111 walls, 37 crossings
      with   : 30818 person trips, walk share 0.0817, 28588 vehicle trips, 113406.9 vehicle-km, busiest hour's mean drive block to block 41.79 s; 9 intersections; walkway 92 nodes, 22 ends, 109 walls, 34 crossings
      the head turns 3.1416 rad; the last piece out, link 13, and back, link 12, are capped at 16.64 km/h and no other link is capped: true

The spur's 60 m kerbs take a tenth of the block's trips each and its 120 m sides a fifth where
each took a seventh, so the pieces out and back carry 137 and 139 vehicles a day instead of 195
and 198, and the day's vehicle-km with the spur are 155,388.4 against 155,385.0 under equal; on
the free city the head's two 224 m kerbs take 0.1348 each, 897 out and 901 back, the day without
the end has the walk share 0.0822 and the 28,573 vehicle trips the kerb-split probe gave
frontage, and with it 0.0817 and 28,588. The intersections, the walkway and the caps do not
move, and the refusals read as before.
