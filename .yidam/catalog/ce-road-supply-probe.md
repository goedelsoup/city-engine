---
name: city-engine road supply probe
description: An example that closes each of the starter city's streets crossing a screenline and opens the ring round its grid, and prints the screenline's traffic counted on its links and on trips across it, the vehicle-km a day and the vehicle trips, beside the signs travel-demand's pack exports for roadspace taken away and lane-km added.
type: report
location:
  - kind: file
    value: crates/game/examples/road-supply-probe.rs
---

Run with `cargo run --release -p game --example road-supply-probe`, read at commit 4814f678. Its
output:

    travel-demand's roadspace-removal-cuts-screenline-traffic: Decrease; added-lane-km-raises-vkt: Increase
    screenline at x = 319.0 m crosses 4 streets
    city                 on links crossing  change  on trips across  change  vehicle-km a day  change  vehicle trips a day
    as founded                       22352   +0.0%            21033   +0.0%             31694   +0.0%                42683
    links 1,8 closed     refused: the trips from link 5 could no longer reach link 41
    links 11,18 closed               22043   -1.4%            21037   +0.0%             31913   +0.7%                42688
    links 21,28 closed               22045   -1.4%            21037   +0.0%             31918   +0.7%                42688
    links 31,38 closed   refused: the trips from link 43 could no longer reach link 9
    ring open                        23774   +6.4%            21088   +0.3%             33868   +6.9%                42728
    lane-km 33.28 as founded, 47.52 with the ring; arc elasticity of vehicle-km against lane-km 0.1862

The screenline runs north to south 1 m west of the grid's second column of junctions, so the
first column of blocks lies west of it. The links crossing it are counted both ways, and a trip
is across it when its two ends lie on either side, an end lying where the middle of its links
does. The vehicles and vehicle-km are each hour's trips assigned to equilibrium,
Game::vehicles_a_day, each link's vehicles times its length. The ring is every segment of
StarterCity::ring, built and opened at once. The signs are the pack's effects
roadspace-removal-cuts-screenline-traffic, from pathway/suppressed-demand.yml, and
added-lane-km-raises-vkt, from pathway/induced-demand.yml, each at verified. Its doc comment
says the two counts differ because the engine's trips start and end on a block's kerbs, so a
link that crosses the line carries the trip ends on it as well as the traffic crossing; that
the day's vehicle trips are ITE's for the city's land and do not change with its streets; that
neither effect gives a magnitude, so nothing is fitted to either; and that the output is
evidence about the engine, never about cities.

At e26546b9 the probe prints the pack's magnitudes beside its own figures, labelled as the corpus's:
roadspace removal -10.6%, the median of 62 results on the treated road's prior traffic, and added
lane-km an elasticity of 1.03 for US metropolitan interstates. Nothing is fitted to them.
