---
pin: 7df02bdad0414150cc0df77eea7a03c457bb75dc
status: answered
answered_at: 7df02bdad0414150cc0df77eea7a03c457bb75dc
---
# Prompt for traffic-design: how a truck drives on a city street

**For:** a session working in traffic-design. Its maintainer carries this over; city-engine
never writes to a corpus.
**Read against:** traffic-design at `0bd97e7b`, the engine's pin:
`model/intelligent-driver-model.yml`, `vehicle-type/tractor-semitrailer.yml`,
`parameter/hcm-2000-lane-group-capacity-heavy-vehicle-equivalent.yml` and the pin's
`engine-pack-omissions.yml`; city-engine at `c07d2129` for the `heavy-driver-probe` example.
**Status:** answered at traffic-design `7df02bda`, re-pinned in city-engine's repin-asks-answers Extraction (`0bed7112`): declined in part and held open in part. No vehicle type and no pc/HV unit are exported (decision `engine-pack-units-and-positions`); `vehicle-type/tractor-semitrailer.yml` says no measured car-following set for a truck on a city street is held, so a semitrailer's acceleration from a city signal and its discharge headway by position are open. The engine's heavy driver stays its default.

**Status before this pin:** draft. Nothing has been written to traffic-design.

**Re-read** at traffic-design `615c32e`, its main, in city-engine's asks-refresh Assessment: its
pack is byte for byte the one the engine pins at `ee5badb4`, and no node this draft names changed
since `0bd97e7b`, so its five questions stand: the pack has no vehicle type and the IDM sets no
truck set, and E_T is still omitted for pc/HV. Not yet carried over.

---

The engine's heavy vehicle is 12 m long and wants two thirds of a car's desired speed, two
gameplay defaults borrowed from the on-ramp scenario's trucks, and otherwise drives by the
game's car set, `lankershim-2005-pooled-fit`. The pack at `0bd97e7b` exports models, effects,
scenarios and fixtures and no vehicle type, so nothing in it says how a truck drives on a
city street. The corpus does hold figures, in prose: the IDM node's errata truck column (80
km/h, T 1.8 s, s0 3 m, a 0.5 and b 1.0 m/s², "for freeways"), its "In any scenario, the
time-gap parameter of trucks is of the order of 2 s", the authors' simulator's rule of T × 1.1
and a × 0.8 with v0 capped at 80 km/h and a 10 m city truck "a bit oversize for visualisation";
the tractor-semitrailer node's 19.8 m, its Kentucky through headways of 4.42 s against 2.19 s
for cars at 35–45 mph sites, and its 0.57 m/s² from a stop to 40 mph for a 100 lb/hp truck,
the metric at `[inference]`. The HCM 2000 lane-group capacity's E_T of 2.0 pc/HV is a
parameter node the omissions file holds out for "unit 'pc/HV' has no engine unit".

city-engine reads the thirteen prose figures around the pack as gameplay defaults of the
unexported kind, each with its node, verbatim span and tier, and refuses each the day a set
of the IDM model carries a parameter from its node with the same unit and value. Nothing in
play reads them. The `heavy-driver-probe` example builds five drivers from them and the car
set and reads them beside the game's. The figures below are engine output, evidence about
the engine and not claims about trucks.

## One placed queue

Ten vehicles stand through the harness's 50.25 s red on its 400 m approach, the fourth heavy,
and are timed rear to rear over the line from position 2, as the discharge observer counts
them. "Own" is the heavy vehicle's headway over the all-car queue's at its position, "pair"
its own and its follower's over the all-car pair.

| Driver | p4, s | p5, s | p10, s | sum, s | own | pair |
|---|---|---|---|---|---|---|
| cars only | 1.81 | 1.75 | 1.73 | 16.36 | 1 | 1 |
| A the game: car set, 12 m, v0 × 0.667 | 2.54 | 1.76 | 1.80 | 17.39 | 1.40 | 1.21 |
| B errata freeway column, 12 m | 8.63 | 2.30 | 1.98 | 25.51 | 4.76 | 3.07 |
| C simulator rule: T × 1.1, a × 0.8, 10 m | 2.43 | 1.71 | 1.73 | 16.91 | 1.34 | 1.17 |
| D car set with T 2 s, 12 m | 3.07 | 1.73 | 1.74 | 17.63 | 1.70 | 1.35 |
| E semitrailer: column, 19.8 m, a 0.57 | 9.01 | 2.12 | 1.90 | 25.16 | 4.97 | 3.13 |
| F the game's driving, 19.8 m | 3.25 | 1.74 | 1.80 | 18.06 | 1.79 | 1.40 |

