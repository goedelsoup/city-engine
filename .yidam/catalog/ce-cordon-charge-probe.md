---
name: city-engine cordon charge probe
description: An example that charges the commutes crossing into the starter city's office blocks a sum per vehicle in 1990 dollars, splits them with Model 26W, and prints the vehicles crossing inward and the car share at each charge.
type: report
location:
  - kind: file
    value: crates/game/examples/cordon-charge-probe.rs
---

Run with `cargo run --release -p game --example cordon-charge-probe -- [charges...]`, read at
commit 2e21992b. Its output:

    Model 26W set table-9-3-model-26w; the core is the blocks [(2, 2), (3, 2), (2, 3)], and 0.903 of the city's workers commute into it across the cordon
      charge 0.00 1990 dollars: 0.2133 vehicles a worker cross inward, +0.0% against the first; 23.8% of those commutes go by car, 76.2% walk or cycle
      charge 0.50 1990 dollars: 0.2071 vehicles a worker cross inward, -2.9% against the first; 23.2% of those commutes go by car, 76.8% walk or cycle
      charge 1.00 1990 dollars: 0.2010 vehicles a worker cross inward, -5.8% against the first; 22.5% of those commutes go by car, 77.5% walk or cycle
      charge 2.00 1990 dollars: 0.1892 vehicles a worker cross inward, -11.3% against the first; 21.2% of those commutes go by car, 78.8% walk or cycle
      charge 4.00 1990 dollars: 0.1670 vehicles a worker cross inward, -21.7% against the first; 18.7% of those commutes go by car, 81.3% walk or cycle
    travel-demand's pack: the Stockholm and London charges' traffic across their cordons, sign decrease, no magnitude exported

The core is the three blocks with offices on them, ITE land use 710, and a commute pays when
it lives outside them and works inside. The charge is shared among a vehicle's riders, whole
on driving alone, a half on a shared ride of two, and one over the gameplay default's
occupancy on three or more. The worker, the car's cost, the bike and the work-zone density are
the commute health probe's, not level content or corpus values. Its doc comment says that in
play every trip drives, so the game's traffic does not answer a charge, and that travel-demand's
Stockholm and London effects are printed for their sign beside the probe's, with nothing fitted
to them.

At e26546b9 the probe prints the pack's charge magnitudes beside its own, labelled as the corpus's:
Stockholm's cordon crossings -21.0% in the 2006 trial and -22.1% in 2013, both against 2005, and
London's zone entries -18%, 2003 against 2002. Nothing is fitted to them.


Read again at 9ab98070, which leaves a block's own density out of the quantitative city's
spillover sums (gameplay default arsw-own-block-spillover, out). Its output:

    Model 26W set table-9-3-model-26w; the core is the blocks [(2, 2), (3, 2), (2, 3)], and 0.900 of the city's workers commute into it across the cordon
      charge 0.00 1990 dollars: 0.2130 vehicles a worker cross inward, +0.0% against the first; 23.9% of those commutes go by car, 76.1% walk or cycle
      charge 0.50 1990 dollars: 0.2068 vehicles a worker cross inward, -2.9% against the first; 23.2% of those commutes go by car, 76.8% walk or cycle
      charge 1.00 1990 dollars: 0.2007 vehicles a worker cross inward, -5.7% against the first; 22.5% of those commutes go by car, 77.5% walk or cycle
      charge 2.00 1990 dollars: 0.1889 vehicles a worker cross inward, -11.3% against the first; 21.2% of those commutes go by car, 78.8% walk or cycle
      charge 4.00 1990 dollars: 0.1668 vehicles a worker cross inward, -21.7% against the first; 18.8% of those commutes go by car, 81.2% walk or cycle
    travel-demand's stockholm-charge-cuts-cordon-traffic: Decrease, -21 %, the corpus's, weekday crossings of the Stockholm charging cordon, 2006 trial against 2005 (Eliasson 2014, Table 1)
    travel-demand's stockholm-charge-cuts-cordon-traffic-2013: Decrease, -22.1 %, the corpus's, weekday crossings of the Stockholm charging cordon, 2013 against 2005, seven years after the charge became permanent (Eliasson 2014)
    travel-demand's london-charge-cuts-zone-entries: Decrease, -18 %, the corpus's, weekday vehicles with four or more wheels entering the central London charged zone in charging hours, 2003 against 2002 (TfL 2007)

0.900 of the city's workers commute into the core against 0.903, and a charge of 4.00 cuts the
vehicles crossing inward by the same 21.7%.

Read again at c7decf31, which re-pins urban-land-markets at adfc721: a round of development is a
year, a paying block grows by its price over break-even raised to 0.042, the workers grow 0.97% a
round, and a commute within a block takes 54.96 s (gameplay defaults development-round-years,
floor-supply-years and regional-growth). Its output:

    Model 26W set table-9-3-model-26w; the core is the blocks [(2, 2), (3, 2), (2, 3)], and 0.900 of the city's workers commute into it across the cordon
      charge 0.00 1990 dollars: 0.2132 vehicles a worker cross inward, +0.0% against the first; 23.9% of those commutes go by car, 76.1% walk or cycle
      charge 0.50 1990 dollars: 0.2070 vehicles a worker cross inward, -2.9% against the first; 23.2% of those commutes go by car, 76.8% walk or cycle
      charge 1.00 1990 dollars: 0.2009 vehicles a worker cross inward, -5.7% against the first; 22.5% of those commutes go by car, 77.5% walk or cycle
      charge 2.00 1990 dollars: 0.1891 vehicles a worker cross inward, -11.3% against the first; 21.2% of those commutes go by car, 78.8% walk or cycle
      charge 4.00 1990 dollars: 0.1670 vehicles a worker cross inward, -21.7% against the first; 18.8% of those commutes go by car, 81.2% walk or cycle
    travel-demand's stockholm-charge-cuts-cordon-traffic: Decrease, -21 %, the corpus's, weekday crossings of the Stockholm charging cordon, 2006 trial against 2005 (Eliasson 2014, Table 1)
    travel-demand's stockholm-charge-cuts-cordon-traffic-2013: Decrease, -22.1 %, the corpus's, weekday crossings of the Stockholm charging cordon, 2013 against 2005, seven years after the charge became permanent (Eliasson 2014)
    travel-demand's london-charge-cuts-zone-entries: Decrease, -18 %, the corpus's, weekday vehicles with four or more wheels entering the central London charged zone in charging hours, 2003 against 2002 (TfL 2007)

The figures that move are those the development round's pace, the regional growth or the
own-block time reach.
