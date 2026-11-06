---
name: city-engine budget probe
description: An example that lists the starter city's street and mains spending and its water and property tax takings a year, each in its own price year's dollars, and totals them only within each price year.
type: report
location:
  - kind: file
    value: crates/game/examples/budget-probe.rs
---

Run with `cargo run --release -p game --example budget-probe -- [years]`, read at commit
19b6537f. Its output:

    the city's budget, thousands of dollars a year, spending averaged over 100 years:
      spends    183.4 in 2002 dollars  street improvements  (lifecycle-cost/us-hers-urban-minor-arterial-collector-reconstruction-cost-2002.yml, lifecycle-cost/us-hers-urban-minor-arterial-collector-resurfacing-cost-2002.yml)
      spends    146.5 in 2023 dollars  water main renewal   (lifecycle-cost/fort-worth-cast-iron-water-main-replacement-estimate-2023.yml)
      takes     757.7 in 2025 dollars  water charges        (revenue-rate/fort-worth-water-service-charge-fixed-2025.yml, revenue-rate/fort-worth-water-volume-rate-residential-2025.yml)
      takes    2450.0 in 2024 dollars  property tax         (revenue-rate/fort-worth-property-tax-ad-valorem-2025.yml, finding/tad-2025-fort-worth-single-family-value.yml)
    by price year, summed only within one:
      2002: spends    183.4, takes      0.0
      2023: spends    146.5, takes      0.0
      2024: spends      0.0, takes   2450.0
      2025: spends      0.0, takes    757.7

With 60 years given, the streets come to 164.3 and the mains to 118.7 thousand a year: the
average depends on the span, as renewal does not fall evenly over the years. Its doc comment says the city's balance
is not one number, the engine holding no price index.
