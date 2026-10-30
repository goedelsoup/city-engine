---
name: city-engine turns probe
description: An example that runs the starter city on the lens and counts the turns micro's vehicles take, their lane changes and missed turns, and how far their turning shares are from meso's.
type: report
location:
  - kind: file
    value: crates/game/examples/turns-probe.rs
---

Run with `cargo run --release -p game --example turns-probe`. It "Runs the starter city on the
lens, counting the turns micro's vehicles take, their lane changes and the turns they miss, and
how far their turning shares are from meso's". "A probe; output is evidence about the engine,
never about cities."

At main 487c62a it printed "lane changes 55784, for routes 1692, missed turns 14; micro's turns
differ from meso's by 0.047". On sim-core at dfcefb5, "lane changes 71220, for routes 1778,
missed turns 20; micro's turns differ from meso's by 0.047".
On sim-core at e750323, "lane changes 3195, for routes 1768, missed turns 17; micro's turns
differ from meso's by 0.047".

On sim-core at 5233803 the course rule was tried two other ways, uncommitted, in
MicroSim::onward. Trial A, one link: `leads_on` replaced by `|_l: LaneId| true`, so a lane is
on course if it leads to the link the route takes next at all. Trial B, one change back:
`let direct = |l: LaneId| after.is_none_or(...)` as `leads_on` was, and `leads_on` replaced by
`|l: LaneId| direct(l) || self.beside(l).any(direct)`, so a lane is on course too if it leads
onto a lane of the next link beside one that leads on. The probe printed, for A then B: "lane changes 4317, for routes 2195,
missed turns 118; micro's turns differ from meso's by 0.055" and "lane changes 3584, for routes
1898, missed turns 76; micro's turns differ from meso's by 0.049", against "3195, for routes
1768, missed turns 17" and 0.047 as committed.

On sim-core at 73b90df, with the trial of a lane change asking s0 of room described in
[the close probe](ce-close-probe.md): "lane changes 3223, for routes 1873,
missed turns 17; micro's turns differ from meso's by 0.043", against "3195, for routes 1768,
missed turns 17" and 0.047 as committed.

The probe runs from the city's busiest hour, 17:00, without walkers, over 30 minutes unless
given more; it has done so since 9721d23, so every count above is of 30 minutes, though the two
trials above were recorded as over 60. At 48c7089, on sim-core at 3e87e5c, over 30 minutes it
printed "lane changes 3195, for routes 1768, missed turns 17; micro's turns differ from meso's
by 0.047", and over 60 "lane changes 6398, for routes 3606, missed turns 43; micro's turns
differ from meso's by 0.052" and "60 min: micro 105.5 s; meso on its own shares 104.9 s, on
micro's 102.8 s". Trial A re-run there, uncommitted, gave "lane changes 4317, for routes 2195,
missed turns 118; micro's turns differ from meso's by 0.055" over 30 minutes, as recorded, and
"lane changes 8675, for routes 4393, missed turns 260; micro's turns differ from meso's by
0.061" over 60.
