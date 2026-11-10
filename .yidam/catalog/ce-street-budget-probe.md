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

Re-run at a0b80ff1, the game at 0e42e235, its heavy trips followed on the assignment's own routes
rather than each put whole on its cheapest route. Its output:

    HERS-ST costs, small urban column, thousands of 2002 dollars a lane-mile:
      urban_collector: resurface 205 (lifecycle-cost/us-hers-urban-minor-arterial-collector-resurfacing-cost-2002.yml), reconstruct 883 (lifecycle-cost/us-hers-urban-minor-arterial-collector-reconstruction-cost-2002.yml)
      urban_minor_arterial: resurface 205 (lifecycle-cost/us-hers-urban-minor-arterial-collector-resurfacing-cost-2002.yml), reconstruct 883 (lifecycle-cost/us-hers-urban-minor-arterial-collector-reconstruction-cost-2002.yml)
    80 links, 33.28 lane-km, over 60 yr:
      year   18: 27 links improved,     1381 thousand 2002 dollars
      year   20: 48 links improved,     2629 thousand 2002 dollars
      year   21:  5 links improved,      229 thousand 2002 dollars
      year   37: 14 links improved,      713 thousand 2002 dollars
      year   38: 13 links improved,      667 thousand 2002 dollars
      year   40:  2 links improved,       92 thousand 2002 dollars
      year   41: 46 links improved,     2537 thousand 2002 dollars
      year   42:  5 links improved,      229 thousand 2002 dollars
      year   56: 14 links improved,      713 thousand 2002 dollars
      year   58: 13 links improved,      667 thousand 2002 dollars
      in all 9859 thousand 2002 dollars, 164.3 thousand a year, 4.94 thousand a lane-km a year

Fewer links fall due at years 37 and 56 and more at 38 and 58, and one fewer at 20 and 41 and one
more at 21 and 42; the run's totals are unchanged.

Read again at 6864e01c, with pavements designed for 15 years. Over 60 years the 33.28 lane-km cost
14099 thousand 2002 dollars, 235.0 thousand a year and 7.06 thousand a lane-km a year, against
9859, 164.3 and 4.94 at 20 years; the first spending is 1381 thousand in year 14 and 2858 in year 15.
