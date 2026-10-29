# Prompt for traffic-design: what pedestrians on a crosswalk cost a turn

**For:** a session working in traffic-design. Its maintainer carries this over; city-engine
never writes to a corpus.
**Read against:** traffic-design at `b3f596a7`, the engine's pin:
`maneuver/turn-across-crosswalk.yml`, `interaction/turning-vehicle-pedestrian-conflict.yml`,
`mechanism/pedestrian-head-start.yml` and `behavior/driver-yielding.yml`; city-engine at
`62b8668` and `b067b38` for the instrumentation, `9418a58` and `0422764` for the probe, and `bdaddd7` for
the lane test.
**Status:** draft, not yet carried over. Nothing has been written to traffic-design.

---

city-engine's starter city has walkers on its sidewalks and crossings, and its micro vehicles
give way to them. A vehicle at the end of its lane holds there while anyone is on the half of a
crossing it would drive over, or heading for it. The pack exports nothing on how a pedestrian
changes a turn. The turn-across-a-crosswalk node holds it as `[open]`, and the driver-yielding
node gives rates only at uncontrolled crossings. So the rule is a gameplay default
(`vehicle-yielding-to-walkers`): every driver yields, fully, as long as anyone is there.

Its runs are evidence about the engine, not about any street. Over the first hour, 90% of the
time a vehicle was held for walkers fell on right turns from the kerb lane. Of the vehicles
standing behind a held one, 38% were going straight on. In all, holds and the queues behind
them were about a quarter of the extra time the city's vehicles stood. More than half was
standing at red in the kerb lane: turners held through their green leave a queue, and the queue
waits through the red. Through vehicles in the other lanes stood at red no longer than without
walkers. Permissive left turns lost about a third of what they discharged on their green, and
those left over waited for the next arrow. The through vehicles behind a held turner never
changed lane, but only because the engine routes a through vehicle in the kerb lane on into the
next link's kerb lane and never moves it off that course; that says nothing about real drivers.
So in the engine, what a walker costs traffic is set
almost wholly by how much of a turn's green it takes, which is the quantity the pack does not
hold.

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
