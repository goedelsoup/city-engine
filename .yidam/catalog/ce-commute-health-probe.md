---
name: city-engine commute health probe
description: An example that gives each of the starter city's blocks the minutes a week its workers walk to work and what WHO HEAT makes of them, under the engine's mode shares and under Model 26W on the commute probe's values.
type: report
location:
  - kind: file
    value: crates/game/examples/commute-health-probe.rs
---

Run with `cargo run --release -p game --example commute-health-probe`, read at commit acb956cb.
The quantitative city gives the share of the city's workers living on each block and working on
each, at the blocks' times as the game takes them, the busiest hour's drive. game::HeatDefaults
gives a block's mean walk to work over where its workers work, times the gameplay default's 10
commutes a week, as a share of the week, and WHO HEAT's set kahlmeier-2017 turns that into a
reduction in all-cause mortality risk. Under the engine's mode shares the walk share is NCHRP
758's baseline walking and biking, 0. The probe also splits each pair of blocks' commutes by
Model 26W, the car's time the drive between them and its length and the walk's the blocks
between them along the streets at 1.34 m/s; a commute within a block takes the 0 s a block is
from itself. The worker, car, shared rides and bike are the commute probe's values, and
work-zone employment density is swept at 0, 24 and 1,068 in the variable's own unit. Biking
counts for nothing, the cycling set having no reference volume. Nothing is fitted. It printed,
for the engine's mode shares and the three densities:

    the engine's mode shares:
      (1, 1) 0.150 of workers live here:   0.0 min a week walking to work, HEAT risk 0.0000 lower
      every worker 0.0 min a week, HEAT risk 0.0000 lower
    Model 26W at employment density 0 in the variable's own unit:
      (1, 1) 0.150 of workers live here:  19.8 min a week walking to work, HEAT risk 0.0130 lower
      (2, 3) 0.097 of workers live here:  10.0 min a week walking to work, HEAT risk 0.0066 lower
      every worker 15.8 min a week, HEAT risk 0.0103 lower
    Model 26W at employment density 24 in the variable's own unit:
      every worker 16.1 min a week, HEAT risk 0.0105 lower
    Model 26W at employment density 1068 in the variable's own unit:
      (1, 1) 0.150 of workers live here:  32.9 min a week walking to work, HEAT risk 0.0216 lower
      (2, 3) 0.097 of workers live here:  13.4 min a week walking to work, HEAT risk 0.0087 lower
      every worker 23.3 min a week, HEAT risk 0.0153 lower

Seven blocks house workers, each between 0.097 and 0.155 of them. Under the engine's mode shares
every block walks 0.0 min a week and HEAT finds nothing. Under Model 26W the corner block (1, 1)
walks most and the mixed block (2, 3) least at every density, between 10.0 and 32.9 min a week,
far below HEAT's reference volume of 168 min a week and its cap of 30%; every worker's mean
risk falls by between 0.0103 and 0.0153. Only commuting walks are counted, not walking to shops
or for its own sake.

Run at ff25eb0e, it prints cycling beside walking: each pair of blocks' commutes split by Model
26W's bike share, a ride lasting the bike leg's time at the probe's 15 km/h, and HEAT's cycling
benefit from the set's reference volume of 100 min a week. The two are printed apart and not
added. Walking is as before. It printed, in part:

    the engine's mode shares:
      every worker 0.0 min a week walking, HEAT risk 0.0000 lower; 0.0 cycling, 0.0000 lower
    Model 26W at employment density 0 in the variable's own unit:
      (1, 1) 0.150 of workers live here:  19.8 min a week walking to work, HEAT risk 0.0130 lower;   1.2 cycling, 0.0012 lower
      (2, 3) 0.097 of workers live here:  10.0 min a week walking to work, HEAT risk 0.0066 lower;   0.6 cycling, 0.0006 lower
      every worker 15.8 min a week walking, HEAT risk 0.0103 lower; 0.9 cycling, 0.0009 lower
    Model 26W at employment density 24 in the variable's own unit:
      every worker 16.1 min a week walking, HEAT risk 0.0105 lower; 0.9 cycling, 0.0009 lower
    Model 26W at employment density 1068 in the variable's own unit:
      (1, 1) 0.150 of workers live here:  32.9 min a week walking to work, HEAT risk 0.0216 lower;   0.8 cycling, 0.0008 lower
      (2, 3) 0.097 of workers live here:  13.4 min a week walking to work, HEAT risk 0.0087 lower;   0.3 cycling, 0.0003 lower
      every worker 23.3 min a week walking, HEAT risk 0.0153 lower; 0.6 cycling, 0.0006 lower

