---
name: city-engine merge probe
description: An example that counts the starter city's pairs of lanes from different links into one exit lane with the rule between them, then runs the city twenty minutes from hour 17 under each heavy driver and prints the readings of a leader come onto the lane after from another approach, the entries onto one lane from two links within 5 s, the gaps under the jam distance by where the leader was, and each step's hardest asked braking with the term that asked it, beside the hardest any vehicle applied.
type: report
location:
  - kind: file
    value: crates/game/examples/merge-probe.rs
---

Run with `cargo run --release -p game --example merge-probe -- [minutes]`, read at commit
373d2b60. Part 1 walks the starter city's graph for every pair of lanes from different links
whose routes enter one exit lane, and names the control and the rule between them: a signal
whose phases never show them green together, a yield, or none. Part 2 steps micro under the
heavy driver probe's six drivers and the all-car fleet, from hour 17 with the game's heavy share
of trip ends and its walkers, and each step reads MicroSim::across_leaders, the vehicles whose
leader came onto the lane after from another approach and is read at that lane's start, keeping
those within 3 m of their line by the pair's movements and rule with the gap, the ask and the
applied; counts a merge as an entry onto a lane within 5 s of the last entry onto it from
another link, with the post-encroachment time and whether the first's rear still hung over the
start; tallies every gap under the jam distance by where the leader was; and keeps
MicroSim::hardest_asked, each step's hardest asked braking with the term that asked it, the
vehicle, its speed, the measure read, its distance to its lane's end and the state of its line,
to count the steps over 8 and over 100 m/s² by term, at a stand, and the longest spell one
vehicle held them. Its output at 20 minutes:

    merge probe — the starter city from hour 17 for 20 minutes under each heavy driver; a vehicle is at its line within 3 m of its lane's end

    1. the starter city's streets: pairs of lanes from different links into one exit lane
    control    movements          rule between them     pairs
    signal     through + left     never green together     64
    signal     through + right    never green together     64
    pairs with no rule between them: 0

    2. across-approach leaders: a vehicle whose leader came onto the lane after from another approach, read at that lane's start; and 3. merges: an entry onto a lane within 5 s of the last entry onto it from another link
    driver                                       readings at line standng  gap min asked max    >8  >100 appl max  stood s  merges u.rear  pet min    brake applied
    cars only                                       50950   24540    4139    2.983   1.870e0     0     0    1.870    208.0       6      0     2.50  1.915e1   19.15
    A game: car set, 12 m, v0 x 0.667               49169   23704    4007    2.982   2.386e0     0     0    2.386    201.2       0      0      inf  1.577e1   15.77
    B errata freeway column, 12 m                   55896   27448    4816    1.290   2.203e0     0     0    1.512    241.6       4      0     1.80  1.623e1   16.23
    C simulator rule: T x 1.1, a x 0.8, 10 m        48229   22925    3456    3.286   1.712e0     0     0    1.712    174.0       1      0     4.50  1.151e2  115.10
    D car set with T 2 s, 12 m                      48558   24033    4030    2.982   1.856e0     0     0    1.856    203.4       1      0     3.70  1.818e1   18.18
    E semitrailer: column, 19.8 m, a 0.57           55247   28185    5305    2.982   1.868e0     0     0    1.868    266.2       1      0     4.50  1.825e4   15.43
    F game's driving, 19.8 m                        49704   23207    3493    3.379   1.662e0     0     0    1.662    175.5       1      0     3.65  1.817e1   18.17
       readings: all across-approach leaders read; at line: those within 3 m of the line, which the rest of the columns read; stood: time standing with such a leader; u.rear: merges under the first's rear; brake: the run's hardest braking asked anywhere; applied: the hardest any vehicle applied over a step

    gaps under s0 over the run, and the hardest braking any asked, by where its leader was
    driver                                        gaps<s0  >100  asked max    gap m  leader
    cars only                                     1104359     0    2.222e0   2.4035  same lane
    A game: car set, 12 m, v0 x 0.667              960269     0    2.803e0   2.3102  same lane
    B errata freeway column, 12 m                 1349823     0    2.938e0   1.1453  same lane
    C simulator rule: T x 1.1, a x 0.8, 10 m      1024061     0    2.222e0   2.4035  same lane
    D car set with T 2 s, 12 m                     825867     0    2.894e0   2.4294  same lane
    E semitrailer: column, 19.8 m, a 0.57         1387840     0    3.174e0   1.2470  same lane
    F game's driving, 19.8 m                       992988     0    2.266e0   2.3627  same lane

    the run's hardest asked braking, by the term that asked it; steps >8: steps whose hardest was over 8 m/s², and at a stand
    driver                                        asked max   measure    v m/s   to end  steps>8 standing  veh>8 heavy spell s  asked by, vehicle, lines at the >8 steps
    cars only                                       1.915e1    2.2080    1.612    2.208       11        0      9     0    0.10  Line, a car, at green 3, red 8
    A game: car set, 12 m, v0 x 0.667               1.577e1   49.2233   18.131   49.223       15        0      9     1    0.30  GivingWay, a car, at green 10, red 5
    B errata freeway column, 12 m                   1.623e1    2.2859    1.518    2.286        5        0      4     1    0.10  Line, a car, at green 3, red 2
    C simulator rule: T x 1.1, a x 0.8, 10 m        1.151e2    5.3082   16.093   10.308     1036     1016     11     0   29.10  Leader, a car, at green 16, red 1020
    D car set with T 2 s, 12 m                      1.818e1    2.2565    1.613    2.256       16        0      9     1    0.30  Line, a car, at green 11, red 5
    E semitrailer: column, 19.8 m, a 0.57           1.825e4    0.0438    0.042    0.044     1258     1251      5     1   62.55  Line, a car, at green 5, red 1253
    F game's driving, 19.8 m                        1.817e1    2.2566    1.612    2.257       14        0      8     0    0.25  Line, a car, at green 6, red 8

    cars only: each step's hardest asked braking
    asked by              steps standing asked med asked max >b_safe    >8  >100 measure min  v at >8  veh>8   heavy  spell s  at >8
    GivingWay               711        0     1.866   5.494e0       9     0     0     12.5185     -inf      0       0    0.00  
    HangingRear               5        0     2.266   2.440e0       0     0     0    106.4348     -inf      0       0    0.00  
    LaneChange              933       38     4.000   4.000e0       0     0     0      2.0889     -inf      0       0    0.00  
    Leader                11687        0     1.990   6.548e0       7     0     0      2.4035     -inf      0       0    0.00  
    Line                   9629     4937     1.888   1.915e1    1366     8     0      2.0685    1.904      6       0    0.10  red 8
    LineBehindLeader        164        0     2.733   1.324e1      20     1     0     18.0364   17.407      1       0    0.05  green 1
    Walkers                 751      638     2.051   1.015e1      14     2     0      2.0643    1.612      2       0    0.05  green 2
      the run's hardest: 1.915e1 m/s² at t 579.05 s, asked by Line reading 2.2080 m, at 1.612 m/s, 2.208 m from its lane's end, a car, line red
    A game: car set, 12 m, v0 x 0.667: each step's hardest asked braking
    asked by              steps standing asked med asked max >b_safe    >8  >100 measure min  v at >8  veh>8   heavy  spell s  at >8
    Across                    5        0     2.386   2.662e0       0     0     0     78.3334     -inf      0       0    0.00  
    GivingWay               971        0     1.859   1.577e1      23     6     0      8.1598   18.131      1       0    0.30  green 6
    HangingRear              13        0     1.955   2.321e0       0     0     0    112.7926     -inf      0       0    0.00  
    LaneChange             1147       29     4.000   4.000e0       0     0     0      2.0889     -inf      0       0    0.00  
    Leader                12600        0     1.972   4.935e0       5     0     0      2.4035     -inf      0       0    0.00  
    Line                   8722     3636     1.870   1.423e1      86     5     0      2.1040   19.990      5       0    0.05  red 5
    LineBehindLeader        127        0     2.638   8.968e0      15     2     0     14.0765   14.952      1       0    0.10  green 2
    Walkers                 295      190     1.932   1.137e1       8     2     0      2.1004    1.606      2       1    0.05  green 2
      the run's hardest: 1.577e1 m/s² at t 248.10 s, asked by GivingWay reading 49.2233 m, at 18.131 m/s, 49.223 m from its lane's end, a car, line green
    B errata freeway column, 12 m: each step's hardest asked braking
    asked by              steps standing asked med asked max >b_safe    >8  >100 measure min  v at >8  veh>8   heavy  spell s  at >8
    Across                   18        0     3.581   6.664e0       7     0     0     47.4522     -inf      0       0    0.00  
    GivingWay              1094        2     1.861   1.515e1       5     2     0      1.5686    2.755      1       1    0.10  green 2
    HangingRear              12        0     2.263   3.082e0       0     0     0    103.7403     -inf      0       0    0.00  
    LaneChange              807       65     4.000   4.000e0       0     0     0      1.0046     -inf      0       0    0.00  
    Leader                14580      478     1.967   6.300e0      13     0     0      1.3013     -inf      0       0    0.00  
    Line                   7079     1624     1.868   1.623e1      92     2     0      2.1946    1.714      2       0    0.05  red 2
    LineBehindLeader        164        0     2.552   5.513e0      10     0     0      7.7505     -inf      0       0    0.00  
    Walkers                 126        8     1.869   1.085e1       8     1     0      2.2447    1.524      1       0    0.05  green 1
      the run's hardest: 1.623e1 m/s² at t 579.05 s, asked by Line reading 2.2859 m, at 1.518 m/s, 2.286 m from its lane's end, a car, line red
    C simulator rule: T x 1.1, a x 0.8, 10 m: each step's hardest asked braking
    asked by              steps standing asked med asked max >b_safe    >8  >100 measure min  v at >8  veh>8   heavy  spell s  at >8
    Across                    8        0     2.556   3.088e0       0     0     0     88.6580     -inf      0       0    0.00  
    GivingWay               960       64     1.866   2.714e1      85    12     0      1.6422   18.314      3       0    0.35  green 12
    HangingRear               6        0     2.000   2.115e0       0     0     0    112.7926     -inf      0       0    0.00  
    LaneChange              745       23     4.000   4.000e0       0     0     0      2.0361     -inf      0       0    0.00  
    Leader                12382        0     1.973   1.151e2       3     1     1      2.4035   16.093      1       0    0.05  red 1
    Line                   8908     3905     1.870   1.402e1    2391  1019     0      1.6422    1.714      4       0   29.10  red 1019
    LineBehindLeader        176        0     2.367   4.541e0       3     0     0     17.1735     -inf      0       0    0.00  
    Walkers                 695      597     2.239   1.138e1      15     4     0      2.0169    1.626      4       0    0.05  green 4
      the run's hardest: 1.151e2 m/s² at t 984.05 s, asked by Leader reading 5.3082 m, at 16.093 m/s, 10.308 m from its lane's end, a car, line red
    D car set with T 2 s, 12 m: each step's hardest asked braking
    asked by              steps standing asked med asked max >b_safe    >8  >100 measure min  v at >8  veh>8   heavy  spell s  at >8
    Across                    1        0     2.052   2.052e0       0     0     0     85.7510     -inf      0       0    0.00  
    GivingWay               909        0     1.865   1.733e1      44     8     0      8.1702   18.159      2       0    0.30  green 8
    HangingRear               6        0     2.436   2.827e0       0     0     0    104.7478     -inf      0       0    0.00  
    LaneChange             1033       24     4.000   4.000e0       0     0     0      2.0910     -inf      0       0    0.00  
    Leader                12874        2     1.951   5.662e0      13     0     0      2.4035     -inf      0       0    0.00  
    Line                   8571     3079     1.869   1.818e1      90     4     0      2.1649    1.714      3       0    0.10  red 4
    LineBehindLeader        111        0     2.780   8.392e0      17     2     0     14.1695   14.804      2       1    0.05  green 1, red 1
    Walkers                 375      279     1.932   1.053e1      20     2     0      2.1004    1.606      2       0    0.05  green 2
      the run's hardest: 1.818e1 m/s² at t 1074.05 s, asked by Line reading 2.2565 m, at 1.613 m/s, 2.256 m from its lane's end, a car, line red
    E semitrailer: column, 19.8 m, a 0.57: each step's hardest asked braking
    asked by              steps standing asked med asked max >b_safe    >8  >100 measure min  v at >8  veh>8   heavy  spell s  at >8
    Across                    7        0     1.869   1.870e0       0     0     0     19.7609     -inf      0       0    0.00  
    GivingWay               852        0     1.865   1.543e1      13     4     0      2.7205    9.963      1       1    0.20  green 4
    HangingRear               5        1     2.030   2.199e0       0     0     0      2.3757     -inf      0       0    0.00  
    LaneChange              974       43     4.000   4.000e0       0     0     0      1.0605     -inf      0       0    0.00  
    Leader                14034        3     1.954   5.334e0      12     0     0      1.2713     -inf      0       0    0.00  
    Line                   7636     1908     1.868   1.825e4    1349  1253  1251      0.0438    1.714      3       0   62.55  red 1253
    LineBehindLeader         67        0     2.606   4.463e0       3     0     0     11.9398     -inf      0       0    0.00  
    Walkers                 305      133     1.932   9.665e0      14     1     0      1.4438    1.606      1       0    0.05  green 1
      the run's hardest: 1.825e4 m/s² at t 986.50 s, asked by Line reading 0.0438 m, at 0.042 m/s, 0.044 m from its lane's end, a car, line red
    F game's driving, 19.8 m: each step's hardest asked braking
    asked by              steps standing asked med asked max >b_safe    >8  >100 measure min  v at >8  veh>8   heavy  spell s  at >8
    GivingWay               968        0     1.860   1.332e1      15     5     0      8.1598   17.971      1       0    0.25  green 5
    HangingRear              19        0     2.024   2.641e0       0     0     0    106.5105     -inf      0       0    0.00  
    LaneChange              795       56     3.691   4.000e0       0     0     0      2.0861     -inf      0       0    0.00  
    Leader                12387        1     1.980   5.189e0       6     0     0      2.3864     -inf      0       0    0.00  
    Line                   9247     4494     1.888   1.817e1      76     8     0      2.1650    2.074      6       0    0.10  red 8
    LineBehindLeader        138        0     2.600   4.080e0       2     0     0     14.0600     -inf      0       0    0.00  
    Walkers                 326      215     1.932   9.665e0       3     1     0      2.1005    1.606      1       0    0.05  green 1
      the run's hardest: 1.817e1 m/s² at t 1074.05 s, asked by Line reading 2.2566 m, at 1.612 m/s, 2.257 m from its lane's end, a car, line red

    A game: car set, 12 m, v0 x 0.667: readings at the line
    control    movements              rule          readings standing  gap min asked med asked max >b_safe    >8  >100 appl max
    signal     left after right       gives way         1719      171    3.270    -3.771  8.888e-1       0     0     0    0.889
    signal     left after through     none               869      120   41.939    -3.810  6.301e-1       0     0     0    0.630
    signal     right after left       given way to      8643     1369   10.229    -3.803   1.341e0       0     0     0    1.341
    signal     right after right      none                13        0  109.487    -3.807  -3.798e0       0     0     0   -1.892
    signal     right after through    none              1343      204   24.353    -3.798  7.141e-1       0     0     0    0.714
    signal     through after left     none              5160      824   56.232    -3.805  9.704e-1       0     0     0    0.970
    signal     through after right    none              5704     1313    2.982    -3.802   1.205e0       0     0     0    1.205
    signal     through after through  none               253        6    9.283    -3.511   2.386e0       0     0     0    2.386
      23704 readings, 4007 standing; gap median 106.431 min 2.982; asked median -3.802 p90 -3.522 p99 0.318 max 2.386e0; applied median -1.897 p90 -1.883 p99 0.547 max 2.386, over b_safe 0, over 8 0
      hardest asked: 2.386e0 m/s² at t 295.55 s, signal through after through (none), 2.720 m from its line, gap 79.5158 m, moving, applied 2.386
    A game: car set, 12 m, v0 x 0.667: all readings (4228 more with the leader further on, not counted)
    control    movements              rule          readings standing  gap min asked med asked max >b_safe    >8  >100 appl max
    signal     left after right       gives way         6616      176    3.270    -2.139  8.888e-1       0     0     0    0.889
    signal     left after through     none              1268      124   41.939    -3.807  6.301e-1       0     0     0    0.630
    signal     right after left       given way to     20320     1371   10.229    -3.293   1.341e0       0     0     0    3.864
    signal     right after right      none                26        0  109.487    -3.798  4.532e-3       0     0     0    0.005
    signal     right after through    none              2188      206   24.353    -3.765  7.141e-1       0     0     0    0.714
    signal     through after left     none              7291      827   56.232    -3.799  9.704e-1       0     0     0    0.970
    signal     through after right    none              8880     1313    2.982    -3.787   1.491e0       0     0     0    3.878
    signal     through after through  none              2580        6    7.510    -1.842   2.662e0       0     0     0    2.662
      49169 readings, 4023 standing; gap median 113.913 min 2.982; asked median -3.628 p90 0.203 p99 0.655 max 2.662e0; applied median -1.891 p90 0.264 p99 0.668 max 3.878, over b_safe 0, over 8 0
      hardest asked: 2.662e0 m/s² at t 295.45 s, signal through after through (none), 4.553 m from its line, gap 80.7343 m, moving, applied 2.662
      standing with an across leader: 834 spells, median 0.30 s, p90 0.30 s, max 25.00 s; the run's hardest braking 1.577e1, closest gap 2.310; the builder's conflict points 12864 passes, PET least 0.00 s, under 5 s 377
    A game: car set, 12 m, v0 x 0.667: gaps under s0
    leader                        gaps<s0 standing  gap min asked med asked max >b_safe    >8  >100 appl max
    across approach                   500      500    2.982     0.001  1.408e-3       0     0     0    0.000
    hanging rear from own lane        433      431    2.446     0.001   1.860e0       0     0     0    0.537
    same lane                      959336   959309    2.310     0.001   2.803e0       0     0     0    2.222
      hardest asked: 2.803e0 m/s² at t 727.05 s, leader same lane, 19.141 m from its line, gap 2.3102 m, standing, applied -3.716
    A game: car set, 12 m, v0 x 0.667: merges
    control    movements              rule           merges under rear  pet<1  pet<5  pet min  pet med betw med
      merges 0, 0 with the first's rear still over the start at the run's end

    E semitrailer: column, 19.8 m, a 0.57: readings at the line
    control    movements              rule          readings standing  gap min asked med asked max >b_safe    >8  >100 appl max
    signal     left after right       gives way         2095      256    3.125    -3.713  9.851e-1       0     0     0    0.985
    signal     left after through     none              1203      178   18.657    -3.808 -1.783e-1       0     0     0   -0.178
    signal     right after left       given way to      9546     1746   11.204    -3.794   1.635e0       0     0     0    1.635
    signal     right after right      none                12        0  114.998    -3.808  -3.798e0       0     0     0   -1.892
    signal     right after through    none              2455      499    2.982    -3.788   1.868e0       0     0     0    1.868
    signal     through after left     none              4800      928   40.563    -3.801  7.685e-1       0     0     0    0.768
    signal     through after right    none              7767     1682    2.982    -3.800   1.064e0       0     0     0    1.064
    signal     through after through  none               307       16    9.283    -3.719  6.162e-2       0     0     0    0.468
      28185 readings, 5305 standing; gap median 104.983 min 2.982; asked median -3.797 p90 -0.568 p99 0.574 max 1.868e0; applied median -1.895 p90 -0.568 p99 0.602 max 1.868, over b_safe 0, over 8 0
      hardest asked: 1.868e0 m/s² at t 1069.90 s, signal right after through (none), 2.857 m from its line, gap 20.4953 m, moving, applied 1.868
    E semitrailer: column, 19.8 m, a 0.57: all readings (3345 more with the leader further on, not counted)
    control    movements              rule          readings standing  gap min asked med asked max >b_safe    >8  >100 appl max
    signal     left after right       gives way         6959      265    3.125    -1.453  9.851e-1       0     0     0    0.985
    signal     left after through     none              1719      180   18.657    -3.802 -1.783e-1       0     0     0   -0.178
    signal     right after left       given way to     21221     1748   11.204    -2.143   1.635e0       0     0     0    3.864
    signal     right after right      none                21        0  114.998    -3.798 -3.220e-2       0     0     0   -0.032
    signal     right after through    none              4740      501    2.982    -2.971   2.407e0       0     0     0    3.704
    signal     through after left     none              6546      932   40.563    -3.790   1.184e0       0     0     0    3.646
    signal     through after right    none             11594     1682    2.982    -3.781   1.064e0       0     0     0    1.064
    signal     through after through  none              2447       16    7.510    -1.343   1.396e0       0     0     0    1.396
      55247 readings, 5324 standing; gap median 111.393 min 2.982; asked median -3.265 p90 0.266 p99 0.937 max 2.407e0; applied median -1.882 p90 0.316 p99 0.942 max 3.864, over b_safe 0, over 8 0
      hardest asked: 2.407e0 m/s² at t 1107.40 s, signal right after through (none), 85.045 m from its line, gap 144.0179 m, moving, applied 2.407
      standing with an across leader: 888 spells, median 0.30 s, p90 0.30 s, max 16.00 s; the run's hardest braking 1.825e4, closest gap 1.247; the builder's conflict points 13001 passes, PET least 0.00 s, under 5 s 396
    E semitrailer: column, 19.8 m, a 0.57: gaps under s0
    leader                        gaps<s0 standing  gap min asked med asked max >b_safe    >8  >100 appl max
    across approach                   424      424    2.982     0.001  1.407e-3       0     0     0    0.000
    hanging rear from own lane       2882     2881    2.265     0.001   2.804e0       0     0     0    1.935
    other                               2        0    1.982     0.736  7.355e-1       0     0     0    0.736
    same lane                     1384532  1384461    1.247     0.001   3.174e0       0     0     0    2.604
      hardest asked: 3.174e0 m/s² at t 1066.25 s, leader same lane, 10.656 m from its line, gap 1.2470 m, standing, heavy, applied 0.314
    E semitrailer: column, 19.8 m, a 0.57: merges
    control    movements              rule           merges under rear  pet<1  pet<5  pet min  pet med betw med
    signal     left after through     none                1          0      0      1     4.50     4.50     4.80
      merges 1, 0 with the first's rear still over the start at the run's end

What it reads: the starter city has no exit lane two approaches may enter together without a
rule, 64 through-and-left and 64 through-and-right pairs, every one at a signal that never shows
them green together. A leader from another approach asks at most 2.39 m/s² of a vehicle at its
line under any driver, with no gap under 2.98 m except the freeway column's 1.29. Merges are 0
to 6 a run, every one a left after a through at a phase change, with a post-encroachment time
of 1.80 s or more and none under the first's rear. The braking peaks the heavy driver probe
printed are the line term's: under the semitrailer, 1.8e4 m/s² is the IDM's ask of a car
caught by the red at 0.042 m/s and 0.044 m short of its line, a(s0/s)² each step of the red
and nothing applied, three cars for spells of up to 62.55 s over 1,253 of 24,000 steps, the
hardest applied 15.43; under the simulator's rule four cars 1.64 m from a red line ask up to 14
for 29 s, and one car at 16.09 m/s and 10.3 m from a red line reads a 5.3 m gap to its leader
and is asked and applies 115 for one 0.05 s step. Under the game's own fleet no step asks over
100, none over 8 at a stand, and the longest spell over 8 is 0.30 s. No gap under the jam
distance asks over 100 anywhere. The figures are evidence about the engine, never about
cities.
