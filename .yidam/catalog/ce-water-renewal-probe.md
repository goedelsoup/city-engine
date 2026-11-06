---
name: city-engine water renewal probe
description: An example that renews each of the starter city's water mains when its break rate reaches a level and prints the renewals, their cost in 2023 dollars and the breaks with and without renewal, a decade at a time.
type: report
location:
  - kind: file
    value: crates/game/examples/water-renewal-probe.rs
---

Run with `cargo run --release -p game --example water-renewal-probe -- [years]`, read at commit
49916516. It lays the mains as game::Game::mains does, replaces each when its Shamir and Howard
rate reaches the gameplay default water-main-replacement-break-rate, by a main wearing as it did
from new with the same a, and prices each replacement at the gameplay defaults'
water-main-replacement-cost and its key, by game::Game::main_replacement_costs. Nothing is
converted to another year's dollars and nothing is fitted. Over 100 years it printed:

    40 mains, 6.08 km, laid at 0.02 breaks/km/yr; replaced at 1 breaks/km/yr, at 350 2023 dollars a foot (lifecycle-cost/fort-worth-cast-iron-water-main-replacement-estimate-2023.yml, 6–8 in)
      a main's life 26.1 to 71.9 yr
      years   0 to  10:  0 mains replaced, 0.00 km,      0 thousand 2023 dollars; breaks    2.14 renewed,       2.14 if never
      years  10 to  20:  0 mains replaced, 0.00 km,      0 thousand 2023 dollars; breaks    6.36 renewed,       6.36 if never
      years  20 to  30:  6 mains replaced, 0.88 km,   1010 thousand 2023 dollars; breaks   17.84 renewed,      20.05 if never
      years  30 to  40: 18 mains replaced, 2.64 km,   3031 thousand 2023 dollars; breaks   19.26 renewed,      66.59 if never
      years  40 to  50:  9 mains replaced, 1.40 km,   1608 thousand 2023 dollars; breaks   12.67 renewed,     231.33 if never
      years  50 to  60:  8 mains replaced, 1.28 km,   1470 thousand 2023 dollars; breaks   16.09 renewed,     834.97 if never
      years  60 to  70: 11 mains replaced, 1.64 km,   1883 thousand 2023 dollars; breaks   17.35 renewed,    3112.79 if never
      years  70 to  80: 14 mains replaced, 2.08 km,   2388 thousand 2023 dollars; breaks   15.43 renewed,   11923.68 if never
      years  80 to  90: 11 mains replaced, 1.64 km,   1883 thousand 2023 dollars; breaks   13.25 renewed,   46722.75 if never
      years  90 to 100:  8 mains replaced, 1.20 km,   1378 thousand 2023 dollars; breaks   13.41 renewed,  186588.26 if never
      in all 14652 thousand 2023 dollars, 146.5 thousand a year, 24.10 thousand a km a year; breaks 133.8 renewed, 249508.9 if never

A main lives 26.1 to 71.9 years, as its a runs from near 0.15 to near 0.05. Renewed, the city's
breaks stay between 12.67 and 19.26 a decade from year 20 on, where unrenewed they pass 3,000 in
the seventh decade; 133.8 breaks in 100 years against 249,508.9. The spending starts in the
third decade and peaks in the fourth, 3,031 thousand dollars, as the mains are all laid new at
the founding; later decades spread as the lives differ. The cost is in 2023 dollars and the
street budget's in 2002 dollars, so the two are not summed.