Under the engine's mode shares every block cycles 0.0 min a week. Under Model 26W every worker
cycles between 0.6 and 0.9 min a week, a seventeenth to a fortieth of the walking, and HEAT's
cycling benefit is between 0.0006 and 0.0009 off the risk. Cycling falls as the employment
density rises from 24 to 1068, where walking rises. The corner block (1, 1) cycles most and the
mixed block (2, 3) least, as with walking.


Read again at 9ab98070, which leaves a block's own density out of the quantitative city's
spillover sums (gameplay default arsw-own-block-spillover, out). Its output:

    WHO HEAT set kahlmeier-2017, 10 commutes a week; Model 26W set table-9-3-model-26w; the blocks' times driven by a share of Some(1.0), walking at 1.34 m/s
    the engine's mode shares:
      (1, 1) 0.149 of workers live here:   0.0 min a week walking to work, HEAT risk 0.0000 lower;   0.0 cycling, 0.0000 lower
      (2, 1) 0.154 of workers live here:   0.0 min a week walking to work, HEAT risk 0.0000 lower;   0.0 cycling, 0.0000 lower
      (3, 1) 0.147 of workers live here:   0.0 min a week walking to work, HEAT risk 0.0000 lower;   0.0 cycling, 0.0000 lower
      (1, 2) 0.156 of workers live here:   0.0 min a week walking to work, HEAT risk 0.0000 lower;   0.0 cycling, 0.0000 lower
      (1, 3) 0.148 of workers live here:   0.0 min a week walking to work, HEAT risk 0.0000 lower;   0.0 cycling, 0.0000 lower
      (2, 3) 0.100 of workers live here:   0.0 min a week walking to work, HEAT risk 0.0000 lower;   0.0 cycling, 0.0000 lower
      (3, 3) 0.146 of workers live here:   0.0 min a week walking to work, HEAT risk 0.0000 lower;   0.0 cycling, 0.0000 lower
      every worker 0.0 min a week walking, HEAT risk 0.0000 lower; 0.0 cycling, 0.0000 lower
    Model 26W at employment density 0 in the variable's own unit:
      (1, 1) 0.149 of workers live here:  19.9 min a week walking to work, HEAT risk 0.0130 lower;   1.2 cycling, 0.0012 lower
      (2, 1) 0.154 of workers live here:  15.1 min a week walking to work, HEAT risk 0.0099 lower;   0.9 cycling, 0.0009 lower
      (3, 1) 0.147 of workers live here:  17.1 min a week walking to work, HEAT risk 0.0112 lower;   1.0 cycling, 0.0010 lower
      (1, 2) 0.156 of workers live here:  15.1 min a week walking to work, HEAT risk 0.0099 lower;   0.9 cycling, 0.0009 lower
      (1, 3) 0.148 of workers live here:  17.1 min a week walking to work, HEAT risk 0.0112 lower;   1.0 cycling, 0.0010 lower
      (2, 3) 0.100 of workers live here:  10.0 min a week walking to work, HEAT risk 0.0065 lower;   0.6 cycling, 0.0006 lower
      (3, 3) 0.146 of workers live here:  14.4 min a week walking to work, HEAT risk 0.0094 lower;   0.8 cycling, 0.0008 lower
      every worker 15.8 min a week walking, HEAT risk 0.0103 lower; 0.9 cycling, 0.0009 lower
    Model 26W at employment density 24 in the variable's own unit:
      (1, 1) 0.149 of workers live here:  20.3 min a week walking to work, HEAT risk 0.0133 lower;   1.2 cycling, 0.0012 lower
      (2, 1) 0.154 of workers live here:  15.4 min a week walking to work, HEAT risk 0.0101 lower;   0.9 cycling, 0.0009 lower
      (3, 1) 0.147 of workers live here:  17.4 min a week walking to work, HEAT risk 0.0114 lower;   1.0 cycling, 0.0010 lower
      (1, 2) 0.156 of workers live here:  15.4 min a week walking to work, HEAT risk 0.0101 lower;   0.9 cycling, 0.0009 lower
      (1, 3) 0.148 of workers live here:  17.4 min a week walking to work, HEAT risk 0.0114 lower;   1.0 cycling, 0.0010 lower
      (2, 3) 0.100 of workers live here:  10.1 min a week walking to work, HEAT risk 0.0066 lower;   0.6 cycling, 0.0006 lower
      (3, 3) 0.146 of workers live here:  14.6 min a week walking to work, HEAT risk 0.0095 lower;   0.8 cycling, 0.0008 lower
      every worker 16.1 min a week walking, HEAT risk 0.0105 lower; 0.9 cycling, 0.0009 lower
    Model 26W at employment density 1068 in the variable's own unit:
      (1, 1) 0.149 of workers live here:  33.1 min a week walking to work, HEAT risk 0.0217 lower;   0.8 cycling, 0.0008 lower
      (2, 1) 0.154 of workers live here:  21.0 min a week walking to work, HEAT risk 0.0138 lower;   0.5 cycling, 0.0005 lower
      (3, 1) 0.147 of workers live here:  26.2 min a week walking to work, HEAT risk 0.0171 lower;   0.7 cycling, 0.0007 lower
      (1, 2) 0.156 of workers live here:  21.0 min a week walking to work, HEAT risk 0.0138 lower;   0.5 cycling, 0.0005 lower
      (1, 3) 0.148 of workers live here:  26.2 min a week walking to work, HEAT risk 0.0171 lower;   0.7 cycling, 0.0007 lower
      (2, 3) 0.100 of workers live here:  13.3 min a week walking to work, HEAT risk 0.0087 lower;   0.3 cycling, 0.0003 lower
      (3, 3) 0.146 of workers live here:  19.4 min a week walking to work, HEAT risk 0.0127 lower;   0.5 cycling, 0.0005 lower
      every worker 23.3 min a week walking, HEAT risk 0.0153 lower; 0.6 cycling, 0.0006 lower

