---
pin: 7df02bdad0414150cc0df77eea7a03c457bb75dc
status: answered
answered_at: 7df02bdad0414150cc0df77eea7a03c457bb75dc
---
# Prompt for traffic-design: the turn a vehicle makes at a street's end, and the room it needs

**For:** a session working in traffic-design. Its maintainer carries this over; city-engine
never writes to a corpus.
**Read against:** traffic-design at `0bd97e7b`, the engine's pin.
**Status:** answered at traffic-design `7df02bda`, re-pinned in city-engine's repin-asks-answers Extraction (`0bed7112`): open. `maneuver/u-turn.yml` says the U-turn held crosses an opposing stream, and a turn at a street's end is a different manoeuvre no held source observes, so the room it needs is open and no maneuver kind is added. The engine's default stands.

**Status before this pin:** open. The engine turns a vehicle back at a cul-de-sac's head on a radius of 6 m,
the gameplay default `cul-de-sac-radius`, gap kind absent, and caps the street's last piece
out and back at the fastest-path relation's speed at that radius, 4.62 m/s; a walker turns
round on the sidewalk.

**Re-read** at traffic-design `615c32e`, its main, in city-engine's asks-refresh Assessment: its
pack is byte for byte the one the engine pins at `ee5badb4`, and no node this draft names changed
since `0bd97e7b`, so its three questions stand: no turning-head node has been added, and the U-turn
still carries the left-turn maneuver kind. Not yet carried over.

---

From city-engine `69a55cc2` a street built or founded by points may end within a block, as a
cul-de-sac: its end is a junction of one leg where every lane in runs on into the lane out,
the plan's bend of π, and both its kerbs face the block it lies in, which stays one block with
the street's two kerbs among its own. The head needs a street's width and two sidewalks, 24 m
on the starter city, between it and the streets round the block, so that the kerb round the
head and the building line round that have room, and a street that would end in the band
round the grid, on nothing, is still refused. The engine figures below are evidence about the
engine. They are not evidence about streets or drivers, and they are not offered as claims for
this corpus.

**What the engine finds** (`cargo run --release -p game --example cul-de-sac-probe`, at
city-engine `3570e579`). At 6 m the −0.02 set of the fastest-path relation, V = 2.3940
R^0.3673 m/s, gives 4.62 m/s, 16.6 km/h, and a half circle at that speed takes 4.1 s. A spur
60 m up from the first row's street into the starter city's south-west block makes the block
seven kerbs of four, each a seventh of its trips, carries 195 vehicles a day out to the head
and 198 back, adds one intersection, the T at its mouth, and none at the head, and moves the
day's vehicle trips from 42,122 to 42,118 and its vehicle-km from 155,411 to 155,385; the
walkway gains eight nodes and no end, the two sidewalks meeting round the head. Cross Lane
ended at [640, 400], short of Hill Street, leaves the free city three blocks instead of four, one
intersection fewer, 851 vehicles a day out to the head and 855 back, and the busiest hour's
mean drive between blocks 41.8 s instead of 43.4. The 6 m is the engine's: a sweep of 12 m
across lies between the 7 m from the inner lane to the inner lane and the 14 m from outer to
outer across an 18 m street, and the relation it is read through is a roundabout design
relation whose corpus says it overpredicts on a curve drivers are slowing into.

Since city-engine `9257b845` the engine splits a block's trips over its kerbs by frontage, so the
spur's 60 m kerbs take a tenth of the block's trips each and its piece out carries 137 vehicles
a day and its piece back 139, and Cross Lane's head 897 and 901. The question does not turn on
these.

**What the corpus already holds, at the pin.**

- `maneuver/u-turn.yml`: "A vehicle reversing its direction of travel in one forward sweep,
  crossing the opposing lanes to join them" [inference], and that it "takes longer to clear
  the road" than a far-side turn [inference]; STATS19 2021–2025 counts, 5,287 injury
  collisions with a U-turning vehicle, 56.3% of them "Not at junction or within 20 metres",
  41.8% with a motorcycle as the other vehicle, 25.7% killing or seriously injuring someone,
  taxis the turner in 6.5%; no time, speed, radius or width for the sweep. The node is filed
  under `maneuver_kind: left-turn` for want of a U-turn kind.
- `design-parameter/corner-radius.yml`: a kerb return of 1.5 to 15 m, a corner's; and
  `mechanism/corner-radius-turning-speed.yml` with `finding/tti-0-4365-4-turn-speed-radius.yml`
  on turning speed rising with radius in a right-turn lane.
- `model/fastest-path-speed-radius.yml`: the relation the engine reads the cap from, exported
  at fidelity macro with the warning already quoted in
  [the bend radius draft](bend-radius.md).
- No node on a cul-de-sac, a turning head, a dead end or a turning circle: nothing on the
  width a vehicle needs to turn back in, the time it takes, or whether it turns in one sweep
  or in three.

**Questions:**

1. Does the corpus hold, or can it hold, the room a vehicle needs to turn back at a street's
   end — a turning circle or a head's least width, with the design vehicle it is sized for —
   and the time such a turn takes? The engine's 6 m radius and 4.1 s are a gameplay default
   until it does.
2. Is the U-turn node's "one forward sweep" the manoeuvre at a dead end, where there is no
   opposing lane to cross, or does a vehicle there turn in three? If the corpus can say which,
   the engine's head would follow it; today every vehicle sweeps round in one.
3. Can the U-turn have its own `maneuver_kind`, so that a sweep at a street's end and a turn
   across oncoming traffic are not one class? The engine's plan already tells its one-leg
   junction from its turns by the legs, and reads nothing from the kind.

Until these are answered the engine turns a vehicle back at 6 m and 4.62 m/s, as gameplay
defaults, labelled, and counts the head no intersection.
