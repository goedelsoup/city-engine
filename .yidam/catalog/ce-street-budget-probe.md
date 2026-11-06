---
name: city-engine street budget probe
description: An example that prices each of the starter city's street improvements at HERS-ST's lifecycle costs a lane-mile and prints what they cost each year and in all, in 2002 dollars.
type: report
location:
  - kind: file
    value: crates/game/examples/street-budget-probe.rs
---

Run with `cargo run --release -p game --example street-budget-probe -- [years]`, read at
commit 1526ce63. It takes the improvements game::Game::improvements gives each link over 60
years, priced by game::Game::improvement_costs at civic-infrastructure's HERS-ST costs for the
cost class of each street's functional class, at the small urban column the gameplay default
street-cost-urban-area-size names, times the link's lanes and length. Nothing is converted to
another year's dollars and nothing is fitted. It printed:

    HERS-ST costs, small urban column, thousands of 2002 dollars a lane-mile:
      urban_collector: resurface 205 (lifecycle-cost/us-hers-urban-minor-arterial-collector-resurfacing-cost-2002.yml), reconstruct 883 (lifecycle-cost/us-hers-urban-minor-arterial-collector-reconstruction-cost-2002.yml)
      urban_minor_arterial: resurface 205 (lifecycle-cost/us-hers-urban-minor-arterial-collector-resurfacing-cost-2002.yml), reconstruct 883 (lifecycle-cost/us-hers-urban-minor-arterial-collector-reconstruction-cost-2002.yml)
    80 links, 33.28 lane-km, over 60 yr:
      year   18: 27 links improved,     1381 thousand 2002 dollars
      year   20: 48 links improved,     2629 thousand 2002 dollars
      year   21:  5 links improved,      229 thousand 2002 dollars
      year   37:  7 links improved,      321 thousand 2002 dollars
      year   38: 20 links improved,     1060 thousand 2002 dollars
      year   40:  3 links improved,      138 thousand 2002 dollars
      year   41: 45 links improved,     2492 thousand 2002 dollars
      year   42:  5 links improved,      229 thousand 2002 dollars
      year   56:  7 links improved,      321 thousand 2002 dollars
      year   58: 20 links improved,     1060 thousand 2002 dollars
      in all 9859 thousand 2002 dollars, 164.3 thousand a year, 4.94 thousand a lane-km a year

Collectors and minor arterials fall in the same HERS-ST cost class, so every street resurfaces
at one price, and none is reconstructed. Nothing is spent for the first 17 years; then 4,239
thousand dollars, 43 percent of the 60 years' spending, falls in years 18 to 21, as every
street was laid new at the city's founding and wears out together.