The blocks' shares of workers move in the third place, the mixed block's to 0.100 against 0.097;
walking and cycling to work are unchanged at the game's mode shares.

Read again at c7decf31, which re-pins urban-land-markets at adfc721: a round of development is a
year, a paying block grows by its price over break-even raised to 0.042, the workers grow 0.97% a
round, and a commute within a block takes 54.96 s (gameplay defaults development-round-years,
floor-supply-years and regional-growth). Its output:

    WHO HEAT set kahlmeier-2017, 10 commutes a week; Model 26W set table-9-3-model-26w; the blocks' times driven by a share of Some(1.0), walking at 1.34 m/s
    the engine's mode shares:
      (1, 1) 0.149 of workers live here:   0.0 min a week walking to work, HEAT risk 0.0000 lower;   0.0 cycling, 0.0000 lower
      (2, 1) 0.154 of workers live here:   0.0 min a week walking to work, HEAT risk 0.0000 lower;   0.0 cycling, 0.0000 lower
      (3, 1) 0.147 of workers live here:   0.0 min a week walking to work, HEAT risk 0.0000 lower;   0.0 cycling, 0.0000 lower
      (1, 2) 0.156 of workers live here:   0.0 min a week walking to work, HEAT risk 0.0000 lower;   0.0 cycling, 0.0000 lower
      (1, 3) 0.149 of workers live here:   0.0 min a week walking to work, HEAT risk 0.0000 lower;   0.0 cycling, 0.0000 lower
      (2, 3) 0.100 of workers live here:   0.0 min a week walking to work, HEAT risk 0.0000 lower;   0.0 cycling, 0.0000 lower
      (3, 3) 0.146 of workers live here:   0.0 min a week walking to work, HEAT risk 0.0000 lower;   0.0 cycling, 0.0000 lower
      every worker 0.0 min a week walking, HEAT risk 0.0000 lower; 0.0 cycling, 0.0000 lower
    Model 26W at employment density 0 in the variable's own unit:
      (1, 1) 0.149 of workers live here:  19.9 min a week walking to work, HEAT risk 0.0130 lower;   1.2 cycling, 0.0012 lower
      (2, 1) 0.154 of workers live here:  15.1 min a week walking to work, HEAT risk 0.0099 lower;   0.9 cycling, 0.0009 lower
      (3, 1) 0.147 of workers live here:  17.1 min a week walking to work, HEAT risk 0.0112 lower;   1.0 cycling, 0.0010 lower
      (1, 2) 0.156 of workers live here:  15.1 min a week walking to work, HEAT risk 0.0099 lower;   0.9 cycling, 0.0009 lower
      (1, 3) 0.149 of workers live here:  17.1 min a week walking to work, HEAT risk 0.0112 lower;   1.0 cycling, 0.0010 lower
      (2, 3) 0.100 of workers live here:  10.2 min a week walking to work, HEAT risk 0.0067 lower;   0.6 cycling, 0.0006 lower
      (3, 3) 0.146 of workers live here:  14.4 min a week walking to work, HEAT risk 0.0094 lower;   0.8 cycling, 0.0008 lower
      every worker 15.8 min a week walking, HEAT risk 0.0104 lower; 0.9 cycling, 0.0009 lower
    Model 26W at employment density 24 in the variable's own unit:
      (1, 1) 0.149 of workers live here:  20.3 min a week walking to work, HEAT risk 0.0133 lower;   1.2 cycling, 0.0012 lower
      (2, 1) 0.154 of workers live here:  15.4 min a week walking to work, HEAT risk 0.0101 lower;   0.9 cycling, 0.0009 lower
      (3, 1) 0.147 of workers live here:  17.4 min a week walking to work, HEAT risk 0.0114 lower;   1.0 cycling, 0.0010 lower
      (1, 2) 0.156 of workers live here:  15.4 min a week walking to work, HEAT risk 0.0101 lower;   0.9 cycling, 0.0009 lower
      (1, 3) 0.149 of workers live here:  17.4 min a week walking to work, HEAT risk 0.0114 lower;   1.0 cycling, 0.0010 lower
      (2, 3) 0.100 of workers live here:  10.4 min a week walking to work, HEAT risk 0.0068 lower;   0.6 cycling, 0.0006 lower
      (3, 3) 0.146 of workers live here:  14.5 min a week walking to work, HEAT risk 0.0095 lower;   0.8 cycling, 0.0008 lower
      every worker 16.1 min a week walking, HEAT risk 0.0105 lower; 0.9 cycling, 0.0009 lower
    Model 26W at employment density 1068 in the variable's own unit:
      (1, 1) 0.149 of workers live here:  33.1 min a week walking to work, HEAT risk 0.0217 lower;   0.8 cycling, 0.0008 lower
      (2, 1) 0.154 of workers live here:  21.0 min a week walking to work, HEAT risk 0.0138 lower;   0.5 cycling, 0.0005 lower
      (3, 1) 0.147 of workers live here:  26.2 min a week walking to work, HEAT risk 0.0171 lower;   0.7 cycling, 0.0007 lower
      (1, 2) 0.156 of workers live here:  21.0 min a week walking to work, HEAT risk 0.0138 lower;   0.5 cycling, 0.0005 lower
      (1, 3) 0.149 of workers live here:  26.2 min a week walking to work, HEAT risk 0.0171 lower;   0.7 cycling, 0.0007 lower
      (2, 3) 0.100 of workers live here:  13.7 min a week walking to work, HEAT risk 0.0090 lower;   0.3 cycling, 0.0003 lower
      (3, 3) 0.146 of workers live here:  19.4 min a week walking to work, HEAT risk 0.0127 lower;   0.5 cycling, 0.0005 lower
      every worker 23.4 min a week walking, HEAT risk 0.0153 lower; 0.6 cycling, 0.0006 lower

