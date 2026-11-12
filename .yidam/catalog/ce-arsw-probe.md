---
name: city-engine arsw probe
description: An example that sets Ahlfeldt, Redding, Sturm and Wolf's quantitative city on the starter city's blocks, four and then nine, and on a hypothetical row of nine, and prints where workers live and work and floor and land prices as ratios, under the Berlin estimates and with the spillovers set to none.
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

Run at ec1c8c82, where the starter city has nine blocks and the probe reads them through
game::block_values, the viewer's prices: each price is against the mean over the blocks that have
one, and a block's land rent is the share 1 − µ of what its floor earns over its land. The row
printed as before. On the city, under the estimates:

    the starter city's blocks under game::block_values, by column and row: dwellings and commercial m²
      (1, 1) 221 240
      (2, 1) 221 240
      (3, 1) 221 240
      (1, 2) 221 240
      (2, 2) 710 20000
      (2, 2) 820 2500
      (3, 2) 710 10000
      (1, 3) 221 240
      (2, 3) 710 10000
      (2, 3) 221 120
      (3, 3) 221 240
    estimates: each against the mean over the blocks that have one
      block   residents  workers  floor price  commercial price  land rent
      (1, 1)    0.1502   0.0000       0.9617                 -     0.6771
      (2, 1)    0.1582   0.0000       1.0130                 -     0.7133
      (3, 1)    0.1434   0.0000       0.9155                 -     0.6446
      (1, 2)    0.1588   0.0000       1.0167                 -     0.7158
      (2, 2)    0.0000   0.4645            -            0.8750     2.1641
      (3, 2)    0.0000   0.2660            -            1.0569     1.1618
      (1, 3)    0.1512   0.0000       0.9652                 -     0.6796
      (2, 3)    0.0954   0.2695       1.2180            1.0681     1.6030
      (3, 3)    0.1428   0.0000       0.9100                 -     0.6407

The middle block's offices and shops hold 46% of the jobs on 53% of the commercial floor, at a
commercial price an eighth below the mean, spread thinner as the north-west block was on four
blocks; their land earns 2.16 times the mean, the most of any block, on the most floor. The block
north of it, offices with 120 flats beside them, earns 1.60. Its homes take the highest floor
price, 1.22 times the mean, with 9.5% of residents on half a flats block's floor: it lies no
walk from its own offices and one block from the middle. The six flats blocks earn 0.64 to 0.72.
The south and west blocks beside the middle one take floor prices of 1.01 and 1.02, the corners
0.91 to 0.97. With λ at none the commercial prices spread a little more, the middle block's 0.846.
With η at none the corners' floor prices rise toward the edge blocks', the north-east to 0.974
from 0.910, as residential spillovers favour blocks with homes on more sides, and the mixed
block's to 1.264. On nine blocks the commute separates the homes, as on four it could not.

At 7f376cec the probe prints the times between the blocks: by the busiest hour's drive, 26 to
34 s between neighbours, "77 (358)" between opposite corners against the walk in brackets, the
walk 89.6 s a block. At the estimates the middle block's land earns 2.1075 times the mean, the
block east of it 1.1953, the mixed block 1.6324 and the six flats blocks 0.6638 to 0.6986; the
flats' floor prices run 0.9415 to 0.9909 and the mixed block's 1.2346. Shorter times flatten
the flats' prices. Its output is evidence about the engine, never about cities.


