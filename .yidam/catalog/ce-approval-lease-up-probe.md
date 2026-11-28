---
name: city-engine approval and lease-up probe
description: An example that prices urban-land-markets' approval period and apartment lease-up around the pro forma's build period on the starter city, printing break-even for living and for work, each block's residuals, the paying blocks and a hundred rounds of development for play, approval at either end of the pack's band, lease-up to half and to nine-tenths let, and the longest of both.
type: report
location:
  - kind: file
    value: crates/game/examples/approval-lease-up-probe.rs
---

Run with `cargo run --release -p game --example approval-lease-up-probe`, read at commit
a39d5481. The stages come from binding::game_pro_forma_stages, which reads the pro forma's
approval_period band and lease_up_to_half and lease_up_to_nine_tenths from the pack pinned at
5848c00, each at its tier with its node and span, and chooses nothing from gameplay defaults.
sim_core::proforma::Stages prices them: approval before the build period, the land bought at
application, so both the building and the sale wait it; lease-up after it, the sale alone
waiting, with no rent counted during letting. Each case runs as DevelopmentDefaults with its
stages, lease-up on floor for living only as the pack's lease-up is apartments'; play prices no
stage. Its output, the residual table abridged to the block where new floor pays:

    read parameter/residual-land-value-pro-forma-approval-period.yml at Inference: "lower: 3.7\n  upper: 8.4"
    read parameter/residual-land-value-pro-forma-lease-up-to-half.yml at Inference: "value: 3"
    read parameter/residual-land-value-pro-forma-lease-up-to-nine-tenths.yml at Inference: "value: 12"
    build period 21.7 mo at 0.0809/yr, costs at 0.4 of it; break-even 1.1406 as played
    residuals at the starting city's prices, living then work, by case
      block               as played          approval low         approval high         lease-up half         lease-up 9/10          both longest
      (2, 3)    +0.1174    -0.0408    +0.1145    -0.0398    +0.1109    -0.0385    +0.0939    -0.0408    +0.0261    -0.0408    +0.0247    -0.0385
    starting city: 1560 dwellings, 42500 commercial m², 4456 veh/h in the busiest hour
              case  approval  lease-up  be live  be work   paying     rounds      dwellings commercial m²
         as played    0.0 mo    0.0 mo   1.1406   1.1406   1L  0W       100+      2860 (+83.33%)     72640 (+70.92%)  4915 veh/h at 17:00
      approval low    3.7 mo    0.0 mo   1.1406   1.1406   1L  0W       100+      2860 (+83.33%)     72640 (+70.92%)  4915 veh/h at 17:00
     approval high    8.4 mo    0.0 mo   1.1406   1.1406   1L  0W       100+      2860 (+83.33%)     72640 (+70.92%)  4915 veh/h at 17:00
     lease-up half    0.0 mo    3.0 mo   1.1639   1.1406   1L  0W       100+      2805 (+79.81%)     72640 (+70.92%)  4904 veh/h at 17:00
     lease-up 9/10    0.0 mo   12.0 mo   1.2367   1.1406   1L  0W       100+      2655 (+70.19%)     72639 (+70.92%)  4872 veh/h at 17:00
      both longest    8.4 mo   12.0 mo   1.2367   1.1406   1L  0W       100+      2655 (+70.19%)     72639 (+70.92%)  4872 veh/h at 17:00

What it reads: approval multiplies the residual by its discount, taking 2.5% off at 3.7 months
and 5.5% at 8.4, so negative residuals move toward nothing as positive ones fall, and it leaves
break-even, the paying blocks and development where they were; how long approval takes decides
nothing development does, so long as the land is bought at application, and nothing at all were
it bought at the permit. Lease-up raises break-even for living from 1.1406 to 1.1639 at 3 months
and 1.2367 at 12; the homes beside the northern offices still pay, 9.4% and 2.6% of their
building cost against 11.7%, and every other block that did not pay still does not. Over 100
rounds the city reaches 2,805 and 2,655 dwellings against 2,860, 1.9% and 7.2% fewer, its
commercial floor and its busiest hour's vehicles about as they were, and it is still growing in
every case. The figures are evidence about the engine, never about cities.
