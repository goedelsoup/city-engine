---
name: city-engine narrowing speed probe
description: An example that takes traffic-design's four held speed falls for a narrowing a driver feels off the cars' desired speed on the streets beside the starter city's homes, beside the corpus's own 20-in-30 mph limit cut, printing the desired speeds, the vehicle-km beside homes and on the rest, the day's vehicle trips and the hours walked and cycled, then reads what works closing a lane and the grid's lane width do to desired speed.
type: report
location:
  - kind: file
    value: crates/game/examples/narrowing-speed-probe.rs
---

Run with `cargo run --release -p game --example narrowing-speed-probe`, read at commit
b5cfdb6f. The falls come from game::NarrowingComparatorDefaults, read around the pack by
binding::game_narrowing_comparators from traffic-design's lane-narrowing mechanism, revised at
dda71cf9 past the pack's pin at ee5badb4. Each fall is taken off the cars' free desired speed on
the 44 links beside homes as a limit with a share of one at that speed less the fall, through
Game::set_street_limit, and the day is run as street-limit-probe runs it; the game narrows no
street, so the probe stands a narrowing in as a limit and applies nothing. Beside them, the
city signed 30 mph by Game::load_under, and the homes' streets signed 20 mph within it at the
engine's 40% limit share. Then the ring is built with no construction time and read before its
works open, when each link the works meet keeps a lane fewer each way. Its output:

    narrowing falls from mechanism/lane-narrowing-speed-reduction.yml at [inference]: rumble strips 4.5 mph, chokers 1.0–4.0, Ewing's narrowings 2.6
    free car v0 71.96 km/h (44.7 mph); heavy v0 48.00 km/h; 44 of 80 links beside homes
    narrowed beside homes          car v0 km/h  fall mph  heavy v0 km/h  vehicle-km beside homes  on the rest  vehicle trips  walked and cycled, h
    none                                 71.96      0.00          48.00                    14908        16393          42122                2931.7
    chokers' least, 1.0 mph              70.35      1.00          48.00                    14866        16435          42121                2932.0
    Ewing's narrowings, 2.6 mph          67.78      2.60          48.00                    14822        16478          42120                2932.5
    chokers' most, 4.0 mph               65.53      4.00          48.00                    14782        16517          42119                2933.0
    rumble strips, 4.5 mph               64.72      4.50          48.00                    14773        16525          42119                2933.2
    city signed 30 mph                   62.49      5.89          48.00                    14900        16379          42092                2948.0
    homes 20 mph, city 30                56.05      9.89          41.67                    14758        16518          42088                2949.7
    works: 32 links keep a lane fewer, 6400 lane-metres closed; desired speed moved on 0 of them
    lane width: the grid's 3.60 m sets street widths, crossings and asphalt; no desired speed reads it

What it reads: the largest of the four falls, the rumble strips' 4.5 mph, moves 0.9% of the
homes' streets' vehicle-km onto the rest and leaves the day's vehicle trips and the hours walked
and cycled about as they were; the chokers' least moves 0.3%. The corpus's own limit cut, the
homes signed 20 mph in a city signed 30, takes 6.44 km/h, 4.0 mph, off the cars there, against
traffic-design's 1.3–3.4 mph for a 10 mph cut, because the cars' free 44.7 mph sits above both
limits and the share takes 40% of the whole excess; it also takes 6.33 km/h off the heavy
vehicles, which no fall from the cars' speed reaches, their 48 km/h sitting under every
narrowed car speed. Works closing a lane on 32 links, 6,400 lane-metres, move no desired speed,
and the grid's 3.6 m lane width reads into none. The figures are evidence about the engine,
never about cities.
