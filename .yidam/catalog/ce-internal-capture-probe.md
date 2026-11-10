---
name: city-engine internal capture probe
description: An example that sets NCHRP 684's internal capture estimator on a hypothetical office, retail and flats development in the PM peak, and prints the screen, each use's trips, the balanced internal trips and the share of trip ends kept on site against the walk between uses and retail's entering share.
type: report
location:
  - kind: file
    value: crates/game/examples/internal-capture-probe.rs
---

Run with `cargo run --release -p game --example internal-capture-probe`, read at commit cece9b5.
The development is 200,000 sq ft of general office, a 200,000 sq ft shopping centre and 600
mid-rise flats on 40 acres; it is the engine's, not a surveyed site. Each use's PM peak-hour
vehicle trips come from the ITE rate the gameplay default picks, divided by the share entering
the defaults give, 17% and 61% read from land-use-activity's nodes and 50% for retail, whose
split the corpus holds open. The estimator balances each ordered pair over land-use-activity's
NCHRP 684 PM rates, capped where a use's shares pass one, in vehicle trips throughout. The probe
screens the development and the starter city's sites, prints the internal trips with no walk
between uses, then the share kept on site with every pair the same walk apart, and, as a probe
beside the defaults, with retail's share entering from 0.1 to 0.9. Nothing is fitted and nothing
in the loop captures trips. It printed:

    nchrp-684-2011; PM peak rates and the share entering:
      office       ITE 710 (san-mateo-2025/r_710_weekday_pm_peak), 17% entering
      retail       ITE 820 (palm-beach-county-2022/r_820_weekday_pm_peak), 50% entering
      residential  ITE 221 (spokane-2025/r_221_weekday_pm_peak), 61% entering
    screen: 3 or more of the six uses, at least 9290 m² of floor space, a site of at most 1214057 m² (300 acres)
    starter city: 12 of its 12 sites fall outside the screen, each one land use
    development: 18581 m² office, 18581 m² retail, 600 flats on 161874 m²: screens in
    PM peak hour, vehicle trips: use, entering, exiting
      office          49.0   239.0
      retail         340.0   340.0
      residential    142.7    91.3
    each use's shares over all six uses, summed: exiting 0.26 0.66 0.70; entering 1.24 0.74 0.70
    internal trips with no walk between uses, from (rows) to (columns): office, retail, residential
      office           0.0    27.2     4.8
      retail           6.8     0.0    65.7
      residential      3.7    34.0     0.0
    1202 trip ends, 23.6% internal; 918 reach the street
    every pair the same walk apart: m, % internal
           0  23.6
          50  23.6
         100  23.3
         200  22.2
         300  20.5
         400  18.3
         500  15.8
         750   8.5
        1000   5.6
        1250   3.9
    retail's share entering, with no walk: share, % internal
      0.1    16.4
      0.2    18.2
      0.3    20.0
      0.4    21.8
      0.5    23.6
      0.6    25.0
      0.7    23.6
      0.8    21.4
      0.9    18.9

All twelve starter city sites fall outside the screen, as each is one land use. On the
hypothetical development 23.6% of the 1,202 PM trip ends stay on site with no walk between uses,
and nearly every pair is held to what the receiving use takes in: retail takes 27.2 of the 47.8
trips office could send it, residential 65.7 of retail's 88.4, and retail 34.0 of the flats'
38.3. Only office's 4.8 to residential is held by what it sends. The cap on office's entering
shares, which sum to 1.24, changes nothing here, as office's 49 entering trips are not what
limits either pair into it. The share barely moves to 100 m, as the residential line gives
full capture to 235 m, falls to 15.8% at 500 m and 5.6% at 1 km, and is 3.9% at 1,250 m, where
every adjusted pair is at the floor and only the trips into office, which no line adjusts, keep
their whole capture.
Retail's entering share, which the default sets even, moves the share from 16.4% at 0.1 to 25.0%
at 0.6 and back to 18.9% at 0.9: it peaks where retail's sending and receiving come nearest to
balancing its partners', so the open split moves the result by more than a walk of 300 m does.
The AM cannot be run, as the pack has no AM rate for 820.

At 5819f202, with land-use-activity at 5ed7e3a5, the probe prints where each use's share entering
comes from: office 17% from montgomery-2024, retail 48% from palm-beach-county-2022 and
residential 61% from spokane-2025. Retail's entering trips are 326.4 and exiting 353.6; 1202
trip ends, 23.3% internal and 922 reaching the street, against 23.6% and 918 at an even split.
The sweep of retail's share is unchanged and now runs beside the pack's inferred 48%.
