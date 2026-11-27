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

At fff620d2 the probe prints the tax on floor for work as a line of its own, and its header says
floor for work is taxed apart on the roll's appraised value a square metre. Its output:

    property tax in 2024 dollars (revenue-rate/fort-worth-property-tax-ad-valorem-2025.yml, finding/tad-2025-fort-worth-single-family-value.yml):
      0.6725 per 100 of a dwelling's 233538 taxable: 1570.54 a dwelling a year
      1560 dwellings: 2450.0 thousand 2024 dollars a year
    tax on floor for work in 2025 dollars (finding/tad-2025-fort-worth-commercial-floor-value.yml, finding/tad-2025-fort-worth-commercial-floor-value.yml):
      1247.32 a m² of an office's floor, 1261.53 of a shop's; 40000 m² of offices, 2500 of shops, 0 untaxed
      356.7 thousand 2025 dollars a year, each block's floor at its price against the founded city's average m²
    water charges: 485.73 a dwelling, 757.7 thousand 2025 dollars a year; not summed with the tax, being another year's dollars

Both work values come from one node of the pack, so the line names it twice. The levy is
Game::work_floor_tax at the development defaults' values and founding; the dwellings' line and
the water charges are unchanged.

Re-read at 114fb3fb. A dwelling's taxable value is 160016 2025 dollars, the pack's apartment
value a flat, so it pays 1076.11 a year and the 1560 dwellings 1678.7 thousand 2025 dollars; the
floor line is unchanged at 356.7. The water charges are now the tax's year, and the probe says
so: it prints them "apart from the tax, as the budget's lines are", and keeps the old clause
for when the years differ.