Read again at 9ab98070, which leaves a block's own density out of the quantitative city's
spillover sums (gameplay default arsw-own-block-spillover, out). Its output:

    ε 7.7143, ν 0.0987/min, λ 0.0657, δ 0.3594/min, η 0.1444, ρ 0.7376/min; α 0.8, β 0.75, µ 0.75
    a block's walk is 120 m at 1.34 m/s, 89.6 s
    the blocks are apart by the drive at the busiest hour and the walk, 1 of trips driving, a block 0 s from itself; s from each block, by column and row, to each
          0 (  0)    34 ( 90)    47 (179)    34 ( 90)    27 (179)    54 (269)    47 (179)    55 (269)    77 (358)  walking in brackets
         34 ( 90)     0 (  0)    34 ( 90)    26 (179)    34 ( 90)    27 (179)    54 (269)    47 (179)    54 (269)  walking in brackets
         47 (179)    34 ( 90)     0 (  0)    55 (269)    27 (179)    34 ( 90)    77 (358)    54 (269)    47 (179)  walking in brackets
         34 ( 90)    27 (179)    54 (269)     0 (  0)    34 ( 90)    47 (179)    34 ( 90)    26 (179)    54 (269)  walking in brackets
         27 (179)    34 ( 90)    27 (179)    34 ( 90)     0 (  0)    34 ( 90)    27 (179)    34 ( 90)    27 (179)  walking in brackets
         55 (269)    26 (179)    34 ( 90)    47 (179)    34 ( 90)     0 (  0)    54 (269)    27 (179)    34 ( 90)  walking in brackets
         47 (179)    54 (269)    77 (358)    34 ( 90)    27 (179)    55 (269)     0 (  0)    34 ( 90)    47 (179)  walking in brackets
         54 (269)    47 (179)    54 (269)    27 (179)    34 ( 90)    26 (179)    34 ( 90)     0 (  0)    34 ( 90)  walking in brackets
         77 (358)    55 (269)    47 (179)    54 (269)    27 (179)    34 ( 90)    47 (179)    34 ( 90)     0 (  0)  walking in brackets
    the starter city's blocks under game::block_values, by column and row: dwellings and commercial m²
      (1, 1) 221 240
      (2, 1) 221 240
      (3, 1) 221 240
      (1, 2) 221 240
      (2, 2) 710 20000
      (2, 2) 820 2500
      (3, 2) 710 10000
      (1, 3) 221 240
      (2, 3) 710 10000
      (2, 3) 221 120
      (3, 3) 221 240
    estimates: each against the mean over the blocks that have one
      block   residents  workers  floor price  commercial price  land rent
      (1, 1)    0.1489   0.0000       0.9474                 -     0.6701
      (2, 1)    0.1538   0.0000       0.9786                 -     0.6921
      (3, 1)    0.1467   0.0000       0.9335                 -     0.6603
      (1, 2)    0.1555   0.0000       0.9894                 -     0.6998
      (2, 2)    0.0000   0.4383            -            0.8049     2.0344
      (3, 2)    0.0000   0.2806            -            1.0967     1.2319
      (1, 3)    0.1485   0.0000       0.9448                 -     0.6683
      (2, 3)    0.1003   0.2811       1.2757            1.0984     1.6849
      (3, 3)    0.1463   0.0000       0.9305                 -     0.6582
    λ = 0: each against the mean over the blocks that have one
      block   residents  workers  floor price  commercial price  land rent
      (1, 1)    0.1489   0.0000       0.9476                 -     0.6702
      (2, 1)    0.1538   0.0000       0.9785                 -     0.6921
      (3, 1)    0.1467   0.0000       0.9336                 -     0.6603
      (1, 2)    0.1555   0.0000       0.9894                 -     0.6998
      (2, 2)    0.0000   0.4514            -            0.8406     2.1010
      (3, 2)    0.0000   0.2741            -            1.0789     1.1986
      (1, 3)    0.1485   0.0000       0.9449                 -     0.6683
      (2, 3)    0.1003   0.2746       1.2754            1.0805     1.6514
      (3, 3)    0.1463   0.0000       0.9305                 -     0.6582
    η = 0: each against the mean over the blocks that have one
      block   residents  workers  floor price  commercial price  land rent
      (1, 1)    0.1501   0.0000       0.9588                 -     0.6756
      (2, 1)    0.1507   0.0000       0.9623                 -     0.6781
      (3, 1)    0.1506   0.0000       0.9619                 -     0.6778
      (1, 2)    0.1507   0.0000       0.9623                 -     0.6781
      (2, 2)    0.0000   0.4383            -            0.8050     2.0345
      (3, 2)    0.0000   0.2806            -            1.0967     1.2319
      (1, 3)    0.1506   0.0000       0.9617                 -     0.6777
      (2, 3)    0.0962   0.2811       1.2283            1.0983     1.6664
      (3, 3)    0.1511   0.0000       0.9648                 -     0.6798
    λ = η = 0: each against the mean over the blocks that have one
      block   residents  workers  floor price  commercial price  land rent
      (1, 1)    0.1501   0.0000       0.9590                 -     0.6757
      (2, 1)    0.1507   0.0000       0.9622                 -     0.6781
      (3, 1)    0.1506   0.0000       0.9619                 -     0.6778
      (1, 2)    0.1507   0.0000       0.9623                 -     0.6781
      (2, 2)    0.0000   0.4514            -            0.8406     2.1012
      (3, 2)    0.0000   0.2741            -            1.0789     1.1986
      (1, 3)    0.1506   0.0000       0.9618                 -     0.6778
      (2, 3)    0.0962   0.2745       1.2280            1.0804     1.6329
      (3, 3)    0.1511   0.0000       0.9648                 -     0.6798
    a row of 9 blocks, offices in the middle, each block's own density in its spillovers: by blocks from the offices, against the next block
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

