---
name: city-engine transformer cycle probe
description: An example that runs the starter city's transformers through a day shaped by each block's trip ends by hour against the steady load the game runs, with each unit's founding peak drawn from DOE's triangle against the median, at the measured peak mode and at both ends of the oil time constant's range, and prints the steady load that ages a unit as its day does.
type: report
location:
  - kind: file
    value: crates/game/examples/transformer-cycle-probe.rs
---

Run with `cargo run --release -p game --example transformer-cycle-probe`, read at commit
856023b9. The cycle, the peak draw, the load, the loss ratio's and the oil time constant's
draws are gameplay defaults; the rises, exponents, time constants and aging constants are
civic-infrastructure's; DOE's triangle, its per-unit loads and Dominion's measured mode are read
around the pack from its peak-load node and labelled so. Nothing is fitted. It printed:

    wayback-20260115191652-https-arxiv-org-pdf-1805-00630 and wayback-20241228130443-http-arxiv-org-pdf-1807-03225: cycle Steady, peak draw Median; peak 0.85 of rating; R 2.67 to 3.57; tau_TO 181 to 332 min, tau_W 5 min; 30 °C ambient, normal life 20.53 yr at 110 °C
    read around the pack from load-condition/distribution-transformer-peak-load.yml at Inference: DOE's triangle 0.5 / 0.75 / 1.3 of rating, per-unit loads 0.27 to 0.32, measured peak mode 0.46
    
    the city's day over 24 served blocks, each hour's trip ends as a share of the busiest hour's:
      00:00  0.064  ###
      01:00  0.031  #
      02:00  0.016  #
      03:00  0.018  #
      04:00  0.029  #
      05:00  0.100  ####
      06:00  0.403  ################
      07:00  0.858  ##################################
      08:00  0.833  #################################
      09:00  0.493  ####################
      10:00  0.451  ##################
      11:00  0.519  #####################
      12:00  0.645  ##########################
      13:00  0.567  #######################
      14:00  0.518  #####################
      15:00  0.607  ########################
      16:00  0.844  ##################################
      17:00  1.000  ########################################
      18:00  0.764  ###############################
      19:00  0.626  #########################
      20:00  0.455  ##################
      21:00  0.344  ##############
      22:00  0.243  ##########
      23:00  0.121  #####
      city: RMS/peak 0.532, mean/peak 0.440
      units: RMS/peak 0.532 to 0.559 (mean 0.541), mean/peak 0.404 to 0.444 (mean 0.438)
      at a 0.85 peak the units' mean load runs 0.344 to 0.378 of rating; DOE's annual per-unit loads run 0.27 to 0.32
    
    trial                                         peak lo mean hi    hottest °C       F lo hi      life yr lo hi    lost/yr
    steady, median                               0.850 0.850 0.850    94.8   95.5   0.198  0.214       96     104    0.2389
    trip-ends-by-hour, median                    0.850 0.850 0.850    79.0   87.1   0.007  0.013     1575    3139    0.0099
    steady, doe-triangle                         0.621 0.828 1.132    75.8  124.1   0.021  4.008        5     958    0.6369
    trip-ends-by-hour, doe-triangle              0.621 0.828 1.132    67.2  102.1   0.002  0.051      405    8452    0.0139
    steady at the measured mode 0.46             0.460 0.460 0.460    63.7   66.0   0.005  0.006     3319    4458    0.0061
    trip-ends-by-hour at the measured mode 0.46  0.460 0.460 0.460    58.8   62.6   0.001  0.002    12417   18496    0.0016
    trip-ends-by-hour, every tau_TO 181 min      0.850 0.850 0.850    82.8   88.9   0.008  0.015     1410    2555    0.0113
    trip-ends-by-hour, every tau_TO 332 min      0.850 0.850 0.850    78.5   84.8   0.006  0.010     1983    3310    0.0087
    trip-ends-by-hour, every unit peaking at 0.5 0.500 0.500 0.500    60.5   64.5   0.001  0.002    10914   16145    0.0018
    trip-ends-by-hour, every unit peaking at 0.7 0.700 0.700 0.700    70.3   76.3   0.003  0.005     4194    6919    0.0043
    trip-ends-by-hour, every unit peaking at 1   1.000 1.000 1.000    89.0   99.2   0.016  0.040      511    1272    0.0264
    trip-ends-by-hour, every unit peaking at 1.3 1.300 1.300 1.300   111.9  127.8   0.130  0.514       40     158    0.2538
    
    the steady load aging a unit as its 0.85 peak day does: 0.497 to 0.567 of rating, mean 0.517
    the first served unit (R 3.34, tau_TO 294 min): hottest spot 52.2 to 79.7 °C over the day; at 06:00 53.0, 09:00 69.5, 12:00 60.8, 17:00 69.8, 21:00 70.6, 00:00 59.3 °C

At the same 0.85 peak the day ages a unit about 24 times slower than the steady load, as a
steady 0.52 of rating would: the city's trip ends run a mean of 0.44 of their busiest hour, so a
unit's hottest minute, lagging the 17:00 peak by its oil time constant, reaches 79 to 87 °C
where the steady unit sits at 95. Drawing the peaks spreads them over 0.62 to 1.13 and more than
doubles the steady city's loss, since aging rises faster than load; at the measured mode of
0.46 neither cycle ages the insulation to speak of. The time constant's range moves the cycled
loss by about a quarter, the sweep of peaks by two orders of magnitude. The city's day is
flatter than DOE's: at 0.85 the units' mean load is 0.34 to 0.38 of rating, above DOE's annual
0.27 to 0.32.
