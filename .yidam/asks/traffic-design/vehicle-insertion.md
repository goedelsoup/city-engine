---
pin: 7df02bdad0414150cc0df77eea7a03c457bb75dc
status: answered
answered_at: 7df02bdad0414150cc0df77eea7a03c457bb75dc
---
# Prompt for traffic-design: what test puts a vehicle onto a lane ahead of a follower

**For:** a session working in traffic-design. Its maintainer carries this over; city-engine
never writes to a corpus.
**Read against:** traffic-design at `0bd97e7b`, the engine's pin: `model/intelligent-driver-model.yml`,
`model/mobil-lane-changing.yml` and its b_safe parameter, and
`finding/mobil-onramp-lane-changing-rate.yml`.
**Status:** answered at traffic-design `7df02bda`, re-pinned in city-engine's repin-asks-answers Extraction (`0bed7112`): open. `model/mobil-lane-changing.yml` states MOBIL's safety criterion for the target-lane follower and nothing else, so whether an insertion should meet it is open, and `model/intelligent-driver-model.yml` says no held source gives an inflow rule. The engine keeps refusing an insert by even braking.

**Status before this pin:** drafted in city-engine's one-step-braking-peak Assessment, from main at
`d3e466cb`. Not yet carried over.

**Re-read** at traffic-design `615c32e`, its main, in city-engine's asks-refresh Assessment: its
pack is byte for byte the one the engine pins at `ee5badb4`, and no node this draft names changed
since `0bd97e7b`, so its three questions stand: no insertion node has been added, and MOBIL's b_safe
of 4 m/s² is the only bound exported. Not yet carried over.

---

city-engine runs the IDM on a micro tier, a lens over part of the city, and puts vehicles onto
a lane's start where the coarser tier's traffic enters the lens. Nothing here is a claim about
drivers. It is about what a model of a placed vehicle asks of the vehicle behind it, and what
the corpus says about placing one.

## What the corpus already says

The IDM node gives the desired gap "s* = s0 + s1·√(v/v0) + T·v + v·Δv / (2√(a·b))" and calls
the model "collision-free", at `[verified]`. The MOBIL node's safety criterion asks that a lane
change not make the new follower brake harder than b_safe, 4 m/s², reckoned on the layout after
the change, at `[verified]`; its on-ramp finding reads merges onto a main road under that
criterion and Δa_th. The corpus holds no node on bringing a vehicle onto a modelled road at its
boundary: the speed it enters at, the gap it needs, or the test a vehicle already there is held
to. Its nodes on cut-ins read collisions after lane changes and say nothing of vehicles placed or
inserted.

## What the engine found

The engine inserts a vehicle at a lane's start if the gap ahead exceeds s0. It sets the speed to
the least of the equilibrium speed for that gap, what it can brake to its leader within the gap
less s0, and the lane's limit. It then refuses the insert only if a vehicle on a lane before it
is within s0 of the new one, or could not brake evenly at b to its speed within the gap less s0.
That test is kinematic. It does not ask what the IDM asks of the follower.

Under the authors' simulator's heavy rule (T × 1.1, a × 0.8, 10 m), city-engine's braking-peak
probe at `dcfcfce8` traces the run's hardest braking to one such insert. A car was 10.31 m short
of its line at 16.09 m/s as the line turned amber, too close to stop, so it went on. The lens
put a car onto the lane past the line at 13.95 m/s, its rear 5.31 m ahead of the first car's
front. Closing 2.14 m/s within 2.33 m evenly needs 0.99 m/s², so the test passed it. The IDM's
desired gap at 16 m/s is near 33 m, and it asked the follower 115 m/s² for one 0.05 s step. The
engine bounds no ask, so the car applied it, falling to 10.34 m/s, and then followed at that
speed through the amber.

Over twenty minutes under six drivers, 20 to 40 inserts a run have a vehicle routed in behind
them. At most three of them ask the follower over 4 m/s², and this is the only ask over 8. Two
inserts under other drivers, read the same way, would ask 437 m/s² of a follower 0.28 m behind.
In both, the follower stood at its own red line, and the engine's lane change, which put the new
vehicle there, rightly read that follower as held. Neither is an ask the engine made.

## The questions

1. Does a source the corpus holds give a rule for bringing a vehicle onto a modelled road at
   its boundary? That would be the speed it enters at and the gap it needs, as the IDM's
   authors' simulator or another microscopic simulator places inflow. If one does, a node with
   its span would let the engine test inserts as the source does.
2. Is MOBIL's safety criterion the test a placed vehicle should meet: the follower's IDM ask on
   the layout after the insert no harsher than b_safe? The on-ramp finding reads merges, which
   are a vehicle coming onto a lane ahead of a follower. Does the corpus read that criterion as
   holding for any vehicle that comes onto a lane, or only for a change of lane by the driver's
   choice?
3. Is a one-step ask of 115 m/s² under a cut-in a known reading of the IDM? The node's
   "collision-free" rests on an unbounded ask. Does a source the corpus holds say what the model
   does when a leader appears closer than the desired gap, for any reason, and whether the ask
   is meant to be met or bounded? This is a sibling of the deceleration-bound draft's first
   question, for a moving vehicle where that draft reads a stand.

The engine would take any rule into the pack as the corpus's, and read b_safe for inserts only
if the corpus reads it so. Until then the engine keeps its kinematic test, and this insert stays
in its record as the one step it asks over 100 m/s² of a moving vehicle.
