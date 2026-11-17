---
name: city-engine water break set probe
description: An example that lays the starter city's water mains under the game's defaults, under Kleiner and Rajani 2002's set at the game's rate and at its own N(t0), under the two fits by material the corpus holds and the pack leaves out, and under the range from 0.1 at age zero, and prints the network's rate a kilometre a year and per hundred miles, the breaks never renewed and renewed, the mains replaced, their life and the renewal's cost twenty years at a time, then a life grid and the game's mains renewed at lower levels.
type: report
location:
  - kind: file
    value: crates/game/examples/water-break-set-probe.rs
---

Run with `cargo run --release -p game --example water-break-set-probe -- [years]`, read at
commit a182fbff. It lays the mains as game::Game::mains does and renews them as
game::Game::main_replacement_costs does, under six WaterDefaults built in place: A the game's
(0.02 a kilometre a year, a over the restated range), B the pack's other set's a at the game's
rate, C that a at the set's own N(t0), D and E the held fits' own pairs read around the pack by
game::MainBreakFitDefaults, F the range from the age-zero 0.1. Per hundred miles is the engine's
arithmetic, 160.9344 per hundred miles a year for one a kilometre a year, so the rates read
beside surveys that count that way; the probe reads no survey. Its output at 100 years:

    40 mains, 6.08 km; the game lays each at 0.02 breaks/km/yr with a over 0.05 to 0.15 /yr (shamir-and-howard-1979-and-tabesh-et-al-2009-restated-range), replaces at 1 breaks/km/yr (160.9 per 100 mi·yr) at 350 2023 dollars a foot; fits read around the pack at Verified

    A: the game as laid
      years   0 to  20:  0.0200 breaks/km/yr at the start (   3.2 per 100 mi·yr); breaks      8.50 never renewed,     8.50 renewed (0.0699 /km/yr);  0 mains replaced
      years  20 to  40:  0.1744 breaks/km/yr at the start (  28.1 per 100 mi·yr); breaks     86.65 never renewed,    37.09 renewed (0.3050 /km/yr); 24 mains replaced
      years  40 to  60:  1.9026 breaks/km/yr at the start ( 306.2 per 100 mi·yr); breaks   1066.30 never renewed,    28.77 renewed (0.2366 /km/yr); 17 mains replaced
      years  60 to  80: 24.5792 breaks/km/yr at the start (3955.6 per 100 mi·yr); breaks  15036.48 never renewed,    32.78 renewed (0.2696 /km/yr); 25 mains replaced
      years  80 to 100: 358.4239 breaks/km/yr at the start (57682.7 per 100 mi·yr); breaks 233311.01 never renewed,    26.66 renewed (0.2192 /km/yr); 19 mains replaced
      a main's life 26.1 to 71.9 yr; renewal 24.10 thousand 2023 dollars a km a year over 100 yr

    B: kleiner-and-rajani-2002-ottawa-carleton-cast-and-ductile-iron-time-only-1973-98's a 0.027, laid at the game's 0.02
      years   0 to  20:  0.0200 breaks/km/yr at the start (   3.2 per 100 mi·yr); breaks      3.22 never renewed,     3.22 renewed (0.0265 /km/yr);  0 mains replaced
      years  20 to  40:  0.0343 breaks/km/yr at the start (   5.5 per 100 mi·yr); breaks      5.53 never renewed,     5.53 renewed (0.0455 /km/yr);  0 mains replaced
      years  40 to  60:  0.0589 breaks/km/yr at the start (   9.5 per 100 mi·yr); breaks      9.50 never renewed,     9.50 renewed (0.0781 /km/yr);  0 mains replaced
      years  60 to  80:  0.1011 breaks/km/yr at the start (  16.3 per 100 mi·yr); breaks     16.29 never renewed,    16.29 renewed (0.1340 /km/yr);  0 mains replaced
      years  80 to 100:  0.1734 breaks/km/yr at the start (  27.9 per 100 mi·yr); breaks     27.96 never renewed,    27.96 renewed (0.2299 /km/yr);  0 mains replaced
      a main's life 144.9 to 144.9 yr; renewal 0.00 thousand 2023 dollars a km a year over 100 yr

    C: kleiner-and-rajani-2002-ottawa-carleton-cast-and-ductile-iron-time-only-1973-98's a 0.027 at its N(t0) 0.054, a network's rate in 1973, not new pipe's
      years   0 to  20:  0.0540 breaks/km/yr at the start (   8.7 per 100 mi·yr); breaks      8.71 never renewed,     8.71 renewed (0.0716 /km/yr);  0 mains replaced
      years  20 to  40:  0.0927 breaks/km/yr at the start (  14.9 per 100 mi·yr); breaks     14.94 never renewed,    14.94 renewed (0.1229 /km/yr);  0 mains replaced
      years  40 to  60:  0.1590 breaks/km/yr at the start (  25.6 per 100 mi·yr); breaks     25.64 never renewed,    25.64 renewed (0.2108 /km/yr);  0 mains replaced
      years  60 to  80:  0.2729 breaks/km/yr at the start (  43.9 per 100 mi·yr); breaks     44.00 never renewed,    44.00 renewed (0.3618 /km/yr);  0 mains replaced
      years  80 to 100:  0.4682 breaks/km/yr at the start (  75.4 per 100 mi·yr); breaks     75.50 never renewed,    75.50 renewed (0.6209 /km/yr);  0 mains replaced
      a main's life 108.1 to 108.1 yr; renewal 0.00 thousand 2023 dollars a km a year over 100 yr

    D: cast iron 1961–71, N0 0.073 a 0.046
      years   0 to  20:  0.0730 breaks/km/yr at the start (  11.7 per 100 mi·yr); breaks     14.56 never renewed,    14.56 renewed (0.1198 /km/yr);  0 mains replaced
      years  20 to  40:  0.1832 breaks/km/yr at the start (  29.5 per 100 mi·yr); breaks     36.54 never renewed,    36.54 renewed (0.3005 /km/yr);  0 mains replaced
      years  40 to  60:  0.4596 breaks/km/yr at the start (  74.0 per 100 mi·yr); breaks     91.69 never renewed,    72.90 renewed (0.5995 /km/yr); 40 mains replaced
      years  60 to  80:  1.1534 breaks/km/yr at the start ( 185.6 per 100 mi·yr); breaks    230.09 never renewed,    16.80 renewed (0.1381 /km/yr);  0 mains replaced
      years  80 to 100:  2.8942 breaks/km/yr at the start ( 465.8 per 100 mi·yr); breaks    577.36 never renewed,    42.15 renewed (0.3466 /km/yr);  0 mains replaced
      a main's life 56.9 to 56.9 yr; renewal 11.48 thousand 2023 dollars a km a year over 100 yr

    E: ductile iron 1972–77, N0 0.064 a 0.037
      years   0 to  20:  0.0640 breaks/km/yr at the start (  10.3 per 100 mi·yr); breaks     11.53 never renewed,    11.53 renewed (0.0948 /km/yr);  0 mains replaced
      years  20 to  40:  0.1341 breaks/km/yr at the start (  21.6 per 100 mi·yr); breaks     24.16 never renewed,    24.16 renewed (0.1987 /km/yr);  0 mains replaced
      years  40 to  60:  0.2811 breaks/km/yr at the start (  45.2 per 100 mi·yr); breaks     50.63 never renewed,    50.63 renewed (0.4164 /km/yr);  0 mains replaced
      years  60 to  80:  0.5893 breaks/km/yr at the start (  94.8 per 100 mi·yr); breaks    106.12 never renewed,    69.97 renewed (0.5754 /km/yr); 40 mains replaced
      years  80 to 100:  1.2351 breaks/km/yr at the start ( 198.8 per 100 mi·yr); breaks    222.42 never renewed,    14.24 renewed (0.1171 /km/yr);  0 mains replaced
      a main's life 74.3 to 74.3 yr; renewal 11.48 thousand 2023 dollars a km a year over 100 yr

    F: the range from 0.1 at age zero
      years   0 to  20:  0.1000 breaks/km/yr at the start (  16.1 per 100 mi·yr); breaks     42.52 never renewed,    37.39 renewed (0.3075 /km/yr); 13 mains replaced
      years  20 to  40:  0.8719 breaks/km/yr at the start ( 140.3 per 100 mi·yr); breaks    433.24 never renewed,    48.39 renewed (0.3979 /km/yr); 37 mains replaced
      years  40 to  60:  9.5128 breaks/km/yr at the start (1530.9 per 100 mi·yr); breaks   5331.50 never renewed,    45.26 renewed (0.3722 /km/yr); 36 mains replaced
      years  60 to  80: 122.8960 breaks/km/yr at the start (19778.2 per 100 mi·yr); breaks  75182.38 never renewed,    48.92 renewed (0.4023 /km/yr); 37 mains replaced
      years  80 to 100: 1792.1196 breaks/km/yr at the start (288413.7 per 100 mi·yr); breaks 1166555.07 never renewed,    46.90 renewed (0.3857 /km/yr); 36 mains replaced
      a main's life 15.4 to 42.3 yr; renewal 45.40 thousand 2023 dollars a km a year over 100 yr

    years for a main to reach 1 breaks/km/yr, by its rate when laid (rows) and a (columns)
      laid at   a 0.027  a 0.037  a 0.046  a 0.05   a 0.1    a 0.15  
      0.02        144.9    105.7     85.0     78.2     39.1     26.1 
      0.054       108.1     78.9     63.5     58.4     29.2     19.5 
      0.064       101.8     74.3     59.8     55.0     27.5     18.3 
      0.073        96.9     70.7     56.9     52.3     26.2     17.4 
      0.1          85.3     62.2     50.1     46.1     23.0     15.4 

    the game's mains renewed at lower levels, over 100 yr
      replaced at 1.000 breaks/km/yr (160.9 per 100 mi·yr): life  26.1 to  71.9 yr,  85 replacements, breaks   133.81 (0.2201 /km/yr,  35.4 per 100 mi·yr), 24.10 thousand 2023 dollars a km a year
      replaced at 0.500 breaks/km/yr ( 80.5 per 100 mi·yr): life  21.5 to  59.2 yr, 106 replacements, breaks    83.54 (0.1374 /km/yr,  22.1 per 100 mi·yr), 30.22 thousand 2023 dollars a km a year
      replaced at 0.250 breaks/km/yr ( 40.2 per 100 mi·yr): life  16.9 to  46.5 yr, 144 replacements, breaks    52.79 (0.0868 /km/yr,  14.0 per 100 mi·yr), 41.10 thousand 2023 dollars a km a year
      replaced at 0.125 breaks/km/yr ( 20.1 per 100 mi·yr): life  12.2 to  33.7 yr, 205 replacements, breaks    34.03 (0.0560 /km/yr,   9.0 per 100 mi·yr), 58.40 thousand 2023 dollars a km a year

