---
name: city-engine congested split probe
description: An example that splits the starter city's busiest hour by mode at the flows its own assignment gives, routes it again and averages each trip's rate over the rounds, with no charge and with a cordon charge of 4 on the office blocks, and prints the vehicles, those crossing inward, and how much slower the streets run than empty.
type: report
location:
  - kind: file
    value: crates/game/examples/congested-split-probe.rs
---

Run with `cargo run --release -p game --example congested-split-probe -- [rounds]`, read at
commit 2d663293. Its output:

    17:00, the office blocks [(2, 2), (3, 2), (2, 3)]; ITE's rates give 4404 veh/h
    charge 0.00 1990 dollars
      free flow:  3753 veh/h, 188.4 cross inward
      round 1:    3752 veh/h, 188.3 cross inward; gap 9.5e-5, largest change 0.003 veh/h
      round 2:    3752 veh/h, 188.3 cross inward; gap 9.5e-5, largest change 0.001 veh/h
      round 3:    3752 veh/h, 188.3 cross inward; gap 9.5e-5, largest change 0.000 veh/h
      round 4:    3752 veh/h, 188.3 cross inward; gap 9.5e-5, largest change 0.000 veh/h
      round 5:    3752 veh/h, 188.3 cross inward; gap 8.9e-5, largest change 0.000 veh/h
      round 6:    3752 veh/h, 188.3 cross inward; gap 8.9e-5, largest change 0.000 veh/h
      round 7:    3752 veh/h, 188.3 cross inward; gap 8.9e-5, largest change 0.000 veh/h
      round 8:    3752 veh/h, 188.3 cross inward; gap 8.9e-5, largest change 0.000 veh/h
      on the streets, 4.3% longer at the flows than empty
    charge 4.00 1990 dollars
      free flow:  3737 veh/h, 172.7 cross inward
      round 1:    3737 veh/h, 172.7 cross inward; gap 8.8e-5, largest change 0.003 veh/h
      round 2:    3737 veh/h, 172.7 cross inward; gap 8.8e-5, largest change 0.001 veh/h
      round 3:    3737 veh/h, 172.7 cross inward; gap 9.6e-5, largest change 0.000 veh/h
      round 4:    3737 veh/h, 172.7 cross inward; gap 9.6e-5, largest change 0.000 veh/h
      round 5:    3737 veh/h, 172.7 cross inward; gap 9.6e-5, largest change 0.000 veh/h
      round 6:    3736 veh/h, 172.7 cross inward; gap 9.6e-5, largest change 0.000 veh/h
      round 7:    3736 veh/h, 172.7 cross inward; gap 9.6e-5, largest change 0.000 veh/h
      round 8:    3736 veh/h, 172.7 cross inward; gap 9.6e-5, largest change 0.000 veh/h
      on the streets, 4.3% longer at the flows than empty

Each round routes the hour's trips to equilibrium, splits them again with Game::split_at at
the assignment's flows, and moves each trip's rate a share of one over the round's number plus
one toward the new split, the method of successive averages. The last line weighs each arc's
time at the last assignment's flows against its time at no flow, by the flows. Its doc comment
says the game runs no such split, and that the output is evidence about the engine and its
defaults, never about cities.
