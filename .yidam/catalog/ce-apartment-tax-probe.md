---
name: city-engine apartment tax probe
description: An example that reads urban-land-markets' Tarrant 2025 apartment appraised value a square foot of gross floor and, from 46a043e0, its value a flat, and prints what a flat would be worth and pay at each, beside the base the game taxes a flat on; from 23b9022e that base is the value a flat, and the floor line stays applied to nothing.
type: report
location:
  - kind: file
    value: crates/game/examples/apartment-tax-probe.rs
---

Run with `cargo run --release -p game --example apartment-tax-probe`, read at commit 46a043e0,
the pack at urban-land-markets eb5da7a. Its output:

    the engine applies none of this; it measures the pack's apartment line against the base the game taxes a flat on
    apartment appraised value: 144.32 2025 dollars a square foot of gross floor, 1553.45 a square metre (finding/tad-2025-fort-worth-apartment-floor-value.yml)
    rate 0.6725 per 100 (revenue-rate/fort-worth-property-tax-ad-valorem-2025.yml)
    today's base, the single-family net taxable value: 233538 2024 dollars a flat, tax 1570.54 a year; 1560 dwellings, 2450.0 thousand 2024 dollars a year (finding/tad-2025-fort-worth-single-family-value.yml)
      carried to 2025 by the ledger's price index: 239683 a flat, tax 1611.87, 2514.5 thousand 2025 dollars a year
    a flat of 154.3 m² (1661 ft²) of gross floor at the apartment value is worth today's base carried to 2025
    apartment appraised value a flat: 160016 2025 dollars (finding/tad-acs-2025-fort-worth-apartment-value-per-flat.yml)
      at the floor line it is 103.0 m² (1109 ft²) of gross floor; tax 1076.11 a flat, 1678.7 thousand 2025 dollars a year, 0.6676 of today's base carried
    gross m² a flat    ft²  value a flat, 2025 dollars  tax a flat  city a year, thousands  over today's base carried
               60.0    646                      93207      626.82                   977.8                     0.3889
               80.0    861                     124276      835.75                  1303.8                     0.5185
               92.9   1000                     144320      970.55                  1514.1                     0.6021
              100.0   1076                     155345     1044.69                  1629.7                     0.6481
              118.0   1270                     183287     1232.60                  1922.9                     0.7647
              120.0   1292                     186414     1253.63                  1955.7                     0.7778
              150.0   1615                     233017     1567.04                  2444.6                     0.9722

The game applies none of it: the probe reads the pack's apartment line through
binding::floor_value_line, not a gameplay default, and the tax a flat today stays the
single-family net taxable value's. The apartment line is in 2025 dollars and the single-family
line in 2024's, so the single-family figures are printed in their own year and, apart, carried
to 2025 by the ledger's CPI-U; the two are never summed. A flat is worth today's base carried
only at 154.3 m² of gross floor, 1,661 ft²; at the sibling node's 1,000 ft² the founded city's
1,560 flats would pay 1,514.1 thousand 2025 dollars a year against 2,514.5 carried, and at its
1,270 ft² 1,922.9. The areas may be given on the command line, in m². Its doc comment says the
output is evidence about the engine, never about cities.

From 46a043e0 the probe also reads the pack's line "Fort Worth apartment appraised value per
flat, 2025 roll over ACS flats", which the re-pin at 9cfb2c45 brought, through
binding::dwelling_value_line, and refuses it if its year is not the floor line's. A flat is
taxed 1,076.11 a year at it, 0.6676 of today's base carried, and the founded city's flats would
pay 1,678.7 thousand 2025 dollars against 2,514.5. At the floor line it is 103.0 m² of gross
floor, short of the 1,179 ft² the sibling node divides out, as the value a flat over that area
is about 135.7 a square foot, not 144.32. The candidate-area table and every line before it are
as at ab90a5b2.

Re-read at 114fb3fb. From 23b9022e property-tax-base names the pack's value a flat, so today's
base is that line and the probe's flat section reads 1.0000 of it; its doc comment and first
line now say the floor line is what the engine applies nowhere, and the base is whatever
property-tax-base names. Its output:

    the engine applies the floor line nowhere; it measures it against the base the game taxes a flat on
    apartment appraised value: 144.32 2025 dollars a square foot of gross floor, 1553.45 a square metre (finding/tad-2025-fort-worth-apartment-floor-value.yml)
    rate 0.6725 per 100 (revenue-rate/fort-worth-property-tax-ad-valorem-2025.yml)
    today's base, the value property-tax-base names: 160016 2025 dollars a flat, tax 1076.11 a year; 1560 dwellings, 1678.7 thousand 2025 dollars a year (finding/tad-acs-2025-fort-worth-apartment-value-per-flat.yml)
      carried to 2025 by the ledger's price index: 160016 a flat, tax 1076.11, 1678.7 thousand 2025 dollars a year
    a flat of 103.0 m² (1109 ft²) of gross floor at the apartment value is worth today's base carried to 2025
    apartment appraised value a flat: 160016 2025 dollars (finding/tad-acs-2025-fort-worth-apartment-value-per-flat.yml)
      at the floor line it is 103.0 m² (1109 ft²) of gross floor; tax 1076.11 a flat, 1678.7 thousand 2025 dollars a year, 1.0000 of today's base carried
    gross m² a flat    ft²  value a flat, 2025 dollars  tax a flat  city a year, thousands  over today's base carried
               60.0    646                      93207      626.82                   977.8                     0.5825
               80.0    861                     124276      835.75                  1303.8                     0.7766
               92.9   1000                     144320      970.55                  1514.1                     0.9019
              100.0   1076                     155345     1044.69                  1629.7                     0.9708
              118.0   1270                     183287     1232.60                  1922.9                     1.1454
              120.0   1292                     186414     1253.63                  1955.7                     1.1650
              150.0   1615                     233017     1567.04                  2444.6                     1.4562

Against the flat base every candidate area pays less than 1.0 of today's tax up to about 103 m²:
at the sibling node's 1,000 ft² a flat pays 0.9019 of it, and at 1,270 ft² 1.1454.
