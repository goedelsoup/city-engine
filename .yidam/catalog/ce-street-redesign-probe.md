---
name: city-engine street redesign probe
description: An example that reads civic-infrastructure's growth factors and HERS's thickening step at an improvement beside the game's one design of each street of the starter city, and prints what each would do to the streets' structure, improvements and street line.
type: report
location:
  - kind: file
    value: crates/game/examples/street-redesign-probe.rs
---

Run with `cargo run --release -p game --example street-redesign-probe` (arguments `[years]`,
default 60, and `[rounds]`, default 12), read at commit 8ba96f4c. It loads the starter city, the
pavement, street cost, thickness and development defaults, and reads the pack's
g_two_percent_fifty_years from the design-ESAL set the game's design names. First it prints the
growth factors the city could be designed to: the game's 1, SUDAS's formula
[(1 + r)^Y − 1] / (rY) at the game's regional growth over the design period, the pack's 1.692 and
the formula at 2 % over the period; then it runs `rounds` rounds of development on a second copy
of the game, as the development budget probe does, and gives the weekday ESALs' growth in all
and a round, the most any link rose, and SUDAS's factor at that rate a year over the design
period and over 50 years. Second, for each factor it designs every street
(PavementDefaults::design with its growth replaced) and prints the structural numbers, the first
improvement and the improvements a link by class over `years`, the reconstructions and the street
line a year in the costs' price year. Third it prints HERS's floor, Eq. 4.1 at the pack's
coefficients and Table 4-9's band by each street's design ESALs (Game::hers_floors): the bands'
counts, the floor, the floor less the designed structural number, the years a street raised to
the floor lasts at its day's ESALs (Pavement::life_esals), the raised schedule against the
game's (Game::improvements_raising against Game::improvements), and the year of the second
improvement over 3,000 years. Fourth, at 1.5 and 2 times each street's founding ESALs a day, it
runs both schedules with the pavement designed as founded and the floor by the heavier
forecast, and gives the improvements a link, the reconstructions, the structural number the
equation would design for the heavier load and the floor's excess over it. Nothing is fitted.
Only the links carrying ESALs are read. It printed:

    80 of 80 links carry ESALs in a day; design period 15 years
    growth factor G: game 1 (pavement-design-growth-factor); SUDAS at the game's regional growth 0.97 %/yr over 15 years 1.0708; pack's g_two_percent_fifty_years 1.692 (2 %/yr over 50 years); SUDAS 2 %/yr over 15 years 1.1529
    development: 12 rounds grew the weekday ESALs 26901.3 -> 26909.0, +0.029% in all, +0.0024% a round; the most any link rose +0.87%; SUDAS at that rate a year over 15 years 1.0002, over 50 years 1.0006
    designed at G 1.0000 (game):
      structural number: least 2.8897, quartiles 2.9094 / 3.0455 / 3.1844, most 3.4061
      arterials: first improvement, years: least 14.0000, quartiles 14.0000 / 14.0000 / 14.0000, most 14.0000
      arterials: improvements a link in 60 years: least 4.0000, quartiles 4.0000 / 4.0000 / 4.0000, most 4.0000
      collectors: first improvement, years: least 15.0000, quartiles 15.0000 / 15.0000 / 15.0000, most 15.0000
      collectors: improvements a link in 60 years: least 3.0000, quartiles 3.0000 / 3.0000 / 3.0000, most 3.0000
      reconstructions 0; street improvements 235.0 thousand 2002 dollars a year over 60 years
    designed at G 1.0708 (regional):
      structural number: least 2.9227, quartiles 2.9426 / 3.0803 / 3.2206, most 3.4445
      arterials: first improvement, years: least 14.0000, quartiles 15.0000 / 15.0000 / 15.0000, most 15.0000
      arterials: improvements a link in 60 years: least 3.0000, quartiles 3.0000 / 3.0000 / 3.0000, most 3.0000
      collectors: first improvement, years: least 16.0000, quartiles 16.0000 / 16.0000 / 16.0000, most 16.0000
      collectors: improvements a link in 60 years: least 3.0000, quartiles 3.0000 / 3.0000 / 3.0000, most 3.0000
      reconstructions 0; street improvements 212.0 thousand 2002 dollars a year over 60 years
    designed at G 1.6920 (pack):
      structural number: least 3.1530, quartiles 3.1744 / 3.3223 / 3.4725, most 3.7108
      arterials: first improvement, years: least 23.0000, quartiles 23.0000 / 23.0000 / 23.0000, most 23.0000
      arterials: improvements a link in 60 years: least 2.0000, quartiles 2.0000 / 2.0000 / 2.0000, most 2.0000
      collectors: first improvement, years: least 26.0000, quartiles 26.0000 / 26.0000 / 26.0000, most 27.0000
      collectors: improvements a link in 60 years: least 2.0000, quartiles 2.0000 / 2.0000 / 2.0000, most 2.0000
      reconstructions 0; street improvements 141.3 thousand 2002 dollars a year over 60 years
    HERS Eq. 4.1 at the first improvement, SN := max(SN, 1.5 + 29.5276/m x D_f), D_f Table 4-9's by the design ESALs (wayback-20260116150128-https-rosap-ntl-bts-gov-view-dot):
      D_f: 49 links at 4 in, 31 links at 5 in
      floor SN: least 4.5000, quartiles 4.5000 / 4.5000 / 5.2500, most 5.2500
      floor less designed SN: least 1.3720, quartiles 1.5345 / 1.6088 / 1.9529, most 2.1202
      years the raised street lasts at a day's ESALs: least 146.2544, quartiles 201.7611 / 235.0857 / 308.5215, most 422.7665
      raised: 80 of 80 links first improved when the game improves them; 80 improved once in 60 years and 0 more than once (the game: 0 once, 80 more than once)
      80 of 80 raised streets are improved a second time within 3000 years
      second improvement, years: least 193.0000, quartiles 261.0000 / 301.0000 / 322.0000, most 547.0000
    at 1.5 times the founding ESALs a day, designed as founded:
      the game's improvements a link in 60 years: least 5.0000, quartiles 5.0000 / 5.0000 / 6.0000, most 6.0000
      HERS's improvements a link in 60 years: least 1.0000, quartiles 1.0000 / 1.0000 / 1.0000, most 1.0000
      reconstructions: the game's 0, HERS's 0
      SN designed for the heavier load: least 3.0907, quartiles 3.1118 / 3.2569 / 3.4046, most 3.6392
      HERS floor less that SN: least 1.3871, quartiles 1.4076 / 1.7787 / 1.9327, most 2.0866
    at 2 times the founding ESALs a day, designed as founded:
      the game's improvements a link in 60 years: least 7.0000, quartiles 7.0000 / 7.0000 / 8.0000, most 8.0000
      HERS's improvements a link in 60 years: least 1.0000, quartiles 1.0000 / 1.0000 / 1.0000, most 1.0000
      reconstructions: the game's 0, HERS's 0
      SN designed for the heavier load: least 3.2414, quartiles 3.2634 / 3.4149 / 3.5686, most 3.8119
      HERS floor less that SN: least 1.4381, quartiles 1.6814 / 1.8533 / 1.9866, most 2.0086

The run took 15 s, the development rounds most of it.

What it says about the engine: its own development grows the weekday ESALs by 0.029 % in twelve
rounds, so the growth factor it designs to, 1, is within 0.0002 of what its own growth would
give over the design period, and the factors the corpus could give it, 1.0708 at the regional
rate and 1.692, design thicker streets that are resurfaced later and cost less a year; and HERS's
floor, read as the corpus holds it, is 1.37 to 2.12 above every street the engine designs, so
the first improvement would be the last for 193 to 547 years, which no horizon the game plays
would see. Under a load 1.5 or 2 times the founding one the game improves a street 5 to 8 times
in 60 years and HERS's rule once, and even the structural number redesigned for the heavier load
stands 1.39 to 2.09 below the floor.
