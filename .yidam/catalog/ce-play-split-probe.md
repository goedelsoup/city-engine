---
name: city-engine play split probe
description: An example that loads the game with its trips split by mode in play, prints the vehicles ITE's rates give and the vehicles the split runs over the day and the busiest hour, and charges a cordon on the office blocks at a sweep of charges.
type: report
location:
  - kind: file
    value: crates/game/examples/play-split-probe.rs
---

Run with `cargo run --release -p game --example play-split-probe -- [charges...]`, read at
commit bc153b57. Its output:

    the day: 49966 vehicles by ITE's rates, 42761 split, 0.856 of ITE; 17:00: 4404 and 3753 veh/h, 0.852
    the cordon: the blocks [(2, 2), (3, 2), (2, 3)]
      charge 0.00 1990 dollars: 188 veh/h cross inward at 17:00, +0.0% against the first; the city's trips 3753 veh/h
      charge 0.50 1990 dollars: 187 veh/h cross inward at 17:00, -1.0% against the first; the city's trips 3751 veh/h
      charge 1.00 1990 dollars: 185 veh/h cross inward at 17:00, -2.0% against the first; the city's trips 3749 veh/h
      charge 2.00 1990 dollars: 181 veh/h cross inward at 17:00, -4.0% against the first; the city's trips 3745 veh/h
      charge 4.00 1990 dollars: 173 veh/h cross inward at 17:00, -8.3% against the first; the city's trips 3737 veh/h

It loads the game as the viewer does, so every value under the split is a gameplay default or
level content, not a corpus value. The cordon is the three blocks with offices on them, ITE
land use 710, set through Game::set_cordon, and a vehicle crosses inward when its trip starts
outside them and ends inside. Its doc comment says the output is evidence about the engine and
its defaults, never about cities.

Read again at 0340dddb, every hour split at the busiest hour's settled congested flows. Its output:

    the day: 49959 vehicles by ITE's rates, 42122 split, 0.843 of ITE; 17:00: 4456 and 3729 veh/h, 0.837
    the cordon: the blocks [(2, 2), (3, 2), (2, 3)]
      charge 0.00 1990 dollars: 218 veh/h cross inward at 17:00, +0.0% against the first; the city's trips 3729 veh/h
      charge 0.50 1990 dollars: 216 veh/h cross inward at 17:00, -1.0% against the first; the city's trips 3727 veh/h
      charge 1.00 1990 dollars: 213 veh/h cross inward at 17:00, -2.1% against the first; the city's trips 3724 veh/h
      charge 2.00 1990 dollars: 209 veh/h cross inward at 17:00, -4.2% against the first; the city's trips 3720 veh/h
      charge 4.00 1990 dollars: 199 veh/h cross inward at 17:00, -8.7% against the first; the city's trips 3710 veh/h

The split runs 0.843 of ITE's vehicles over the day and 3729 an hour at 17:00, and a charge of 4 cuts
the 218 crossing inward at 17:00 by 8.7%.

Read again at 6aa8af8f, a trip ending on a city block handed that block's own employment density
and a trip ending at a gate the median, 24. Its output:

    the day: 49959 vehicles by ITE's rates, 42626 split, 0.853 of ITE; 17:00: 4456 and 3774 veh/h, 0.847
    the cordon: the blocks [(2, 2), (3, 2), (2, 3)]
      charge 0.00 1990 dollars: 207 veh/h cross inward at 17:00, +0.0% against the first; the city's trips 3774 veh/h
      charge 0.50 1990 dollars: 205 veh/h cross inward at 17:00, -0.8% against the first; the city's trips 3773 veh/h
      charge 1.00 1990 dollars: 203 veh/h cross inward at 17:00, -1.7% against the first; the city's trips 3771 veh/h
      charge 2.00 1990 dollars: 200 veh/h cross inward at 17:00, -3.4% against the first; the city's trips 3767 veh/h
      charge 4.00 1990 dollars: 193 veh/h cross inward at 17:00, -6.9% against the first; the city's trips 3760 veh/h

Read at 2e89ee50 beside it, every work zone at 24, the day split 42773, 0.856 of ITE, 3789 an
hour at 17:00, and 223 crossing inward at 17:00, cut 5.9% by a charge of 4. The city's own
densities move the day's split by 0.003 of ITE and take 16 of the 223 off the crossing.