The figures that move are those the development round's pace, the regional growth or the
own-block time reach.

Read again at 0340dddb, with heat-commutes-a-week at 5.7. Its output:

    WHO HEAT set kahlmeier-2017, 5.7 commutes a week; Model 26W set table-9-3-model-26w; the blocks' times driven by a share of Some(1.0), walking at 1.34 m/s
    the engine's mode shares:
      (1, 1) 0.149 of workers live here:   0.0 min a week walking to work, HEAT risk 0.0000 lower;   0.0 cycling, 0.0000 lower
      (2, 1) 0.154 of workers live here:   0.0 min a week walking to work, HEAT risk 0.0000 lower;   0.0 cycling, 0.0000 lower
      (3, 1) 0.147 of workers live here:   0.0 min a week walking to work, HEAT risk 0.0000 lower;   0.0 cycling, 0.0000 lower
      (1, 2) 0.156 of workers live here:   0.0 min a week walking to work, HEAT risk 0.0000 lower;   0.0 cycling, 0.0000 lower
      (1, 3) 0.149 of workers live here:   0.0 min a week walking to work, HEAT risk 0.0000 lower;   0.0 cycling, 0.0000 lower
      (2, 3) 0.100 of workers live here:   0.0 min a week walking to work, HEAT risk 0.0000 lower;   0.0 cycling, 0.0000 lower
      (3, 3) 0.146 of workers live here:   0.0 min a week walking to work, HEAT risk 0.0000 lower;   0.0 cycling, 0.0000 lower
      every worker 0.0 min a week walking, HEAT risk 0.0000 lower; 0.0 cycling, 0.0000 lower
    Model 26W at employment density 0 in the variable's own unit:
      (1, 1) 0.149 of workers live here:  11.3 min a week walking to work, HEAT risk 0.0074 lower;   0.7 cycling, 0.0007 lower
      (2, 1) 0.154 of workers live here:   8.6 min a week walking to work, HEAT risk 0.0057 lower;   0.5 cycling, 0.0005 lower
      (3, 1) 0.147 of workers live here:   9.7 min a week walking to work, HEAT risk 0.0064 lower;   0.6 cycling, 0.0006 lower
      (1, 2) 0.156 of workers live here:   8.6 min a week walking to work, HEAT risk 0.0057 lower;   0.5 cycling, 0.0005 lower
      (1, 3) 0.149 of workers live here:   9.7 min a week walking to work, HEAT risk 0.0064 lower;   0.6 cycling, 0.0006 lower
      (2, 3) 0.100 of workers live here:   5.8 min a week walking to work, HEAT risk 0.0038 lower;   0.3 cycling, 0.0003 lower
      (3, 3) 0.146 of workers live here:   8.2 min a week walking to work, HEAT risk 0.0054 lower;   0.5 cycling, 0.0005 lower
      every worker 9.0 min a week walking, HEAT risk 0.0059 lower; 0.5 cycling, 0.0005 lower
    Model 26W at employment density 24 in the variable's own unit:
      (1, 1) 0.149 of workers live here:  11.6 min a week walking to work, HEAT risk 0.0076 lower;   0.7 cycling, 0.0007 lower
      (2, 1) 0.154 of workers live here:   8.8 min a week walking to work, HEAT risk 0.0057 lower;   0.5 cycling, 0.0005 lower
      (3, 1) 0.147 of workers live here:   9.9 min a week walking to work, HEAT risk 0.0065 lower;   0.6 cycling, 0.0006 lower
      (1, 2) 0.156 of workers live here:   8.8 min a week walking to work, HEAT risk 0.0057 lower;   0.5 cycling, 0.0005 lower
      (1, 3) 0.149 of workers live here:   9.9 min a week walking to work, HEAT risk 0.0065 lower;   0.6 cycling, 0.0006 lower
      (2, 3) 0.100 of workers live here:   5.9 min a week walking to work, HEAT risk 0.0039 lower;   0.3 cycling, 0.0003 lower
      (3, 3) 0.146 of workers live here:   8.3 min a week walking to work, HEAT risk 0.0054 lower;   0.5 cycling, 0.0005 lower
      every worker 9.2 min a week walking, HEAT risk 0.0060 lower; 0.5 cycling, 0.0005 lower
    Model 26W at employment density 1068 in the variable's own unit:
      (1, 1) 0.149 of workers live here:  18.9 min a week walking to work, HEAT risk 0.0124 lower;   0.5 cycling, 0.0005 lower
      (2, 1) 0.154 of workers live here:  12.0 min a week walking to work, HEAT risk 0.0078 lower;   0.3 cycling, 0.0003 lower
      (3, 1) 0.147 of workers live here:  14.9 min a week walking to work, HEAT risk 0.0098 lower;   0.4 cycling, 0.0004 lower
      (1, 2) 0.156 of workers live here:  12.0 min a week walking to work, HEAT risk 0.0078 lower;   0.3 cycling, 0.0003 lower
      (1, 3) 0.149 of workers live here:  14.9 min a week walking to work, HEAT risk 0.0098 lower;   0.4 cycling, 0.0004 lower
      (2, 3) 0.100 of workers live here:   7.8 min a week walking to work, HEAT risk 0.0051 lower;   0.2 cycling, 0.0002 lower
      (3, 3) 0.146 of workers live here:  11.0 min a week walking to work, HEAT risk 0.0072 lower;   0.3 cycling, 0.0003 lower
      every worker 13.3 min a week walking, HEAT risk 0.0087 lower; 0.3 cycling, 0.0003 lower

Every figure a week is 0.57 of what 10 commutes gave, 5.7 over 10, and the engine's mode shares still
walk and cycle none.
