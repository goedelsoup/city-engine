---
name: city-engine street design probe
description: An example that designs each street of the starter city for its own weekday traffic by the AASHTO 1993 flexible equation solved for structural number, beside the one pavement every street has.
type: report
location:
  - kind: file
    value: crates/game/examples/street-design-probe.rs
---

Run with `cargo run --release -p game --example street-design-probe -- 20`, read at commit
f0380aa. For each hour of a weekday it assigns the city's trips to equilibrium as the game
does, puts the heavy trips on their cheapest routes for each link's heavy share, and sums each
link's ESALs at the game's 1.09 a heavy pass and 0.0008 a car's. Times 365 and 20 years, with
no growth and no directional or lane factor, those are the link's design ESALs, and
Aashto93::structural_number gives the SN that carries them on the game's subgrade (7,500 psi),
reliability (Z_R 0) and fall in serviceability (4.2 to 2.5). The 20 years and the absent growth
are the probe's, not a corpus's; civic-infrastructure's design-ESAL node names Y and G and
exports neither. Nothing is fitted. It printed:

    48 of 48 links carry ESALs in a day; 48 carry heavy vehicles
    ESALs a day: least 29.0670, quartiles 176.9653 / 239.7336 / 354.1903, most 675.2474
    design ESALs over 20 years, millions: least 0.2122, quartiles 1.2918 / 1.7501 / 2.5856, most 4.9293
    structural number: least 2.1537, quartiles 2.9101 / 3.0604 / 3.2645, most 3.6286
    the one pavement now: SN 4.61, life 22.89 million ESALs; 0 links would need more
    years SN now would last at the day's ESALs: least 92.8753, quartiles 177.0625 / 262.2263 / 354.3849, most 2157.5588

The run took under 3 s.

At f08e97f the probe runs the game's own design, Game::esals_a_day and the design from
PavementDefaults, with `years` overriding the design period, and no longer prints the one
pavement, which the game no longer has. At 20 years it printed the same ESALs a day, design
ESALs and structural numbers as at f0380aa, least 2.1537 and most 3.6286.

Re-run at a0b80ff1, the game at 0e42e235, its heavy trips followed on the assignment's own routes
rather than each put whole on its cheapest route. Its output:

    80 of 80 links carry ESALs in a day; design over 20 years at growth 1
    ESALs a day: least 47.3968, quartiles 112.6213 / 191.2306 / 296.4797, most 561.4221
    design ESALs, millions: least 0.3460, quartiles 0.8221 / 1.3960 / 2.1643, most 4.0984
    structural number: least 2.3375, quartiles 2.6997 / 2.9477 / 3.1700, most 3.5212

The spread of the links' ESALs a day narrows, least 47.3968 and most 561.4221, its upper quartile
296.4797 and its median 191.2306.

Read again at 6864e01c, with the design period the pack's 15 years in place of 20. Design ESALs
run from 0.2560 to 3.0687 million, quartiles 0.6175, 1.0491 and 1.6154, and structural numbers
from 2.2227 to 3.3580, quartiles 2.5743, 2.8112 and 3.0200, against 2.3322 to 3.5202 at 20
years. The weekday ESALs are unchanged.

Read again at 3a74251f. The example takes an optional second argument, the modulus in psi,
set into the design's mr_psi, and its first line ends "on a {mr_psi} psi subgrade"; the rest of
the output without it is as at c184440f. As the game designs, 15 years at growth 1 on 7500 psi:
80 of 80 links carry ESALs in a day, from 226.1712 to 611.0786, quartiles 235.6246 / 310.4025 /
406.3100; design ESALs 1.2383 to 3.3457 million, quartiles 1.2900 / 1.6995 / 2.2245; structural
numbers 2.8897 to 3.4061, quartiles 2.9094 / 3.0455 / 3.1844. These differ from the 6864e01c
reading above by the engine's changes between, the traveller and heavy share among them, not by
this one [inference]. At `-- 15 3800`, the soft clay, the ESALs are the same and the structural
numbers run 3.7454 to 4.3768, quartiles 3.7701 / 3.9397 / 4.1101, 0.86 to 0.97 above the 7500
figures and under HERS's 4.5 floor.
