---
name: city-engine pavement load probe
description: An example that designs every link's pavement for the starter city as it loads, then carries the industrial parks' heavy share times 1.5 and 2 and the city after rounds of development, and prints the weekday ESALs, the links loaded over and under design, the mean serviceability after the design period and the links worn out before it, beside the sign civic-infrastructure's pack exports for axle loading on pavement condition.
type: report
location:
  - kind: file
    value: crates/game/examples/pavement-load-probe.rs
---

Run with `cargo run --release -p game --example pavement-load-probe`, read at commit 3c725ed5.
Its output:

    civic-infrastructure's axle loading effect on PCI: Decrease, tier Inference
    pavements designed as the city loads, for 20 years, terminal serviceability 2.5
    loading                         weekday ESALs  more  less  mean serviceability at 20 yr  links worn out before
    as designed                           18641.9     0     0                           2.5000        0 of 80
    heavy share times 1.5                 27877.8    80     0                           1.2578       80 of 80
    heavy share times 2                   37113.7    80     0                           0.3771       80 of 80
    after 4 rounds of development         18634.0    24    56                           2.4968       24 of 80

The pavements are game::Game::pavements at the gameplay defaults, and each loading's weekday
ESALs game::Game::esals_a_day. The heavy shares are trials the level does not set. A link's
serviceability after the design period is its pavement's after the day's ESALs times 365 times
the period's years, with no growth, and a link wears out before it if its life's ESALs are fewer
than that. The effect is the pack's axle-loading-lowers-pci, from the node
failure-mode/flexible-pavement-serviceability-loss.yml, its span "The progressive loss of ride
quality and structural integrity in an asphalt pavement under repeated axle loading", its tier
inference, from its tier span "surveys report the same deterioration as falling PCI". Its doc
comment says the engine measures serviceability, not the index the pack names; that the pack
exports a sign and no magnitude, so nothing is fitted to it; and that the output is evidence
about the engine, never about cities. The probe does not say why development lowers the city's
weekday ESALs.
