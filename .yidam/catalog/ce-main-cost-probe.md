---
name: city-engine main cost probe
description: An example that renews the starter city's water mains as the game does for a century, takes the length relaid and prices it at every water main cost line civic-infrastructure's pack exports, each band of a banded line, in its own year's dollars with the scope the pack quotes, then carries each a foot into 2023 by CPI-U and the NHCCI and into 2022 by ENR's CCI where the series prints both years.
type: report
location:
  - kind: file
    value: crates/game/examples/main-cost-probe.rs
---

Run with `cargo run --release -p game --example main-cost-probe`, read at commit 392d5e9a. It
renews the mains as game::Game::main_replacement_costs does under the game's defaults, sums the
length each replacement relays, filters the pack's costs to the nodes naming a water main, prices
the length at every value a foot or a mile, every key of a line given by key, in the line's own
year's dollars, and carries each a foot by game::carry_by into 2023 by each series that prints
2023 and into 2022 by the one that does not, where the series prints the line's year; a
quarterly year is the mean of its quarters (quarterly-index-year). Nothing is fitted, no year is
filled in, and no default is read beyond the game's own. It is listed in the probes' run-list
after water-break-set-probe. It printed:

    the game prices a replaced main at 350 2023 dollars a foot: lifecycle-cost/fort-worth-cast-iron-water-main-replacement-estimate-2023.yml at "6–8 in" (water-main-replacement-cost, water-main-replacement-cost-key)
    the starter city's renewal over 100 years: 40 mains, 6.08 km, laid at 0.02 and replaced at 1 breaks/km/yr; 85 replacements relay 12.76 km (41864 ft, 7.93 mi), 14652 thousand 2023 dollars as the game prices it, 24.10 thousand a km of network a year
    the pack's price index series, each as printed, a quarterly year the mean of the quarters printed (Mean):
      CPI-U: 1990 to 2025, 36 values, Verified
      ENR's CCI: 1990 to 2022, 33 values, Verified
      NHCCI: 2003-Q1 to 2025-Q2, 90 values, Verified
    9 water main cost lines exported; each below in its own year's dollars a foot, the renewal's 12.76 km priced at it, and carried as the engine's arithmetic where a series prints both years:
      lubbock-4-inch-water-main-aggregate-cost-2022 (Verified, USD2022/ft): 4-Inch Water Main, Lubbock Aggregate Cost per Foot (December 2022)
        scope: City of Lubbock pro rata unit cost schedule dated December 1, 2022 (column 'PRORATA 2022'). Installed, materials included, engineering excluded. Pipe priced as C900 PVC DR18. A charge schedule, not a bid or outturn; new main, not renewal.
        note: New main for pro rata charges, not renewal under built streets, which would likely cost more per foot [inference].
        45 USD2022/ft: 45.0 dollars a foot, 237600 a mile; renewal 1884 thousand 2022 dollars, 3.10 thousand a km a year
          carried: 46.9 a foot in 2023 by CPI-U, renewal 1961 thousand, 0.134 of the game's; 52.1 a foot in 2023 by NHCCI (4 and 4 quarters), renewal 2183 thousand, 0.149 of the game's
      lubbock-6-inch-water-main-aggregate-cost-2022 (Verified, USD2022/ft): 6-Inch Water Main, Lubbock Aggregate Cost per Foot (December 2022)
        scope: City of Lubbock pro rata unit cost schedule dated December 1, 2022 (column 'PRORATA 2022'). Installed, materials included, engineering excluded. Pipe priced as C900 PVC DR18. A charge schedule, not a bid or outturn; new main, not renewal.
        note: New main for pro rata charges, not renewal under built streets, which would likely cost more per foot [inference].
        65 USD2022/ft: 65.0 dollars a foot, 343200 a mile; renewal 2721 thousand 2022 dollars, 4.48 thousand a km a year
          carried: 67.7 a foot in 2023 by CPI-U, renewal 2833 thousand, 0.193 of the game's; 75.3 a foot in 2023 by NHCCI (4 and 4 quarters), renewal 3153 thousand, 0.215 of the game's
      lubbock-8-inch-water-main-aggregate-cost-2022 (Verified, USD2022/ft): 8-Inch Water Main, Lubbock Aggregate Cost per Foot (December 2022)
        scope: City of Lubbock pro rata unit cost schedule dated December 1, 2022 (column 'PRORATA 2022'). Installed, materials included, engineering excluded. Pipe priced as C900 PVC DR18. A charge schedule, not a bid or outturn; new main, not renewal.
        note: New main for pro rata charges, not renewal under built streets, which would likely cost more per foot [inference].
        89 USD2022/ft: 89.0 dollars a foot, 469920 a mile; renewal 3726 thousand 2022 dollars, 6.13 thousand a km a year
          carried: 92.7 a foot in 2023 by CPI-U, renewal 3879 thousand, 0.265 of the game's; 103.1 a foot in 2023 by NHCCI (4 and 4 quarters), renewal 4317 thousand, 0.295 of the game's
      lubbock-10-inch-water-main-aggregate-cost-2022 (Verified, USD2022/ft): 10-Inch Water Main, Lubbock Aggregate Cost per Foot (December 2022)
        scope: City of Lubbock pro rata unit cost schedule dated December 1, 2022 (column 'PRORATA 2022'). Installed, materials included, engineering excluded. Pipe priced as C900 PVC DR18. A charge schedule, not a bid or outturn; new main, not renewal.
        note: New main for pro rata charges, not renewal under built streets, which would likely cost more per foot [inference].
        106 USD2022/ft: 106.0 dollars a foot, 559680 a mile; renewal 4438 thousand 2022 dollars, 7.30 thousand a km a year
          carried: 110.4 a foot in 2023 by CPI-U, renewal 4620 thousand, 0.315 of the game's; 122.8 a foot in 2023 by NHCCI (4 and 4 quarters), renewal 5142 thousand, 0.351 of the game's
      lubbock-12-inch-water-main-aggregate-cost-2022 (Verified, USD2022/ft): 12-Inch Water Main, Lubbock Aggregate Cost per Foot (December 2022)
        scope: City of Lubbock pro rata unit cost schedule dated December 1, 2022 (column 'PRORATA 2022'). Installed, materials included, engineering excluded. Pipe priced as C900 PVC DR18. A charge schedule, not a bid or outturn; new main, not renewal.
        note: New main for pro rata charges, not renewal under built streets, which would likely cost more per foot [inference].
        128 USD2022/ft: 128.0 dollars a foot, 675840 a mile; renewal 5359 thousand 2022 dollars, 8.81 thousand a km a year
          carried: 133.3 a foot in 2023 by CPI-U, renewal 5579 thousand, 0.381 of the game's; 148.3 a foot in 2023 by NHCCI (4 and 4 quarters), renewal 6209 thousand, 0.424 of the game's
      fort-worth-cast-iron-water-main-replacement-estimate-2023 (Verified, USD2023/ft): Cast Iron Water Main Replacement, Fort Worth Estimate per Foot (2023 dollars)
        scope: Water Utility planning estimate of replacement cost per linear foot by diameter, in the City Manager's FY2024 budget response No. 24-014 (September 7, 2023). Not a bid tabulation or outturn; inclusions (engineering, paving, services) not stated. Inventory-weighted average $2,013,303 per mile.
        note: What the estimate includes (engineering, paving, service reconnection) is held open in the node and is not quoted here.
        under 6 in: 350 USD2023/ft: 350.0 dollars a foot, 1848000 a mile; renewal 14652 thousand 2023 dollars, 24.10 thousand a km a year, 1.000 of the game's
          carried: nothing by ENR's CCI into 2022: it prints no 2023
        6–8 in: 350 USD2023/ft: 350.0 dollars a foot, 1848000 a mile; renewal 14652 thousand 2023 dollars, 24.10 thousand a km a year, 1.000 of the game's
          carried: nothing by ENR's CCI into 2022: it prints no 2023
        10–12 in: 400 USD2023/ft: 400.0 dollars a foot, 2112000 a mile; renewal 16745 thousand 2023 dollars, 27.54 thousand a km a year, 1.143 of the game's
          carried: nothing by ENR's CCI into 2022: it prints no 2023
        14–16 in: 500 USD2023/ft: 500.0 dollars a foot, 2640000 a mile; renewal 20932 thousand 2023 dollars, 34.43 thousand a km a year, 1.429 of the game's
          carried: nothing by ENR's CCI into 2022: it prints no 2023
        18–24 in: 650 USD2023/ft: 650.0 dollars a foot, 3432000 a mile; renewal 27211 thousand 2023 dollars, 44.76 thousand a km a year, 1.857 of the game's
          carried: nothing by ENR's CCI into 2022: it prints no 2023
        over 24 in: 900 USD2023/ft: 900.0 dollars a foot, 4752000 a mile; renewal 37677 thousand 2023 dollars, 61.97 thousand a km a year, 2.571 of the game's
          carried: nothing by ENR's CCI into 2022: it prints no 2023
      philadelphia-water-main-replacement-cost-per-mile-2018 (Inference, USD2018/mi): Philadelphia Water Main Replacement Cost per Mile, as Reported (July 2018)
        scope: Per-mile replacement costs printed without attribution in a WHYY news explainer of July 13, 2018. No price-year, scope or source is stated. The date is the article's, and reading it as the price-year is inference. Not a sworn filing, bid or engineering estimate.
        source note: The 48-inch main's $6 million a mile is left out: it is one main, inside the transmission band.
        distribution: 1750000 USD2018/mi: 331.4 dollars a foot, 1750000 a mile; renewal 13875 thousand 2018 dollars, 22.82 thousand a km a year
          carried: 402.2 a foot in 2023 by CPI-U, renewal 16837 thousand, 1.149 of the game's; 389.7 a foot in 2022 by ENR's CCI, renewal 16315 thousand; 559.3 a foot in 2023 by NHCCI (4 and 4 quarters), renewal 23416 thousand, 1.598 of the game's
        transmission: 4250000 USD2018/mi: 804.9 dollars a foot, 4250000 a mile; renewal 33697 thousand 2018 dollars, 55.42 thousand a km a year
          carried: 976.7 a foot in 2023 by CPI-U, renewal 40889 thousand, 2.791 of the game's; 946.4 a foot in 2022 by ENR's CCI, renewal 39621 thousand; 1358.4 a foot in 2023 by NHCCI (4 and 4 quarters), renewal 56867 thousand, 3.881 of the game's
      philadelphia-8-inch-water-main-relay-1982 (Verified, USD1982/ft): 8-Inch Water Main Relay, Philadelphia Mean Cost per Foot (1982 dollars)
        scope: Mean of annual average bid prices paid to contractors by the Philadelphia Water Department, 1973–1982, each year adjusted to 1982 dollars by Walski with ENR for Philadelphia; SD $11.8 between years (10 years). Contractor cost only: excludes specifications and inspection. Relay-only contracts (water main alone), not relay/reconstruction with sewer.
        source note: Walski's own adjustment to 1982 dollars with ENR for Philadelphia, not a conversion made here.
        96.6 USD1982/ft: 96.6 dollars a foot, 510048 a mile; renewal 4044 thousand 1982 dollars, 6.65 thousand a km a year
          carried: nothing by CPI-U into 2023: it prints no 1982; nothing by ENR's CCI into 2022: it prints no 1982; nothing by NHCCI into 2023: it prints no 1982
      philadelphia-12-inch-water-main-relay-1982 (Verified, USD1982/ft): 12-Inch Water Main Relay, Philadelphia Mean Cost per Foot (1982 dollars)
        scope: Mean of annual average bid prices paid to contractors by the Philadelphia Water Department, 1973–1982, each year adjusted to 1982 dollars by Walski with ENR for Philadelphia; SD $32.4 between years (10 years). Contractor cost only: excludes specifications and inspection. Relay-only contracts (water main alone), not relay/reconstruction with sewer.
        source note: Walski's own adjustment to 1982 dollars with ENR for Philadelphia, not a conversion made here.
        115.5 USD1982/ft: 115.5 dollars a foot, 609840 a mile; renewal 4835 thousand 1982 dollars, 7.95 thousand a km a year
          carried: nothing by CPI-U into 2023: it prints no 1982; nothing by ENR's CCI into 2022: it prints no 1982; nothing by NHCCI into 2023: it prints no 1982
