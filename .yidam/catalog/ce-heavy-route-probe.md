---
name: city-engine heavy route probe
description: An example that runs rounds of development on the starter city and, for each, sets each link's heavy vehicles a day as the heavy trips follow the assignment's own routes against each heavy trip put whole on its cheapest route at the equilibrium's costs, printing each way's heavy vehicle-links and the most any link's heavy vehicles rose and fell from the city as founded.
type: report
location:
  - kind: file
    value: crates/game/examples/heavy-route-probe.rs
---

Run with `cargo run --release -p game --example heavy-route-probe`, read at commit a0b80ff1, the
game at 0e42e235. Its output:

    as founded, cheapest-route heavy vehicles a day stray from followed ones by up to 23.5% and -16.2% on a link
    round  followed vehicle-links  most up  most down  cheapest vehicle-links  most up  most down
        0                 16957.9     0.0%       0.0%                 16957.9     0.0%       0.0%
        1                 16956.3     0.9%      -0.6%                 16956.3    13.5%     -15.9%
        2                 16954.5     0.9%      -0.7%                 16954.5    15.1%     -15.6%
        3                 16952.5     1.4%      -1.0%                 16952.5    20.8%     -22.4%
        4                 16950.3     1.7%      -1.1%                 16950.3    18.2%     -26.8%
    round 5: new floor pays nowhere; nothing grew

Each hour the probe routes the city's trips to user equilibrium with game::route_with, its heavy
trips marked, and reads two loadings of the same heavy trips, followed, the assignment's marked
flows, and cheapest, each heavy trip whole on sim_core::assign::cheapest_routes at the costs the
equilibrium's flows give, as the game did before 0e42e235. Most up and most down are over the
links that carried at least one heavy vehicle a day as founded, in percent. Each round is
game::DevelopmentDefaults::develop, as the viewer's B runs it, growing only the mixed block. As
founded the two loadings put the same heavy vehicle-links on the streets but differ by up to 23.5%
and 16.2% on a link. As development runs, followed links move by at most 1.7% up and 1.1% down
while cheapest links move by up to 20.8% up and 26.8% down, and the two loadings' heavy
vehicle-links agree in every round. Its doc comment says the output is evidence about the engine,
never about cities.