What it reads: every held starting rate (0.054, 0.064, 0.073, 0.1) lies above the game's 0.02,
and every held a (0.027, 0.037, 0.046) below the range's 0.05, so the two defaults pull apart.
At the game's rate a main reaches the level in 26.1 to 71.9 years under the range, 85.0 under
the cast iron's a and 144.9 under Kleiner and Rajani 2002's; at that set's own N(t0) it takes
108.1, so under the pack's one fitted set nothing is replaced in a century and the network ends
it at 0.47 a kilometre a year. The fits' own pairs live 56.9 and 74.3 years to the day, every
main alike since each configuration fixes a, so the 40 mains fall due together within one
twenty-year span and the renewal costs 11.48 thousand 2023 dollars a kilometre a year against
the game's 24.10; from 0.1 under the range the mains live 15.4 to 42.3 years and cost 45.40.
Renewed at the game's level the network averages 0.2201 a kilometre a year over the century,
35.4 per hundred miles a year, and the level itself is 160.9; replaced at 0.5 it averages 22.1
for 30.22 thousand a kilometre a year, at 0.25 14.0 for 41.10, at 0.125 9.0 for 58.40, the
replacements rising from 85 to 205. The renewed network's breaks at the game's level sit between
the pooled 14.0 and the cast iron's 34.8 the corpus holds from Folkman 2018, and its level is
some fifteen times the 11 the corpus holds as the surveyed utilities' target; both are read in
the probe's arithmetic, not from the pack, and are evidence about the engine, never about
cities.
