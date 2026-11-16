---
name: city-engine water bill probe
description: An example that prints the shape of the water bill the game charges its dwellings beside what civic-infrastructure's nodes hold around the pack, the billed winter volume and the utility's fixed revenue target, with a block billed as accounts beside the same use pooled on each meter size.
type: report
location:
  - kind: file
    value: crates/game/examples/water-bill-probe.rs
---

Run with `cargo run --release -p game --example water-bill-probe`, read at commit a0ef8b93. It
loads game::WaterChargeDefaults and game::WaterUseShapeDefaults, which
binding::game_water_use_shape reads from the gameplay defaults water-indoor-use-per-account and
water-fixed-revenue-share, both unexported spans at verified, and from the pack's service charge
by meter size, refusing a pack whose water rate lines are not the two nodes the defaults are read
around. It prints the tariff; the game's bill at the billed average with the service charge's
share beside the target; the bill at the indoor volume and the outdoor part of a year's use and
charge; a year of three winter months at the indoor volume and nine raised to keep the average
(WaterChargeDefaults::year_of), and one with a month over 18 CCF; the largest dwelling block
billed as accounts beside its use pooled on one master meter of each size the pack prints
(WaterChargeDefaults::pooled_year, the residential blocks over the pooled use and the meter's
service charge), with the pooled bill at the indoor volume; and the city's blocks each so pooled.
Its output:

    water bills in 2025 dollars (revenue-rate/fort-worth-water-service-charge-fixed-2025.yml, revenue-rate/fort-worth-water-volume-rate-residential-2025.yml); the shape read around the pack at Verified:
      service charge 13.75 a month on a 5/8" x 3/4" meter; blocks a CCF:
          0.0 to    6.0: 2.28
          6.0 to   18.0: 3.19
         18.0 to   30.0: 4.29
         30.0 to      –: 5.37
    the game's bill, every month at the billed average 10.09 CCF: 40.48 a month, 485.73 a year; the service charge is 34.0% of it, beside the utility's target of 30% of water revenue fixed
    at the billed winter volume, 6.00 CCF a month, read as indoor use: 27.43 a month, 329.16 a year; the service charge is 50.1% of it
      so of a year's 121.08 CCF, 49.08 CCF or 40.5% is water used outside, and of the year's bill 156.57 or 32.2% is charged for it, the rising blocks pricing the outdoor water above the indoor
    a year of three winter months at 6.00 CCF and nine at 11.45 CCF, the same 10.09 CCF average: 485.73 a year, +0.00 against the flat year; both volumes lie in the second block, and the bill is linear within a block, so spreading the use costs nothing until a month crosses 18 CCF
      one month at 20 CCF and another at 0.18 CCF, the rest at the average: 493.22 a year, +7.50 against the flat year
    a block of 240 dwellings (ITE land use 221), billed as 240 accounts at 1 each: 116.6 thousand a year
      the same dwellings' use pooled on one master meter, 2421.6 CCF a month through the blocks, by the meter's service charge:
         5/8" x 3/4" at    13.75 a month: 155.5 thousand a year, +33.4% against the accounts; service charge 0.1% of it; 92.3 thousand at the indoor volume
         3/4" x 3/4" at    14.00 a month: 155.5 thousand a year, +33.4% against the accounts; service charge 0.1% of it; 92.3 thousand at the indoor volume
                  1" at    29.05 a month: 155.7 thousand a year, +33.6% against the accounts; service charge 0.2% of it; 92.5 thousand at the indoor volume
              1 1/2" at    54.50 a month: 156.0 thousand a year, +33.8% against the accounts; service charge 0.4% of it; 92.8 thousand at the indoor volume
                  2" at    85.10 a month: 156.4 thousand a year, +34.1% against the accounts; service charge 0.7% of it; 93.1 thousand at the indoor volume
                  3" at   225.10 a month: 158.1 thousand a year, +35.6% against the accounts; service charge 1.7% of it; 94.8 thousand at the indoor volume
                  4" at   385.55 a month: 160.0 thousand a year, +37.2% against the accounts; service charge 2.9% of it; 96.7 thousand at the indoor volume
                  6" at   818.45 a month: 165.2 thousand a year, +41.7% against the accounts; service charge 5.9% of it; 101.9 thousand at the indoor volume
                  8" at  1429.65 a month: 172.5 thousand a year, +48.0% against the accounts; service charge 9.9% of it; 109.3 thousand at the indoor volume
                 10" at  2142.80 a month: 181.1 thousand a year, +55.3% against the accounts; service charge 14.2% of it; 117.8 thousand at the indoor volume
    the city's 1560 dwellings in 7 blocks, billed as the game bills them: 757.7 thousand a year; each block pooled on one master meter:
         5/8" x 3/4": 1010.6 thousand a year, +33.4% against the game's charges
         3/4" x 3/4": 1010.6 thousand a year, +33.4% against the game's charges
                  1": 1011.9 thousand a year, +33.5% against the game's charges
              1 1/2": 1014.0 thousand a year, +33.8% against the game's charges
                  2": 1016.6 thousand a year, +34.2% against the game's charges
                  3": 1028.4 thousand a year, +35.7% against the game's charges
                  4": 1041.9 thousand a year, +37.5% against the game's charges
                  6": 1078.2 thousand a year, +42.3% against the game's charges
                  8": 1129.6 thousand a year, +49.1% against the game's charges
                 10": 1189.5 thousand a year, +57.0% against the game's charges

The service charge is 34.0% of the game's bill against the 30% target, the game's accounts all
using the average low in the blocks. The two-level year bills exactly the flat year, both volumes
lying in the second block where the bill is linear; the inference in the water-use-per-account
node that an average use billed through rising blocks runs below the same use spread holds only
when a month crosses a block edge. A block pooled on one meter pays a third to a half more than
its accounts do, nearly all of it the volume run through the upper blocks; the residential blocks
are run over the pooled use because they are the rate the pack holds, so the figures are what the
engine's own rate charges a master-metered building, not what the city would, and which dwellings
are so billed is open in the node.
