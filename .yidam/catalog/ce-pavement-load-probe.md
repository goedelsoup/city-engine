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

Re-run at a0b80ff1, the game at 0e42e235, its heavy trips followed on the assignment's own routes
rather than each put whole on its cheapest route. Its output:

    civic-infrastructure's axle loading effect on PCI: Decrease, tier Inference
    pavements designed as the city loads, for 20 years, terminal serviceability 2.5
    loading                         weekday ESALs  more  less  mean serviceability at 20 yr  links worn out before
    as designed                           18641.9     0     0                           2.5000        0 of 80
    heavy share times 1.5                 27877.8    80     0                           1.2496       80 of 80
    heavy share times 2                   37113.7    80     0                           0.3645       80 of 80
    after 4 rounds of development         18634.0    22    58                           2.5020       22 of 80

The heavy share times 1.5 now lowers the links' mean serviceability after 20 years to 1.2496 and
times 2 to 0.3645, every link worn out before then, and after 4 rounds of development 22 links
carry more than their pavement was designed for and 58 fewer, the 22 those worn out before 20
years, at a mean serviceability of 2.5020.

Read again at 6864e01c, with pavements designed for 15 years. The mean serviceability at 15 years
is 1.0328 with the heavy share times 1.5 and 0.2275 times 2, against 1.2483 and 0.3650 at 20
years, all 80 links worn out before; after 6 rounds of development 24 of 80 are worn out early
and the mean is 2.5041.

Read again at 9ab98070, which leaves a block's own density out of the quantitative city's
spillover sums (gameplay default arsw-own-block-spillover, out). Its output:

    civic-infrastructure's axle loading effect on PCI: Decrease, tier Inference
    pavements designed as the city loads, for 15 years, terminal serviceability 2.5
    loading                         weekday ESALs  more  less  mean serviceability at 15 yr  links worn out before
    as designed                           18631.0     0     0                           2.5000        0 of 80
    heavy share times 1.5                 27861.6    80     0                           1.0328       80 of 80
    heavy share times 2                   37092.3    80     0                           0.2275       80 of 80
    after 7 rounds of development         18612.1    24    56                           2.5034       24 of 80

The figures that move are those the quantitative city's prices or the development they drive
reach.

Read again at c7decf31, which re-pins urban-land-markets at adfc721: a round of development is a
year, a paying block grows by its price over break-even raised to 0.042, the workers grow 0.97% a
round, and a commute within a block takes 54.96 s (gameplay defaults development-round-years,
floor-supply-years and regional-growth). Its output:

    civic-infrastructure's axle loading effect on PCI: Decrease, tier Inference
    pavements designed as the city loads, for 15 years, terminal serviceability 2.5
    loading                         weekday ESALs  more  less  mean serviceability at 15 yr  links worn out before
    as designed                           26901.7     0     0                           2.5000        0 of 80
    heavy share times 1.5                 40269.5    80     0                           1.4685       80 of 80
    heavy share times 2                   53637.3    80     0                           0.3915       80 of 80
    after 777 rounds of development       515009.7    52    28                           1.1230       52 of 80

Development now stops after 777 rounds rather than 9, so the last row is the city 777 years on
at the regional growth's pace; the figures that move are those the development round reaches.

Read again at 9966c864, the game at 307f70f9, where the trips are spread by the settled gamma
gravity model and each settle after a round of development starts from the drive the city last
settled on. Its output:

    civic-infrastructure's axle loading effect on PCI: Decrease, tier Inference
    pavements designed as the city loads, for 15 years, terminal serviceability 2.5
    loading                         weekday ESALs  more  less  mean serviceability at 15 yr  links worn out before
    as designed                           26901.3     0     0                           2.5000        0 of 80
    heavy share times 1.5                 40268.9    80     0                           1.4685       80 of 80
    heavy share times 2                   53636.5    80     0                           0.3917       80 of 80
    after 870 rounds of development      1036819.0    52    28                           1.1497       52 of 80

Development now stops after 870 rounds rather than 777, and the city then loads its pavements with
1036819.0 weekday ESALs against 515009.7; the designed and multiplied loads move in the first
decimal. A run outside the repository timing the same development found each settle taking 1 to 3
passes to round 650, 5 and 7 at rounds 700 and 750, and all 50 of SETTLING_PASSES at round 800,
which ends a settle short of the feedback's share; the probe does not report that.
