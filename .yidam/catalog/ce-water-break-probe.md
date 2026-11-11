---
name: city-engine water break probe
description: An example that lays the starter city's water mains as the game does and prints the breaks they are expected to have a decade at a time as Shamir and Howard's model ages them.
type: report
location:
  - kind: file
    value: crates/game/examples/water-break-probe.rs
---

Run with `cargo run --release -p game --example water-break-probe`, read at commit 6c749e3. It
lays one main under each block (Game::mains), each with its own a drawn uniformly over the
pack's range from a fixed seed, laid new at 0.02 breaks a kilometre a year, and prints a decade
at a time over 60 years the city's breaks a year at the decade's start, the breaks expected
over it and the main with the most. The starting rate, the draw and the age at founding are
gameplay defaults; the range for a is civic-infrastructure's. Nothing is fitted. It printed:

    wayback-20240415051830-https-pp-bme-hu-ci-article-download: 24 mains, 3.84 km, laid at 0.02 breaks/km/yr and 0 yr old; a from 0.0566 to 0.1471 /yr (range 0.05 to 0.15)
    years  0 to 10:    0.077 breaks/yr at the start,      1.34 over the span; most in main 19 (a 0.1384): 0.09
    years 10 to 20:    0.217 breaks/yr at the start,      3.94 over the span; most in main 19 (a 0.1384): 0.35
    years 20 to 30:    0.652 breaks/yr at the start,     12.22 over the span; most in main 19 (a 0.1384): 1.38
    years 30 to 40:    2.067 breaks/yr at the start,     39.83 over the span; most in main 19 (a 0.1384): 5.50
    years 40 to 50:    6.864 breaks/yr at the start,    135.52 over the span; most in main 19 (a 0.1384): 21.96
    years 50 to 60:   23.719 breaks/yr at the start,    478.12 over the span; most in main 19 (a 0.1384): 87.66

The run took under 3 s. By year 50 the city's mains break some 300 times as often as at its
founding; as water-main-initial-break-rate's rationale says, the model is run past any span it
was fitted on.

Run at 2fce6f36, on the bigger grid, it printed:

    wayback-20240415051830-https-pp-bme-hu-ci-article-download: 40 mains, 6.08 km, laid at 0.02 breaks/km/yr and 0 yr old; a from 0.0544 to 0.1498 /yr (range 0.05 to 0.15)
    years  0 to 10:    0.122 breaks/yr at the start,      2.14 over the span; most in main 29 (a 0.1498): 0.09
    years 50 to 60:   40.841 breaks/yr at the start,    834.97 over the span; most in main 29 (a 0.1498): 165.76

The city's breaks scale with its 40 mains as before with 24; by year 50 they come some 330 times
as often as at its founding.

Run at ffeec9a4, where gameplay default water-main-break-set names the set, it printed:

    shamir-and-howard-1979-and-tabesh-et-al-2009-restated-range: 40 mains, 6.08 km, laid at 0.02 breaks/km/yr and 0 yr old; a from 0.0544 to 0.1498 /yr (range 0.05 to 0.15)
    years  0 to 10:    0.122 breaks/yr at the start,      2.14 over the span; most in main 29 (a 0.1498): 0.09
    years 10 to 20:    0.348 breaks/yr at the start,      6.36 over the span; most in main 29 (a 0.1498): 0.41
    years 20 to 30:    1.060 breaks/yr at the start,     20.05 over the span; most in main 29 (a 0.1498): 1.85
    years 30 to 40:    3.417 breaks/yr at the start,     66.59 over the span; most in main 29 (a 0.1498): 8.29
    years 40 to 50:   11.568 breaks/yr at the start,    231.33 over the span; most in main 29 (a 0.1498): 37.07
    years 50 to 60:   40.841 breaks/yr at the start,    834.97 over the span; most in main 29 (a 0.1498): 165.76

Only the set's name moves; every figure is as at 2fce6f36.
