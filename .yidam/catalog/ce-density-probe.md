---
name: city-engine density probe
description: An example that sets Ciccone and Hall's density production function on hypothetical zones and prints output per worker, as ratios, against uniform density, against packing a fixed workforce into one of four blocks, and against the zone scale a cluster is read at, under γ and under θ.
type: report
location:
  - kind: file
    value: crates/game/examples/density-probe.rs
---

Run with `cargo run --release -p game --example density-probe`, read at commit c4fcc11c. The
zones are the engine's, not surveyed places: the starter city has no employment inside it, as
its one workplace, the industrial park, lies beyond its north gates with a floor area and no
land area. Output per worker over a set of zones is (1/N) Σ n (n/a)^(γ−1), from
urban-land-markets' q/a = (n/a)^γ, which carries the unit of area to the power 1 − γ, so the
probe prints only ratios between layouts of one workforce. It runs under γ, which the gameplay
default ciccone-hall-elasticity sets, and, as probes beside the default, under θ's estimate and
two standard errors either side. The four zones are the starter city's blocks between its
junctions, each 120 m square. Nothing is fitted and nothing in the loop has employment. It
printed:

    nonlinear-iv-1988-1989: γ 1.036, θ 1.052 (se 0.01); the game sums by 1.036
    employment everywhere k times as dense: output per worker against k = 1
             k             γ  θ−2se 1.032            θ  θ+2se 1.072
             2        1.0253       1.0224       1.0367       1.0512
             4        1.0512       1.0454       1.0747       1.1050
            10        1.0864       1.0765       1.1272       1.1803
           100        1.1803       1.1588       1.2706       1.3932
          1000        1.2823       1.2474       1.4322       1.6444
    a fixed workforce over four 14400 m² zones, a share s in one and the rest even: against s = 0.25
             s             γ  θ−2se 1.032            θ  θ+2se 1.072
          0.25        1.0000       1.0000       1.0000       1.0000
           0.4        1.0020       1.0018       1.0030       1.0042
          0.55        1.0076       1.0068       1.0112       1.0159
           0.7        1.0167       1.0148       1.0245       1.0347
          0.85        1.0298       1.0264       1.0438       1.0619
             1        1.0512       1.0454       1.0747       1.1050
    all of it on a share f of a region: read in zones that see the cluster, against one zone over the region
           1/f             γ  θ−2se 1.032            θ  θ+2se 1.072
             4        1.0512       1.0454       1.0747       1.1050
            16        1.1050       1.0928       1.1551       1.2209
           100        1.1803       1.1588       1.2706       1.3932
          1000        1.2823       1.2474       1.4322       1.6444
         10000        1.3932       1.3428       1.6144       1.9409
        100000        1.5136       1.4454       1.8197       2.2909

Under γ, output per worker rises by 2^0.036, 2.5%, each time employment doubles everywhere, and
by 28% across a thousandfold rise in density; under θ by 3.7% a doubling and 43% across a
thousand. Packing all of a fixed workforce into one of four equal blocks, against spreading it
evenly, gives the same 5.1% as quadrupling density everywhere, and putting 55% in that block
gives 0.8%, under a sixth of it: the gain is convex in the share packed. Reading the same
cluster in zones fine enough to see it, against one zone over a region f times its size, gives
exactly the gain of a 1/f-fold rise in density, (1/f)^(γ−1), with nothing in the city changed:
5.1% for one block against four, 18% against a hundred and 51% against a hundred thousand. So
the relation, summed over the engine's zones, answers to how finely the engine zones as much as
to how the city is built, and the corpus's relation is a county's. Two standard errors on θ span
1.032 to 1.072, which moves the thousandfold gain from 25% to 64%, more than the choice between
γ and θ's estimate does.
