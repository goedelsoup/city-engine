---
name: city-engine budget probe
description: An example that lists the starter city's street and mains spending and its water, property tax and cordon charge takings a year, each in its own price year's dollars, and totals them only within each price year.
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

At cd4536ac it takes a second argument, a charge in 1990 dollars on the office blocks, else
none, and prints a fifth line. Run with `-- 100 4`, the first and last lines change to:

    the cordon on the office blocks charges 4 1990 dollars a vehicle; 2195 vehicles cross in a day, on 250 days a year
      takes    2195.0 in 1990 dollars  cordon charge        (model/koppelman-bhat-2006-bay-area-work-nested-logit.yml)
      1990: spends      0.0, takes   2195.0

and the other four lines are as above. With a charge of 0, 2384 vehicles cross in a day and the
line takes 0.0; with 1, 2339 cross and it takes 584.8.

Read again at 6864e01c, with pavements designed for 15 years and land-use-activity at 5ed7e3a5.
Over 100 years the street line spends 260.3 thousand 2002 dollars a year, against 183.4, and
235.0 over 60 years; the other lines are unchanged. 2349 vehicles cross the office cordon in a
day uncharged, and at a charge of 4 the line takes 2158.0 thousand 1990 dollars.

Read again at 0340dddb, cordon-charge-days-a-year still 250. Its output:

    the cordon on the office blocks charges 0 1990 dollars a vehicle; 2291 vehicles cross in a day, on 250 days a year
    the city's budget, thousands of dollars a year, spending averaged over 100 years:
      spends    261.5 in 2002 dollars  street improvements  (lifecycle-cost/us-hers-urban-minor-arterial-collector-reconstruction-cost-2002.yml, lifecycle-cost/us-hers-urban-minor-arterial-collector-resurfacing-cost-2002.yml)
      spends    146.5 in 2023 dollars  water main renewal   (lifecycle-cost/fort-worth-cast-iron-water-main-replacement-estimate-2023.yml)
      takes     757.7 in 2025 dollars  water charges        (revenue-rate/fort-worth-water-service-charge-fixed-2025.yml, revenue-rate/fort-worth-water-volume-rate-residential-2025.yml)
      takes    2450.0 in 2024 dollars  property tax         (revenue-rate/fort-worth-property-tax-ad-valorem-2025.yml, finding/tad-2025-fort-worth-single-family-value.yml)
      takes       0.0 in 1990 dollars  cordon charge        (model/koppelman-bhat-2006-bay-area-work-nested-logit.yml)
    by price year, summed only within one:
      1990: spends      0.0, takes      0.0
      2002: spends    261.5, takes      0.0
      2023: spends    146.5, takes      0.0
      2024: spends      0.0, takes   2450.0
      2025: spends      0.0, takes    757.7

Run with `-- 100 4`, the first and cordon lines are:

    the cordon on the office blocks charges 4 1990 dollars a vehicle; 2099 vehicles cross in a day, on 250 days a year
      takes    2099.3 in 1990 dollars  cordon charge        (model/koppelman-bhat-2006-bay-area-work-nested-logit.yml)
      1990: spends      0.0, takes   2099.3

Uncharged, 2291 vehicles cross the office cordon in a day; at a charge of 4, 2099 cross and the line
takes 2099.3 thousand 1990 dollars a year.

Read again at 791a1fe9, with the tax on floor for work a sixth line and the label column a
character wider. Its output:

    the cordon on the office blocks charges 0 1990 dollars a vehicle; 2291 vehicles cross in a day, on 250 days a year
    the city's budget, thousands of dollars a year, spending averaged over 100 years:
      spends    260.2 in 2002 dollars  street improvements   (lifecycle-cost/us-hers-urban-minor-arterial-collector-reconstruction-cost-2002.yml, lifecycle-cost/us-hers-urban-minor-arterial-collector-resurfacing-cost-2002.yml)
      spends    146.5 in 2023 dollars  water main renewal    (lifecycle-cost/fort-worth-cast-iron-water-main-replacement-estimate-2023.yml)
      takes     757.7 in 2025 dollars  water charges         (revenue-rate/fort-worth-water-service-charge-fixed-2025.yml, revenue-rate/fort-worth-water-volume-rate-residential-2025.yml)
      takes    2450.0 in 2024 dollars  property tax          (revenue-rate/fort-worth-property-tax-ad-valorem-2025.yml, finding/tad-2025-fort-worth-single-family-value.yml)
      takes       0.0 in 1990 dollars  cordon charge         (model/koppelman-bhat-2006-bay-area-work-nested-logit.yml)
      takes     356.7 in 2025 dollars  tax on floor for work (revenue-rate/fort-worth-property-tax-ad-valorem-2025.yml, finding/tad-2025-fort-worth-commercial-floor-value.yml)
    by price year, summed only within one:
      1990: spends      0.0, takes      0.0
      2002: spends    260.2, takes      0.0
      2023: spends    146.5, takes      0.0
      2024: spends      0.0, takes   2450.0
      2025: spends      0.0, takes   1114.4

The 2025 account takes the water charges and the new line together, 1114.4 thousand; the street
line reads 260.2 where 261.5, the kerb split having become frontage at 9257b845 between the
readings. Run with `-- 100 4`, 2099 vehicles cross and the cordon line takes 2099.3 thousand
1990 dollars, as before.

Re-read at 23b9022e. The property tax line takes 1678.7 in 2025 dollars, naming the
apartment value a flat's node, and the 2024 price year is gone: by price year 2025 takes 2793.2,
the water charges, the property tax and the tax on floor for work. Run with `-- 100 4` the
cordon line is unchanged at 2099.3 thousand 1990 dollars.
