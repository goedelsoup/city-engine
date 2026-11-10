---
name: city-engine peak probe
description: An example that sets the trips the game gives each rated land use in ITE's AM and PM peak windows, on the NTS start-time profile and on NHTS 2022's bins, beside the pack's own ITE peak-hour rates.
type: report
location:
  - kind: file
    value: crates/game/examples/peak-probe.rs
---

Run with `cargo run --release -p game --example peak-probe`, read at commit f2f6b8a. For each
land use in the gameplay default macro-trip-generation-rates it multiplies the weekday-daily
rate by the share of a day's trips the profile puts in each hour from 07:00 to 09:00 and from
16:00 to 18:00, takes the busier hour of each window, and prints it beside the pack's
`r_<code>_weekday_am_peak` or `_pm_peak` rate from whichever ITE set holds it, with their ratio.
It does the same on the start-time distribution's `fhwa-nhts-2022` set, whose three-hour bins it
spreads evenly over their hours, an assumption of the probe's. Nothing is fitted. It printed
"NTS busiest hour share 0.129", and by hour "07:00 NTS 0.061 NHTS 0.0593", "08:00 NTS 0.129
NHTS 0.0593", "16:00 NTS 0.080 NHTS 0.0733" and "17:00 NTS 0.078 NHTS 0.0733". By land use,
as LU, daily rate, window, ITE set, ITE's peak rate, the game's on NTS and its ratio, and on
NHTS and its ratio, per dwelling or per 1,000 sq ft:

    210     9.43   am   spokane-2025   0.700   1.216   1.74   0.560   0.80
    210     9.43   pm   spokane-2025   0.940   0.754   0.80   0.692   0.74
    215     7.20   am   spokane-2025   0.480   0.929   1.94   0.427   0.89
    215     7.20   pm   spokane-2025   0.570   0.576   1.01   0.528   0.93
    220     6.74   am   spokane-2025   0.400   0.869   2.17   0.400   1.00
    220     6.74   pm   spokane-2025   0.510   0.539   1.06   0.494   0.97
    221     4.54   am   spokane-2025   0.370   0.586   1.58   0.269   0.73
    221     4.54   pm   spokane-2025   0.390   0.363   0.93   0.333   0.85
    130     3.37   am      ceqa-2022   0.340   0.435   1.28   0.200   0.59
    130     3.37   pm      ceqa-2022   0.340   0.270   0.79   0.247   0.73

So on NTS the game's AM peak runs 1.28 to 2.17 times ITE's and its PM peak 0.79 to 1.06 times;
on NHTS spread evenly, 0.59 to 1.00 throughout. LU 210's daily rate is CEQA 2024's and its peak
rates Spokane 2025's, since no set holds both. Its output is evidence about the engine, never
about cities.

Read again at commit 7aa631a, where it sets each land use's own game shares beside ITE's peak
rates as well as NTS's all-purposes shares and NHTS's bins. The game's ratios are 0.88 and 0.89
for LU 210, 1.19 and 1.19 for 215, 1.10 and 1.26 for 220, and 1.06 and 1.09 for 221, AM then PM;
LU 130, still on NTS's shares, keeps 1.28 and 0.79. Its output is evidence about the engine,
never about cities.

Read again at 92ad336c, with land-use-activity at 5ed7e3a5, where LU 710 and 820 take ITE's own
shares and 820 gains an AM peak rate, 0.84 per 1,000 sq ft GLA from palm-beach-county-2022. The
game's ratios to ITE's peak-hour rates are 0.63 and 0.78 for LU 710, AM then PM, where NTS's
shares give 0.92 and 0.60, and 1.01 and 0.93 for LU 820, where NTS's give 5.68 and 0.87. LU 130,
still on NTS's shares, keeps 1.28 and 0.79, and the housing uses keep theirs. Its output is
evidence about the engine, never about cities.
