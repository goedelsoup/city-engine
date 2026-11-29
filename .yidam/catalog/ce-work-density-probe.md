---
name: city-engine work density probe
description: An example that turns each work block's commercial floor into jobs per commercial/industrial acre at a swept floor area a worker, and splits the city's block commutes by Model 26W at the 24 play hands every work zone and at each block's own density, for the starter city and the city after a hundred rounds of development as played.
type: report
location:
  - kind: file
    value: crates/game/examples/work-density-probe.rs
---

Run with `cargo run --release -p game --example work-density-probe`, read at commit e13833be.
Model 26W is play's set from travel-demand's pack at b4522b0, through game::ModeChoiceDefaults,
with its five density coefficients read around the pack in employees per commercial/industrial
acre. The game holds floor, not employees, so the floor area a worker, 25, 50 and 100 m² by
default, is the probe's own argument and no corpus value. A block's land is the grid's block
between street centrelines squared, all of it counted as commercial on a block that also holds
homes, so each density is a lower bound twice over. The commutes are game::block_commutes', and
their legs the cordon charge probe's. Its output:

    Model 26W set table-9-3-model-26w; play hands every work zone 24 employees per commercial/industrial acre; the estimation data's maximum is 1068
    == starting city
    block land 14400 m², 3.558 acres, between centrelines; 1.000 of the city's workers commute between its blocks
        block   floor m²  homes   workers   jobs/ac @25   jobs/ac @50  jobs/ac @100
       (2, 2)      22500     no    0.4387         252.9         126.5          63.2
       (3, 2)      10000     no    0.2809         112.4          56.2          28.1
       (2, 3)      10000    yes    0.2804         112.4          56.2          28.1
                       density   alone     SR2    SR3+ transit    bike    walk   veh/wkr  vs played
      24 everywhere, as played  0.2225  0.0042  0.0000  0.0000  0.1153  0.6580    0.2246     +0.00%
         own at 25 m² a worker  0.1768  0.0044  0.0000  0.0000  0.1101  0.7087    0.1790    -20.28%
         own at 50 m² a worker  0.2023  0.0043  0.0000  0.0000  0.1133  0.6801    0.2045     -8.96%
        own at 100 m² a worker  0.2162  0.0042  0.0000  0.0000  0.1147  0.6649    0.2183     -2.80%
    == after 100 rounds of development as played
    block land 14400 m², 3.558 acres, between centrelines; 1.000 of the city's workers commute between its blocks
        block   floor m²  homes   workers   jobs/ac @25   jobs/ac @50  jobs/ac @100
       (2, 2)      28377     no    0.3651         319.0         159.5          79.7
       (3, 2)      22163     no    0.3180         249.1         124.6          62.3
       (2, 3)      22100    yes    0.3169         248.4         124.2          62.1
                       density   alone     SR2    SR3+ transit    bike    walk   veh/wkr  vs played
      24 everywhere, as played  0.2207  0.0042  0.0000  0.0000  0.1155  0.6596    0.2228     +0.00%
         own at 25 m² a worker  0.1467  0.0046  0.0000  0.0000  0.1065  0.7421    0.1490    -33.10%
         own at 50 m² a worker  0.1847  0.0044  0.0000  0.0000  0.1119  0.6990    0.1869    -16.11%
        own at 100 m² a worker  0.2060  0.0043  0.0000  0.0000  0.1142  0.6755    0.2082     -6.56%

What it reads: the starter city's three work blocks come out at 28 to 253 jobs an acre, and after
development at 62 to 319, against the 24 play hands every work zone and within the estimation
data's 1,068, so no row needs the cap. Every work block is above the median at every floor
area swept, the least 28 jobs an acre, (3, 2) and (2, 3) at 100 m² a worker on the starter city. At each block's own density the probe's
split carries 2.8% to 20.3% fewer vehicles a worker on the starter city and 6.6% to 33.1% fewer
on the grown one, nearly all of it drive alone becoming walking: at 25 m² a worker on the grown
city drive alone falls from 22.1% to 14.7% and walking rises from 66.0% to 74.2%. Shared rides
and bikes move by less than a point. Which floor area a worker is right decides most of the
effect, and no corpus the engine reads gives one. The figures are evidence about the engine,
never about cities.
