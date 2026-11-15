---
name: city-engine noise annoyance probe
description: An example that gives what the viewer's noise annoyance line gives, the share of the starter city's dwellings' residents highly annoyed by the road noise at their façades by Guski 2017's curve, as founded, under each speed limit, with only the streets beside homes signed 30 km/h and after rounds of development, with the odds against the founded city by the review's pooled slope.
type: report
location:
  - kind: file
    value: crates/game/examples/noise-annoyance-probe.rs
---

Run with `cargo run --release -p game --example noise-annoyance-probe`, read at commit 8a40ba37,
the game at 8a40ba37. For each case it calls Game::noise_health for the level the average dwelling
hears and Game::noise_annoyance, which takes each block's level at its most exposed façade for
all its dwellings, reads the curve of the gameplay default road-noise-annoyance-curve at it,
held within road-noise-annoyance-curve-range, and weights the share over the dwellings, a
household to a dwelling and none where nothing passes; the odds against the founded city are
road-noise-annoyance-odds-ratio to the power of a tenth of the average dwelling's change in
level. The limits are signed on every street by Game::load_under, the streets beside homes by
Game::set_street_limit, and the five rounds of development are DevelopmentDefaults::develop with
no trips split by mode and no heavy trips. Its output:

    dose-response/guski-2017-road-noise-annoyance.yml at [verified]: %HA = 78.927 − 3.1162 × Lden + 0.0342 × Lden² over 40–80 dB, 9.99% at 53.3 dB; odds 3.033 per 10 dB; a dwelling nothing passes has none
    case                               dwellings  average Lden  highly annoyed  share %  quietest home %  loudest home %  odds vs founded
    as founded                              1560         66.79           364.5    23.36            22.75           24.00           1.0000
    every street 50 km/h                    1560         65.43           334.5    21.44            20.86           22.05           0.8595
    every street 40 km/h                    1560         64.76           320.7    20.55            19.99           21.15           0.7983
    every street 30 km/h                    1560         64.04           306.2    19.63            19.08           20.19           0.7371
    streets beside homes 30 km/h            1560         63.99           305.2    19.57            18.85           20.19           0.7328
    after 5 rounds of development           1565         66.79           365.6    23.36            22.74           24.01           1.0001

The curve gives 9.99% at 53.3 dB, WHO's figure for the guideline level. Every lever lowers the
share, since every façade stays on the rising side of the curve's minimum near 45.6 dB, and none
takes a façade below the 40–80 dB range it holds over. The two 30 km/h cases differ by a tenth
of a point in the quietest home and not at the loudest, as the loudest home is on a street
beside homes either way. The figures are evidence about the engine, never about cities.
