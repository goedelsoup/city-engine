---
pin: 5e715720e1d2f27b1090909515286c2ce66a5a9f
status: open
---
# Prompt for traffic-design: what pedestrians on a crosswalk cost a turn

**For:** a session working in traffic-design. Its maintainer carries this over; city-engine
never writes to a corpus.
**Read against:** traffic-design at `b3f596a7`, the engine's pin:
`maneuver/turn-across-crosswalk.yml`, `interaction/turning-vehicle-pedestrian-conflict.yml`,
`mechanism/pedestrian-head-start.yml` and `behavior/driver-yielding.yml`; city-engine at
`62b8668` and `b067b38` for the instrumentation, `9418a58`, `0422764` and
`9aca85f` and `3370a17` for the probe, `dfcefb5` for a vehicle's course by link, and
`5233803` for why a vehicle keeps its lane.
**Status:** answered in part at traffic-design `d51c46fb`, the engine's re-pin. The pack
exports the FHWA conflict-zone occupancy procedure for f_Rpb and f_Lpb, with its occupancy
times, intercepts, floors and receiving-lane factor (1). Its model node holds only the mean
occupancy over the pedestrian green, infers from the left-turn step that the procedure treats
the zone as busiest at the start of the green, and holds open whether the measured profile has
that shape (2). The turn across a crosswalk node holds open how far into the turn a driver
waits and how long one turner is held, and the model node holds open what happens behind a held
turner in a shared lane (2, 3); how often drivers yield at a signalled crossing is not
addressed. From city-engine `f1004db5` the macro tier runs the procedure, without bicycles,
by the gameplay default `macro-pedestrian-turns`. It scales each signalled movement across a
walked crossing as a lane group of turners only, taking the walkers' expected flow as the
crossing's pedestrians and an opposing queue as cleared when the walk starts. Its micro vehicles
still yield by `vehicle-yielding-to-walkers`, and meso holds by `meso-walker-holds`. Nothing has been written to traffic-design.

**Re-read** at traffic-design `615c32e`, its main, in city-engine's asks-refresh Assessment; the
read-against line above names an earlier commit than this draft's pin. Question 1 stays answered,
the turn adjustments in the pack. Questions 2 and 3 stand: no cited node changed since `d51c46fb`,
the occupancy profile's shape and how long a turner is held stay open, and so does what happens
behind a held turner in a shared kerb lane; the HCM 2000 lane-group capacity added at `a247216b`
does not reach them. Where the status above says signalised yielding rates are not addressed, the
driver-yielding node already held Tel Aviv's rates at signals with concurrent phasing at the pin,
and those are the only ones it holds. Not yet carried over.

**Re-read** at traffic-design `5e715720`, its main, in city-engine's repin-asks-answers Extraction, which re-pins the pack at `7df02bda`. No node this draft names changed; `behavior/driver-yielding.yml` gained midblock yielding evidence from Michigan and Minnesota, not a signalled crosswalk with concurrent phasing, so its three questions stand.

---

city-engine's starter city has walkers on its sidewalks and crossings, and its micro vehicles
give way to them. A vehicle at the end of its lane holds there while anyone is on the half of a
crossing it would drive over, or heading for it. The pack exports nothing on how a pedestrian
changes a turn. The turn-across-a-crosswalk node holds it as `[open]`, and the driver-yielding
node gives rates only at uncontrolled crossings. So the rule is a gameplay default
(`vehicle-yielding-to-walkers`): every driver yields, fully, as long as anyone is there.

Its runs are evidence about the engine, not about any street. Over the first hour, 88% of the
time a vehicle was held for walkers fell on right turns from the kerb lane. Of the vehicles
standing behind a held one, 22% were going straight on. In all, holds and the queues behind
them were about a third of the extra time the city's vehicles stood. Nearly half was standing
at red in the kerb lane: turners held through their green leave a queue, and the queue waits
through the red. Through vehicles in the other lanes stood at red no longer than without
walkers. Permissive left turns lost over a quarter of what they discharged on their green, and
those left over waited for the next arrow. The through vehicles behind a held turner may change
into any lane that goes straight on and leads on to their next turn; until the engine allowed
that, they stood behind the turner more than twice as long, and the extra standing walkers caused was 223,342 vehicle-seconds
against 129,079 now. Neither
says anything about real drivers. So in the engine, what a walker costs traffic is set almost
wholly by how much of a turn's green it takes, which is the quantity the pack does not hold.

The corpus comes close. The head-start node reports, from Tel Aviv, that the first turning
vehicle yielded to all the pedestrians starting out in 73–99% of cycles, and that over the whole
green yielding stayed near 85–91%. Those are rates for one turning driver, at two low-volume
sites. They do not say how long the turn loses or how its discharge changes.

**Questions:**

1. Could the pack export a model of how pedestrians on the receiving crosswalk reduce a turn's
   saturation flow at a signal? An example is the HCM's pedestrian and bicycle adjustment
   factors for right and left turns (f_Rpb, f_Lpb). That model needs the pedestrian flow, the
   green, the occupancy of the conflict zone, and the share of the turn's green it blocks.
2. Does the corpus hold the conflict zone's occupancy over the green? Is it highest at the
   start, when the walkers who waited through the red step off, as the engine's walkers do?
   Does it hold how long a turning queue is held as a result?
3. At a signalled crosswalk with concurrent phasing, does the corpus hold how often drivers
   yield, and how far into the turn they wait? Does a turner held in a shared kerb lane hold the
   through vehicles behind it, or do they change lane?

Until these are answered, the engine holds every turner for as long as anyone is on its half
of a crossing or heading for it, and leaves what that costs the turn to the run.