The starter city's figures move and the row's do not, since the row counts its one block of
offices' own density. The middle block's land now earns 2.0344 times the mean against 2.1075,
the mixed block's 1.6849 against 1.6324, and its floor 1.2757 times the others' against 1.2346;
the offices' share of workers falls to 0.4383 and the others' rise to 0.2806 and 0.2811.

Read again at c7decf31, which re-pins urban-land-markets at adfc721: a round of development is a
year, a paying block grows by its price over break-even raised to 0.042, the workers grow 0.97% a
round, and a commute within a block takes 54.96 s (gameplay defaults development-round-years,
floor-supply-years and regional-growth). Its output:

    ε 7.7143, ν 0.0987/min, λ 0.0657, δ 0.3594/min, η 0.1444, ρ 0.7376/min; α 0.8, β 0.75, µ 0.75
    a block's walk is 120 m at 1.34 m/s, 89.6 s
    the blocks are apart by the drive at the busiest hour and the walk, 1 of trips driving, a block 54.96 s from itself; s from each block, by column and row, to each
         55 ( 55)    34 ( 90)    47 (179)    34 ( 90)    27 (179)    54 (269)    47 (179)    55 (269)    77 (358)  walking in brackets
         34 ( 90)    55 ( 55)    34 ( 90)    26 (179)    34 ( 90)    27 (179)    54 (269)    47 (179)    54 (269)  walking in brackets
         47 (179)    34 ( 90)    55 ( 55)    55 (269)    27 (179)    34 ( 90)    77 (358)    54 (269)    47 (179)  walking in brackets
         34 ( 90)    27 (179)    54 (269)    55 ( 55)    34 ( 90)    47 (179)    34 ( 90)    26 (179)    54 (269)  walking in brackets
         27 (179)    34 ( 90)    27 (179)    34 ( 90)    55 ( 55)    34 ( 90)    27 (179)    34 ( 90)    27 (179)  walking in brackets
         55 (269)    26 (179)    34 ( 90)    47 (179)    34 ( 90)    55 ( 55)    54 (269)    27 (179)    34 ( 90)  walking in brackets
         47 (179)    54 (269)    77 (358)    34 ( 90)    27 (179)    55 (269)    55 ( 55)    34 ( 90)    47 (179)  walking in brackets
         54 (269)    47 (179)    54 (269)    27 (179)    34 ( 90)    26 (179)    34 ( 90)    55 ( 55)    34 ( 90)  walking in brackets
         77 (358)    55 (269)    47 (179)    54 (269)    27 (179)    34 ( 90)    47 (179)    34 ( 90)    55 ( 55)  walking in brackets
    the starter city's blocks under game::block_values, by column and row: dwellings and commercial m²
      (1, 1) 221 240
      (2, 1) 221 240
      (3, 1) 221 240
      (1, 2) 221 240
      (2, 2) 710 20000
      (2, 2) 820 2500
      (3, 2) 710 10000
      (1, 3) 221 240
      (2, 3) 710 10000
      (2, 3) 221 120
      (3, 3) 221 240
    estimates: each against the mean over the blocks that have one
      block   residents  workers  floor price  commercial price  land rent
      (1, 1)    0.1490   0.0000       0.9489                 -     0.6707
      (2, 1)    0.1540   0.0000       0.9801                 -     0.6927
      (3, 1)    0.1468   0.0000       0.9349                 -     0.6608
      (1, 2)    0.1557   0.0000       0.9908                 -     0.7004
      (2, 2)    0.0000   0.4387            -            0.8057     2.0357
      (3, 2)    0.0000   0.2809            -            1.0977     1.2328
      (1, 3)    0.1486   0.0000       0.9462                 -     0.6688
      (2, 3)    0.0995   0.2804       1.2673            1.0966     1.6794
      (3, 3)    0.1464   0.0000       0.9318                 -     0.6587
    λ = 0: each against the mean over the blocks that have one
      block   residents  workers  floor price  commercial price  land rent
      (1, 1)    0.1490   0.0000       0.9490                 -     0.6708
      (2, 1)    0.1540   0.0000       0.9800                 -     0.6927
      (3, 1)    0.1468   0.0000       0.9350                 -     0.6609
      (1, 2)    0.1557   0.0000       0.9908                 -     0.7003
      (2, 2)    0.0000   0.4518            -            0.8414     2.1026
      (3, 2)    0.0000   0.2743            -            1.0801     1.1995
      (1, 3)    0.1486   0.0000       0.9462                 -     0.6688
      (2, 3)    0.0995   0.2739       1.2672            1.0785     1.6457
      (3, 3)    0.1464   0.0000       0.9318                 -     0.6586
    η = 0: each against the mean over the blocks that have one
      block   residents  workers  floor price  commercial price  land rent
      (1, 1)    0.1502   0.0000       0.9602                 -     0.6762
      (2, 1)    0.1508   0.0000       0.9637                 -     0.6786
      (3, 1)    0.1507   0.0000       0.9633                 -     0.6784
      (1, 2)    0.1508   0.0000       0.9638                 -     0.6787
      (2, 2)    0.0000   0.4387            -            0.8057     2.0358
      (3, 2)    0.0000   0.2808            -            1.0977     1.2327
      (1, 3)    0.1507   0.0000       0.9632                 -     0.6783
      (2, 3)    0.0954   0.2804       1.2197            1.0966     1.6609
      (3, 3)    0.1512   0.0000       0.9662                 -     0.6804
    λ = η = 0: each against the mean over the blocks that have one
      block   residents  workers  floor price  commercial price  land rent
      (1, 1)    0.1502   0.0000       0.9603                 -     0.6763
      (2, 1)    0.1508   0.0000       0.9636                 -     0.6786
      (3, 1)    0.1507   0.0000       0.9633                 -     0.6784
      (1, 2)    0.1508   0.0000       0.9637                 -     0.6786
      (2, 2)    0.0000   0.4518            -            0.8415     2.1027
      (3, 2)    0.0000   0.2743            -            1.0800     1.1995
      (1, 3)    0.1507   0.0000       0.9632                 -     0.6783
      (2, 3)    0.0954   0.2739       1.2196            1.0785     1.6272
      (3, 3)    0.1512   0.0000       0.9662                 -     0.6804
    a row of 9 blocks, offices in the middle, each block's own density in its spillovers: by blocks from the offices, against the next block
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

A block is now 54.96 s from itself, the pack's own-block time of 0.916 min, where it was 0 s, and
the prices that move are those the commute within a block reaches.
