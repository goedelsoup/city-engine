---
name: city-engine arsw probe
description: An example that sets Ahlfeldt, Redding, Sturm and Wolf's quantitative city on the starter city's four blocks and on a hypothetical row of nine, and prints where workers live and work, the commutes, and wages and floor and land prices as ratios, under the Berlin estimates and with the spillovers set to none.
type: report
location:
  - kind: file
    value: crates/game/examples/arsw-probe.rs
---

Run with `cargo run --release -p game --example arsw-probe`, read at commit 3de1afac. The
model is sim-core's arsw, on the six Berlin pooled estimates and the paper's three shares, all
gameplay defaults read around urban-land-markets' pack, which does not carry the model. The
engine's closure gives each block its floor for living and for work and holds one worker, so
only shares and ratios mean anything. On the starter city a block's residential floor is its
dwellings and its commercial floor its offices' floor area and its shopping centre's leasable
area; land and fundamentals are one everywhere; a worker walks from block centre to block
centre along the streets at 1.34 m/s, the mean of the walkers' desired speeds, 89.6 s a block.
The row is nine blocks of equal floor, homes but for offices in the middle. Nothing is fitted
and nothing in the loop runs the model. It printed:

    ε 7.7143, ν 0.0987/min, λ 0.0657, δ 0.3594/min, η 0.1444, ρ 0.7376/min; α 0.8, β 0.75, µ 0.75
    a block's walk is 120 m at 1.34 m/s, 89.6 s
    the starter city's blocks: dwellings and commercial m²
      SW    240        0
      SE      0    15000
      NW      0    17500
      NE    240        0
    estimates: 78 iterations
      block residents  workers  wage/SE  floor price/SW  commercial price/SE  land/SW
         SW    0.5000   0.0000        -          1.0000                    -   1.0000
         SE    0.0000   0.4741   1.0000               -               1.0000        -
         NW    0.0000   0.5259   1.0135               -               0.9636        -
         NE    0.5000   0.0000        -          1.0000                    -   1.0000
      commutes: SW→SE 0.2371, SW→NW 0.2629, NE→SE 0.2371, NE→NW 0.2629
    λ = 0: 78 iterations
      block residents  workers  wage/SE  floor price/SW  commercial price/SE  land/SW
         SW    0.5000   0.0000        -          1.0000                    -   1.0000
         SE    0.0000   0.4766   1.0000               -               1.0000        -
         NW    0.0000   0.5234   1.0122               -               0.9527        -
         NE    0.5000   0.0000        -          1.0000                    -   1.0000
      commutes: SW→SE 0.2383, SW→NW 0.2617, NE→SE 0.2383, NE→NW 0.2617
    η = 0: 78 iterations
      block residents  workers  wage/SE  floor price/SW  commercial price/SE  land/SW
         SW    0.5000   0.0000        -          1.0000                    -   1.0000
         SE    0.0000   0.4741   1.0000               -               1.0000        -
         NW    0.0000   0.5259   1.0135               -               0.9636        -
         NE    0.5000   0.0000        -          1.0000                    -   1.0000
      commutes: SW→SE 0.2371, SW→NW 0.2629, NE→SE 0.2371, NE→NW 0.2629
    λ = η = 0: 78 iterations
      block residents  workers  wage/SE  floor price/SW  commercial price/SE  land/SW
         SW    0.5000   0.0000        -          1.0000                    -   1.0000
         SE    0.0000   0.4766   1.0000               -               1.0000        -
         NW    0.0000   0.5234   1.0122               -               0.9527        -
         NE    0.5000   0.0000        -          1.0000                    -   1.0000
      commutes: SW→SE 0.2383, SW→NW 0.2617, NE→SE 0.2383, NE→NW 0.2617
    a row of 9 blocks, offices in the middle: by blocks from the offices, against the next block
      times ×0.25, 22.4 s a block; with no spillovers each block out holds 1/1.0127 of the one before
                     d residents floor price     land
         estimates   1    1.0000      1.0000   1.0000
                     2    0.9801      0.9801   0.9228
                     3    0.9392      0.9392   0.7780
                     4    0.8744      0.8744   0.5845
             η = 0   1    1.0000      1.0000   1.0000
                     2    0.9875      0.9875   0.9509
                     3    0.9752      0.9752   0.9043
                     4    0.9630      0.9630   0.8599
      times ×1, 89.6 s a block; with no spillovers each block out holds 1/1.0516 of the one before
                     d residents floor price     land
         estimates   1    1.0000      1.0000   1.0000
                     2    0.9810      0.9810   0.9262
                     3    0.9045      0.9045   0.6693
                     4    0.7743      0.7743   0.3595
             η = 0   1    1.0000      1.0000   1.0000
                     2    0.9509      0.9509   0.8177
                     3    0.9043      0.9043   0.6687
                     4    0.8599      0.8599   0.5468
      times ×4, 358.2 s a block; with no spillovers each block out holds 1/1.2229 of the one before
                     d residents floor price     land
         estimates   1    1.0000      1.0000   1.0000
                     2    0.7300      0.7300   0.2839
                     3    0.5277      0.5277   0.0775
                     4    0.3794      0.3794   0.0207
             η = 0   1    1.0000      1.0000   1.0000
                     2    0.8177      0.8177   0.4472
                     3    0.6687      0.6687   0.2000
                     4    0.5468      0.5468   0.0894

On the starter city both flats blocks lie one block's walk from both office blocks, so the
commute cost does not tell the four pairs apart and the two homes, alike in floor, hold half the
workers each at one floor price, under every variant: residential spillovers have nothing to
act on. The north-west block, with 17,500 m² of offices and shops against the south-east's
15,000, holds 52.6% of the jobs, below its 53.8% of the floor, at a wage 1.35% higher and a
commercial floor price 3.6% lower. Its workers are spread thinner, which by α below one raises
the wage per worker and lowers output per square metre. Production spillovers move that only a
little: with λ at none the north-west holds 52.3% at a wage 1.22% higher. At four blocks the
starter city cannot show what the model is for.

On the row, with no residential spillovers, residents and the floor price fall by exp(ν τ / (1 +
(1 − β) ε)) a block, 1/1.0516 at walking times, exactly as sim-core's test of that closed form
holds. Land prices fall as the fourth power of floor prices, at 1 − µ = 0.25, so four blocks
out, where the floor price is 14% lower, land is 45% cheaper. With η at its estimate the
gradient answers to two things. At walking times and shorter, where ρ's decay of 0.7376 a
minute leaves a block's neighbours within reach, residential spillovers favour blocks with
homes on both sides: the gradient flattens near the offices and steepens at the row's end. At a
quarter of walking time residents at four blocks fall to 0.874 of the first, against 0.963 with
none, when the commute alone costs 1.27% a block. At four times walking time a block is six
minutes away, spillovers reach little beyond a block, and each block's amenity rises with its
own residents. That feedback divides the commute's pull by 1 + (1 − β) ε − ε η rather than by
1 + (1 − β) ε, 1.81 against 2.93, a factor of 1.61. The printed fall from the first block to the
second, 0.730 against 0.818, is a factor of 1.56 in logs, the rest being what neighbours still
reach. So at the engine's walking times over 120 m blocks, a minute and a half a block, where
the row ends shapes the gradient along with how far a block lies from work.
