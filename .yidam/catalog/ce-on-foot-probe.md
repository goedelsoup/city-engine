---
name: city-engine on-foot probe
description: An example that walks each of the starter city's trips by its shortest way on foot and closes each two-way street to vehicles in turn, then the four that raise walking most together, giving the minutes a week walked and cycled at the day's mean trip, walking's WHO HEAT risk off and the vehicle-km a day.
type: report
location:
  - kind: file
    value: crates/game/examples/on-foot-probe.rs
---

Run with `cargo run --release -p game --example on-foot-probe`, read at commit bc1c735c, the game
at a4dbc418. Each case is a starter city as founded with Game::set_closed on one two-way street, a
link and the link back along it; a street whose closure is refused is named with the reason, and 24
of the 40 are, as a gate's or as leaving a trip unable to reach its end. The streets closed together
are those that raised walking most, added one at a time while each is let. Minutes and the risk off
are Game::active_health's under HeatDefaults, and the vehicle-km a day are Game::vehicles_a_day over
each link's length. Its output, the refused rows left out:

    HEAT set kahlmeier-2017; 10 commutes a week; 40 streets
    case                     min walked  min cycled   walking     vehicle-km
                                 a week      a week  risk off          a day
    as founded                    29.96        5.92   0.01962          31694
    closed 2,7                    29.96        5.94   0.01962          32381
    closed 11,18                  29.96        5.93   0.01962          31913
    closed 12,17                  29.96        5.93   0.01962          31946
    closed 13,16                  29.96        5.93   0.01961          31909
    closed 21,28                  29.96        5.93   0.01962          31918
    closed 22,27                  29.96        5.93   0.01961          31967
    closed 23,26                  29.96        5.93   0.01961          31913
    closed 32,37                  29.96        5.93   0.01962          32555
    closed 42,47                  29.97        5.94   0.01962          32470
    closed 51,58                  29.96        5.93   0.01961          31896
    closed 52,57                  29.95        5.93   0.01961          31942
    closed 53,56                  29.96        5.93   0.01962          31935
    closed 61,68                  29.96        5.93   0.01961          31896
    closed 62,67                  29.96        5.93   0.01961          31944
    closed 63,66                  29.96        5.93   0.01962          31937
    closed 72,77                  29.96        5.94   0.01962          32439
    together 1                    29.97        5.94   0.01962          32470
      links 42,47
    together 2                    29.97        5.95   0.01962          33336
      links 42,47,32,37
    together 3                    29.97        5.97   0.01962          34029
      links 42,47,32,37,2,7
    together 4                    29.97        5.98   0.01962          34786
      links 42,47,32,37,2,7,72,77
