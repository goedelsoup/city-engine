---
name: city-engine property tax probe
description: An example that levies Fort Worth's property tax rate on each starter city dwelling's taxable value in 2024 dollars and prints it beside the 2025 water charges, never summed.
type: report
location:
  - kind: file
    value: crates/game/examples/property-tax-probe.rs
---

Run with `cargo run --release -p game --example property-tax-probe`, read at commit 2d12652a.
Its output:

    property tax in 2024 dollars (revenue-rate/fort-worth-property-tax-ad-valorem-2025.yml, finding/tad-2025-fort-worth-single-family-value.yml):
      0.6725 per 100 of a dwelling's 233538 taxable: 1570.54 a dwelling a year
      1560 dwellings: 2450.0 thousand 2024 dollars a year
    water charges: 485.73 a dwelling, 757.7 thousand 2025 dollars a year; not summed with the tax, being another year's dollars

Every dwelling is taxed on the single-family average's net taxable value by the gameplay
default property-tax-base. Its doc comment says floor for work is untaxed, no bound pack giving
its value.

Re-run at 53bf0d0c, the probe passing the founded city's block values to Game::property_tax, its
output is the same, the founded city paying the levy it did.
