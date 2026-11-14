---
name: city-engine kerb-split probe
description: An example that loads the starter city as founded, the starter city with home block (1, 1) cut north–south and the free city, each under the equal kerb split and under frontage, and sets the two side by side, each block's kerbs with their length, share, trip ends and vehicles a day, the day's person trips, walk share, vehicle trips, vehicle-km and busiest hour's mean drive between blocks, and the vehicles a day that move between links; the game runs on frontage and the probe applies neither.
type: report
location:
  - kind: file
    value: crates/game/examples/kerb-split-probe.rs
---

Run with `cargo run --release -p game --example kerb-split-probe`, read at commit 80176a1d,
the game at d688dc08. Each city is loaded twice through Game::load_map and set to one split by
Game::set_kerb_split, which lays the city again and settles it; the cut is Game::build through
block (1, 1)'s middle with no works time, framed until the works are empty. The kerb table reads
each end's kerbs, their lengths from the plan and their shares, Game::trip_ends and
Game::vehicles_a_day; the day is the sum over 24 hours of Game::travel's persons and walkers
and of the vehicle trip rates and vehicle-kilometres, and the mean drive is the deterrence's
time between every pair of blocks in the busiest hour. Vehicles moved is half the sum over
links of the absolute difference between the two splits, so a vehicle moved from one link to
another counts once. Its output:

    the gameplay default kerb-split is Equal; frontage is offered for a trial and applied to nothing
    starter city as founded, where the two splits coincide:
      block             kerb  length m  share equal  share frontage  trip ends a day equal  frontage  vehicles a day equal  frontage
      (1, 1) Whole         8     120.0       0.2500          0.2500                  278.3     278.3                2965.6    2965.6
                          58     120.0       0.2500          0.2500                  278.3     278.3                2456.0    2456.0
                          11     120.0       0.2500          0.2500                  278.3     278.3                2587.4    2587.4
                          41     120.0       0.2500          0.2500                  278.3     278.3                2973.6    2973.6
      (2, 1) Whole         7     120.0       0.2500          0.2500                  278.5     278.5                3304.2    3304.2
                          68     120.0       0.2500          0.2500                  278.5     278.5                2445.4    2445.4
                          12     120.0       0.2500          0.2500                  278.5     278.5                2680.2    2680.2
                          51     120.0       0.2500          0.2500                  278.5     278.5                2454.7    2454.7
      (3, 1) Whole         6     120.0       0.2500          0.2500                  278.3     278.3                2960.5    2960.5
                          78     120.0       0.2500          0.2500                  278.3     278.3                2916.8    2916.8
                          13     120.0       0.2500          0.2500                  278.3     278.3                2501.6    2501.6
                          61     120.0       0.2500          0.2500                  278.3     278.3                2467.1    2467.1
      (1, 2) Whole        18     120.0       0.2500          0.2500                  278.5     278.5                2576.8    2576.8
                          57     120.0       0.2500          0.2500                  278.5     278.5                2704.8    2704.8
                          21     120.0       0.2500          0.2500                  278.5     278.5                2587.2    2587.2
                          42     120.0       0.2500          0.2500                  278.5     278.5                3383.2    3383.2
      (2, 2) Whole        17     120.0       0.2500          0.2500                  838.7     838.7                2991.5    2991.5
                          67     120.0       0.2500          0.2500                  838.7     838.7                2991.5    2991.5
                          22     120.0       0.2500          0.2500                  838.7     838.7                3078.9    3078.9
                          52     120.0       0.2500          0.2500                  838.7     838.7                3006.2    3006.2
      (3, 2) Whole        16     120.0       0.2500          0.2500                  297.1     297.1                2501.2    2501.2
                          77     120.0       0.2500          0.2500                  297.1     297.1                3351.4    3351.4
                          23     120.0       0.2500          0.2500                  297.1     297.1                2546.3    2546.3
                          62     120.0       0.2500          0.2500                  297.1     297.1                2681.9    2681.9
      (1, 3) Whole        28     120.0       0.2500          0.2500                  278.3     278.3                2585.2    2585.2
                          56     120.0       0.2500          0.2500                  278.3     278.3                2668.3    2668.3
                          31     120.0       0.2500          0.2500                  278.3     278.3                3178.0    3178.0
                          43     120.0       0.2500          0.2500                  278.3     278.3                3069.6    3069.6
      (2, 3) Whole        27     120.0       0.2500          0.2500                  435.2     435.2                2834.4    2834.4
                          66     120.0       0.2500          0.2500                  435.2     435.2                2701.6    2701.6
                          32     120.0       0.2500          0.2500                  435.2     435.2                3581.2    3581.2
                          53     120.0       0.2500          0.2500                  435.2     435.2                2706.7    2706.7
      (3, 3) Whole        26     120.0       0.2500          0.2500                  278.3     278.3                2567.5    2567.5
                          76     120.0       0.2500          0.2500                  278.3     278.3                3067.8    3067.8
                          33     120.0       0.2500          0.2500                  278.3     278.3                3106.4    3106.4
                          63     120.0       0.2500          0.2500                  278.3     278.3                2635.6    2635.6
      the day, equal   : 46671 person trips, walk share 0.0984, 42122 vehicle trips, 155411.4 vehicle-km, busiest hour's mean drive block to block 36.92 s
      the day, frontage: 46671 person trips, walk share 0.0984, 42122 vehicle trips, 155411.4 vehicle-km, busiest hour's mean drive block to block 36.92 s
      vehicles a day moved between links 0.0, of them between kerbs 0.0; the links that move most:
        link   0  200.0 m: 2428.5 -> 2428.5 (+0.0)
        link   1  120.0 m: 2709.5 -> 2709.5 (+0.0)
        link   2  120.0 m: 3040.1 -> 3040.1 (+0.0)
        link   3  120.0 m: 2664.1 -> 2664.1 (+0.0)
        link   4  200.0 m: 2302.2 -> 2302.2 (+0.0)
    starter city with home block (1, 1) cut north-south:
      block             kerb  length m  share equal  share frontage  trip ends a day equal  frontage  vehicles a day equal  frontage
      (1, 1) West         81      60.0       0.2500          0.1667                  115.0      76.7                1773.0    1760.2
                          85     120.0       0.2500          0.3333                  115.0     153.3                 968.4     974.2
                          11      60.0       0.2500          0.1667                  115.0      76.7                1077.9    1046.9
                          41     120.0       0.2500          0.3333                  115.0     153.3                2965.9    2986.4
      (1, 1) East          8      60.0       0.2500          0.1667                  115.0      76.7                1838.9    1821.2
                          58     120.0       0.2500          0.3333                  115.0     153.3                1782.7    1798.9
                          82      60.0       0.2500          0.1667                  115.0      76.7                1095.9    1065.9
                          84     120.0       0.2500          0.3333                  115.0     153.3                 989.0    1002.6
      (2, 1) Whole         7     120.0       0.2500          0.2500                  278.5     278.5                2945.6    2951.1
                          68     120.0       0.2500          0.2500                  278.5     278.5                2196.0    2209.5
                          12     120.0       0.2500          0.2500                  278.5     278.5                2275.9    2277.6
                          51     120.0       0.2500          0.2500                  278.5     278.5                1974.4    1963.2
      (3, 1) Whole         6     120.0       0.2500          0.2500                  278.3     278.3                2759.7    2764.8
                          78     120.0       0.2500          0.2500                  278.3     278.3                2722.5    2728.0
                          13     120.0       0.2500          0.2500                  278.3     278.3                2367.8    2368.0
                          61     120.0       0.2500          0.2500                  278.3     278.3                2154.7    2158.0
      (1, 2) Whole        18      60.0       0.2000          0.1250                  222.8     139.3                1075.6    1031.0
                          83      60.0       0.2000          0.1250                  222.8     139.3                1070.8    1034.1
                          57     120.0       0.2000          0.2500                  222.8     278.5                2358.9    2391.2
                          21     120.0       0.2000          0.2500                  222.8     278.5                4259.8    4294.2
                          42     120.0       0.2000          0.2500                  222.8     278.5                4113.8    4148.7
      (2, 2) Whole        17     120.0       0.2500          0.2500                  838.6     838.6                2566.5    2561.7
                          67     120.0       0.2500          0.2500                  838.6     838.6                2699.5    2705.9
                          22     120.0       0.2500          0.2500                  838.6     838.6                3613.5    3614.9
                          52     120.0       0.2500          0.2500                  838.6     838.6                2845.5    2835.9
      (3, 2) Whole        16     120.0       0.2500          0.2500                  297.1     297.1                2373.4    2381.3
                          77     120.0       0.2500          0.2500                  297.1     297.1                3087.7    3095.8
                          23     120.0       0.2500          0.2500                  297.1     297.1                2711.6    2703.4
                          62     120.0       0.2500          0.2500                  297.1     297.1                2353.5    2364.3
      (1, 3) Whole        28     120.0       0.2500          0.2500                  278.3     278.3                4438.9    4426.3
                          56     120.0       0.2500          0.2500                  278.3     278.3                2737.1    2734.5
                          31     120.0       0.2500          0.2500                  278.3     278.3                3832.3    3838.3
                          43     120.0       0.2500          0.2500                  278.3     278.3                3223.9    3217.1
      (2, 3) Whole        27     120.0       0.2500          0.2500                  435.2     435.2                3273.2    3273.8
                          66     120.0       0.2500          0.2500                  435.2     435.2                2679.6    2676.5
                          32     120.0       0.2500          0.2500                  435.2     435.2                3911.2    3917.5
                          53     120.0       0.2500          0.2500                  435.2     435.2                2685.0    2685.5
      (3, 3) Whole        26     120.0       0.2500          0.2500                  278.3     278.3                2672.3    2667.7
                          76     120.0       0.2500          0.2500                  278.3     278.3                2950.7    2965.6
                          33     120.0       0.2500          0.2500                  278.3     278.3                3306.0    3308.9
                          63     120.0       0.2500          0.2500                  278.3     278.3                2612.3    2618.2
      the day, equal   : 46579 person trips, walk share 0.0982, 42051 vehicle trips, 155336.4 vehicle-km, busiest hour's mean drive block to block 36.75 s
      the day, frontage: 46579 person trips, walk share 0.0981, 42053 vehicle trips, 155348.4 vehicle-km, busiest hour's mean drive block to block 36.75 s
      vehicles a day moved between links 304.8, of them between kerbs 250.2; the links that move most:
        link  18   60.0 m, a kerb: 1075.6 -> 1031.0 (-44.6)
        link  83   60.0 m, a kerb: 1070.8 -> 1034.1 (-36.7)
        link  42  120.0 m, a kerb: 4113.8 -> 4148.7 (+34.9)
        link  21  120.0 m, a kerb: 4259.8 -> 4294.2 (+34.4)
        link  57  120.0 m, a kerb: 2358.9 -> 2391.2 (+32.4)
    free city:
      block             kerb  length m  share equal  share frontage  trip ends a day equal  frontage  vehicles a day equal  frontage
      (1, 0) Whole        21     222.5       0.2500          0.2526                  282.1     285.1                4044.6    4036.4
                          41     197.3       0.2500          0.2240                  282.1     252.8                 965.1     953.9
                          10     301.8       0.2500          0.3427                  282.1     386.7                1528.4    1566.6
                          31     159.2       0.2500          0.1807                  282.1     203.9                3253.7    3205.6
      (2, 0) Whole        19     100.1       0.2500          0.1204                  282.1     135.8                3244.9    3146.1
                          45     335.0       0.2500          0.4027                  282.1     454.5                2272.3    2309.5
                          25      60.3       0.2500          0.0725                  282.1      81.8                4548.4    4402.2
                          12     336.4       0.2500          0.4044                  282.1     456.4                2354.6    2423.5
      (3, 0) Whole        20     228.0       0.2000          0.2167                  674.6     730.9                4303.7    4291.2
                          13     336.4       0.2000          0.3197                  674.6    1078.2                2919.2    3108.2
                          24     125.7       0.2000          0.1195                  674.6     402.9                4582.7    4454.9
                          37     197.3       0.2000          0.1875                  674.6     632.5                1627.3    1586.2
                          38     164.8       0.2000          0.1566                  674.6     528.3                2359.7    2247.6
      (4, 0) Whole        47     301.8       0.2500          0.3075                  282.3     347.1                1460.3    1522.8
                          40     164.8       0.2500          0.1679                  282.3     189.6                1652.0    1625.1
                          23     366.7       0.2500          0.3736                  282.3     421.8                3159.3    3221.4
                          32     148.3       0.2500          0.1511                  282.3     170.6                2650.0    2616.9
      the day, equal   : 30805 person trips, walk share 0.0827, 28560 vehicle trips, 113203.4 vehicle-km, busiest hour's mean drive block to block 43.41 s
      the day, frontage: 30805 person trips, walk share 0.0822, 28573 vehicle trips, 113313.6 vehicle-km, busiest hour's mean drive block to block 43.41 s
      vehicles a day moved between links 648.2, of them between kerbs 561.8; the links that move most:
        link  13  336.4 m, a kerb: 2919.2 -> 3108.2 (+189.0)
        link  25   60.3 m, a kerb: 4548.4 -> 4402.2 (-146.1)
        link  24  125.7 m, a kerb: 4582.7 -> 4454.9 (-127.8)
        link  38  164.8 m, a kerb: 2359.7 -> 2247.6 (-112.1)
        link  19  100.1 m, a kerb: 3244.9 -> 3146.1 (-98.8)

At 9257b845 the gameplay default is frontage, so each city is loaded under frontage and set to
equal for the comparison, the reverse of before; the header line reads "the gameplay default
kerb-split is Frontage; each city is laid under both splits and the probe applies neither",
and of the figures only two rows of the free city's kerb table move, kerbs 25 and 12 reading
0.2 to 0.3 vehicles a day fewer under both splits, the equilibrium's start differing with the
order the splits are laid. The vehicles moved, the days and the links that move most stand.
