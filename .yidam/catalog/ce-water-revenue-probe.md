---
name: city-engine water revenue probe
description: An example that bills the starter city's dwellings Fort Worth's 2025 water charge and prints it beside the mains' renewal cost in 2023 dollars, never netted.
type: report
location:
  - kind: file
    value: crates/game/examples/water-revenue-probe.rs
---

Run with `cargo run --release -p game --example water-revenue-probe -- [years]`, read at commit
0587bc6f. Its output:

    water charges in 2025 dollars (revenue-rate/fort-worth-water-service-charge-fixed-2025.yml, revenue-rate/fort-worth-water-volume-rate-residential-2025.yml):
      service charge 13.75 a month; blocks a CCF:
          0.0 to    6.0: 2.28
          6.0 to   18.0: 3.19
         18.0 to   30.0: 4.29
         30.0 to      –: 5.37
      an account using 10.09 CCF (28.57 m³) a month: 40.48 a month, 485.73 a year
      1560 dwellings at 1 accounts each: 757.7 thousand 2025 dollars a year, 75.77 million over 100 years
    mains renewed over 100 years: 146.5 thousand 2023 dollars a year, 14.65 million in all; not netted against the charges, being another year's dollars

Every dwelling is one account on the 5/8" x 3/4" meter using 10.09 CCF a month, by the
gameplay defaults water-accounts-per-dwelling, water-meter-size and water-use-per-account. Its
doc comment says the charges pay for the whole utility, not its mains alone, and that no node
says what share of them renewal may draw.
