---
name: city-engine active travel probe
description: An example that sweeps a charge on the starter city's office blocks from none to 4 1990 dollars and prints, over the day, the person trips its light vehicles carry, the hours they walk and cycle, the vehicles crossing in, and WHO HEAT's risk reduction for a worker whose every commute is the day's mean trip.
type: report
location:
  - kind: file
    value: crates/game/examples/active-travel-probe.rs
---

Run with `cargo run --release -p game --example active-travel-probe`, read at commit 59544b4d. Its
output:

    HEAT set kahlmeier-2017; 10 commutes a week; the office blocks [(2, 2), (3, 2), (2, 3)]
    charge  person trips  walked h  cycled h  cross in  min walked  min cycled  walking   cycling
                       a day      a day     a day     a day     a week     a week  risk off  risk off
       0.0         48274    2421.8     477.4      2384       30.10        5.93   0.01971   0.00593
       0.5         48274    2427.5     478.1      2362       30.17        5.94   0.01976   0.00594
       1.0         48274    2433.4     478.9      2339       30.25        5.95   0.01980   0.00595
       2.0         48274    2445.6     480.5      2292       30.40        5.97   0.01990   0.00597
       4.0         48274    2471.3     483.8      2195       30.72        6.01   0.02011   0.00601

At each charge the game splits its trips again by Game::set_cordon. The minutes a week are the
day's walked and cycled time over its person trips, times the gameplay default
heat-commutes-a-week, and the risk reductions are HEAT's at those minutes as a share of the
week. Its doc comment says the game holds trips, not people, so the worker is a reading of the
engine's mean trip and not of anyone in the city, that walking and cycling are printed apart
and not added, and that the output is evidence about the engine, never about cities.

Read again at 0340dddb, with heat-commutes-a-week at 5.7 and the split read at the settled congested
car times. Its output:

    HEAT set kahlmeier-2017; 5.7 commutes a week; the office blocks [(2, 2), (3, 2), (2, 3)]
    charge  person trips  walked h  cycled h  cross in  min walked  min cycled  walking   cycling
                       a day      a day     a day     a day     a week     a week  risk off  risk off
       0.0         46671    2445.7     485.9      2291       17.92        3.56   0.01173   0.00356
       0.5         46671    2451.3     486.7      2268       17.96        3.57   0.01176   0.00357
       1.0         46671    2457.0     487.4      2245       18.00        3.57   0.01179   0.00357
       2.0         46671    2468.7     488.9      2198       18.09        3.58   0.01185   0.00358
       4.0         46671    2493.3     492.2      2099       18.27        3.61   0.01196   0.00361

The minutes a week fall with the commutes, to 17.92 walked and 3.56 cycled uncharged, and 18.27 and
3.61 at a charge of 4, which cuts the vehicles crossing in a day from 2291 to 2099.