Kentucky's through combination truck is 4.42/2.19 = 2.02 of a car, and HCM 2000's E_T 2.0.
The game's heavy vehicle sits under both at 1.40, and every driver that keeps the car set's
3.81 m/s² sits between 1.34 and 1.79 whatever its length; the two that take the column's 0.5
or 0.57 m/s² sit at 4.8 and 5.0, and hold every later position's front under 9.6 m/s at the
line where the all-car queue reaches 12.2. Length moves the headway little beside
acceleration: 12 to 19.8 m under the game's driving is 2.54 to 3.25 s, and 3.81 to 0.5 m/s²
at 12 m is 2.54 to 8.63 s. So the figure the engine lacks is a city truck's acceleration from
a stop, and the two the corpus holds, both freeway or 1970 figures, give a truck twice as slow
through the line as Kentucky's or the HCM's.

## The starter city

From its busiest hour for 20 minutes, micro's vehicles sampled each second: the game's heavy
vehicles run 3.76 m/s to the cars' 4.10; under the column 2.84 to 3.73 with the most vehicles
present (20.3 heavy, 194.9 cars, against 16.9 and 182.7); under the simulator's rule 3.76 to
4.20. No driver moves the heavy share of micro's metres from 0.074–0.085 or the exits from
1,161–1,227, so the choice is a matter of the heavy vehicle's own progress and the queue it
heads, not of the city's throughput at this scale.

Two engine findings came with the run and are recorded in city-engine, not here: the
discharge observer timed every rear by the run's one length until `eace5bf2`, and micro's
lane change checks its room against the vehicles on the target lane alone, so a car changed
lane under the 19.8 m semitrailer's rear hanging back from the next lane.

**Questions:**

1. Would the corpus export a vehicle type for a truck on a city street, with its length and
   either an IDM parameter set or a rule from the car's set, as `tractor-semitrailer.yml`
   holds a length today? The engine's schema has no vehicle-type section and adds one the day
   a node the engine reads names its fields, as it added units; until then the 12 m and the
   0.667 are the engine's.
2. Which acceleration does a truck take from a stop on a city street? The column's 0.5 m/s²
   is for freeways and the semitrailer's 0.57 from 1970 data for a 100 lb/hp truck, and both
   put the engine's truck at 4.8–5.0 cars in a discharging queue where Kentucky's measured
   4.42 s says 2.02 and HCM 2000's E_T says 2.0. Does the corpus hold, or would it take in, a
   saturation-flow acceleration or an IDM a for a truck on a signalised approach?
3. Could the Kentucky headways become a finding with a `by_position` or site table, as the
   Lankershim discharge is, so that a harness could count a mixed queue against them? The
   engine's placed queue reads 1.40 at its own driver and would read a fixture.
4. Is the simulator's rule, T × 1.1 and a × 0.8 with the 80 km/h cap, a variant the IDM model
   node could carry as an effect or a set, since the pack can export a set and the engine can
   take a factor the day it does? The engine reads the rule around the pack today and plays by
   none of it.
5. Would the corpus's `UNITS` table map pc/HV, so that E_T reaches the pack? The engine's
   schema lists a unit the day a node it reads needs one; it reads no HCM lane-group capacity
   yet, and this question records where the figure waits rather than asking for the unit now.

## What the engine does meanwhile

The game's heavy vehicle keeps its 12 m and its 0.667, and the thirteen figures stay
comparators the probe prints. If the corpus exports a city truck's set, the binding refuses the
matching defaults and the game may take the set in place of its borrowed pair; if it exports an
acceleration alone, the probe's row for it is the one that would be read.

The two things the probe found about the engine itself are fixed at `76b83c7a`. The leader
search now reads a vehicle gone on from a lane whose rear still hangs back onto it as the leader
of whatever is on that lane, whichever lane it went on to; a lane change asks room of that rear;
a vehicle whose rear is still over the junction does not change lane; and the discharge observer
counts a car behind a head as that head's queue. The semitrailer's run then samples no pair
across a junction, where it sampled 164, and no conformance outcome moved: the observer's second
head was only ever the placed queue's, since in the harness the second car's front stands
10.97 m back from a head at 2.98 m short of the line, past the 10 m head distance.
