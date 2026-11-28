---
pin: 5e715720e1d2f27b1090909515286c2ce66a5a9f
status: open
---
# Prompt for traffic-design: what the engine still runs on its own defaults

**For:** a session working in traffic-design. Its maintainer carries this over; city-engine
never writes to a corpus.
**Read against:** traffic-design's pack at `0bd97e7b`, the engine's pin, and the corpus's main
at `8325b005`.
**Status:** this prompt gathers what is still open against traffic-design, refreshed at
city-engine `1ed4ccb4`. Items answered are dropped; earlier prompts hold their history.

**Re-read** at traffic-design `615c32e`, its main, in city-engine's asks-refresh Assessment. Its
pack is byte for byte the one the engine pins at `ee5badb4`, and every item stands but one; the
corpus's main has moved past `8325b005` by epistemic commits as well as operational ones, on speed
choice, lane narrowing, the choker, safety in numbers, road surface, dust storms and footway
gradient. Item 22 is answered in part, in prose and unexported: from `03967ce8`
`behavior/speed-choice.yml` holds that a limit moves speed by a seventh to a third of its cut when
only the sign changes, at inference, and Nevada's school zones a median 0.76 of the cut, at
verified, and it holds open which study separates the sign from the reason for it. Those are
fractions of the cut, not of a driver's excess over the limit, which is what item 22 asks. Item 4 is
answered in part by the queue-delay model now in the pack, as
[giving-way-delay](giving-way-delay.md) records.

**Re-read** at traffic-design `5e715720`, its main, in city-engine's repin-asks-answers Extraction, which re-pins the pack at `7df02bda`. Item 10 is answered (the clearance walking speed exports in ft/s and the engine reads it) and item 11 declined (Sp stays the TCQSM sets'). Item 15's coefficient exports; its bend speeds below 200 m are open. Item 16 is declined for a vehicle type and pc/HV and open for a truck's city driving. Item 22's fall as a share of a driver's excess is open. Items 24 and 25 are answered as open: the IDM sets no braking bound and no held source gives an inflow rule. The rest stand.

---

This prompt gathers in one place what the engine still needs from traffic-design. Each item
says what the engine runs in place of an answer. That is a gameplay default in
`gameplay-defaults.toml`, labelled as not a corpus claim, or an engine-corpus node. Where an
earlier prompt is answered in part, the part still out is folded in here. Two items are held
out of the pack only for a unit; the engine's schema carries ft/s and mph, so those wait on the
corpus's unit table, asked in [traffic-design-fts-export.md](fts-export.md) and
[traffic-design-bend-radius.md](bend-radius.md), and are kept so that each default
is accounted for. Nothing here is a claim
about streets. Engine figures are evidence about the engine.

The items are grouped by how much of the game rests on them, the first most.

## 1. Merges, lane groups and lost time on the meso tier

The meso tier runs traffic-design's cell transmission model (`meso-vehicle-flow-density`), and
departs from it at merges and lane groups (`meso-merge-shares`, `meso-lane-group-diverge`). Its
lost times are the engine's own: how much of the amber counts (`meso-amber`), what a start costs
a vehicle (`meso-start-up`, `meso-head-lag`), and the slowing coming down to a queue and behind
one (`meso-stood-slowing`, `meso-approach-slowing`).

1. The model merges two cells into one by Eq. 7b and gives no p_k, and it holds nothing of lanes
   or lane groups within a cell, so a blocked branch holds the whole cell (Eq. 9b). Does a
   source the corpus holds say how a cell fed by more than two movements shares its room, or how
   far a queue in one lane group holds back the others?
2. Webster's set exports a start-up lost time of 2 s and 4 s a phase, as a signal plan's inputs.
   Still out: a value for the extension of effective green, for which HCM 2000 prints no
   default and the FHWA manual names yellow extension with no value; a deceleration lost time,
   a term in neither source; and what a stop costs each vehicle in a queue, or how far a queue
   falls behind a slow head through its green. The cell transmission model charges none of
   them. Does a source the corpus holds give any of these?
3. Webster's node gives the cycle and no rule for sharing it among phases
   (`webster-green-split`). The pack's HCM 2000 lane-group capacity shares green by equal
   degree of saturation at 0.90, which its appendix says is no standard. Would the corpus say
   whether that allocation is the one to share Webster's cycle by? The HCM analyses the peak
   15-min flow rate, and nothing says which hour's or which junction's flows should time one
   fixed plan run all day (`webster-design-flows`).

## 2. Giving way within a permissive green

`model/gap-acceptance-queue-delay.yml` holds Adams' delay, and the pack exports the model with
the time-dependent M/M/1 delay as its formulation and queue factors for M/M/1 and M/D/1, not
Adams' form. Meso charges Adams' delay by the default `meso-giving-way-delay`.

4. Would the pack export Adams' form, with its bounds? And how far do any of these forms hold
   within a permissive green, which the node holds open?
5. What does the corpus say of gaps in an opposing stream that is a queue just released? The
   exported Fambro model gives turners nothing until the longest opposing queue has cleared,
   and the gap-acceptance node does not show its forms holding within a permissive green, so
   the engine keeps such a rule as a trial, off (`engine-choice/meso-walker-holds.yml`).
6. How much of the yellow does a permissive left-turner waiting at its line use? The pack
   exports two sneakers a cycle and Fambro's floor of 1.6 turns a cycle, and no source the
   corpus holds says how much of the yellow they take, so a micro rule for it would rest on a
   gameplay default.

## 3. Turns across crosswalks

The pack exports the FHWA conflict-zone occupancy procedure for f_Rpb and f_Lpb, and the macro
tier runs it (`macro-pedestrian-turns`). The parts still out from
[traffic-design-pedestrian-turn-saturation.md](pedestrian-turn-saturation.md):

7. Does the measured occupancy profile over the pedestrian green have the shape the procedure
   assumes, busiest at its start? FHWA did not report it, and the corpus's reading of it as
   falling linearly is an inference.
8. How far into the turn does a driver wait, how long is one turner held, and what happens
   behind a held turner in a shared lane?
9. How does a walker on the receiving leg's crosswalk change the turn, and how do drivers give
   way to walkers at a signalled crossing beyond Tel Aviv's yielding rates? The engine has no
   corpus model of a vehicle giving way to a walker (`vehicle-yielding-to-walkers`,
   `meso-walker-holds`).

## 4. Pedestrian signal timing and crossing

10. MUTCD pedestrian signal timing holds its clearance walking speed, 3.5 ft/s, as a parameter
    in ft/s, which the pack leaves out because the corpus's unit table maps no ft/s
    (`pedestrian-clearance-speed`). The engine's schema carries ft/s from `dabc23f0` and the
    binding reads the set's speed in place of the default the day the pack carries it, from
    `67ef622e`; [traffic-design-fts-export.md](fts-export.md) asks for the mapping.
11. The HCM critical gap for a midblock crossing now carries the TCQSM's walking speeds, and the
    game reads the slower set (`midblock-crossing-gap-set`). The node reads the TCQSM's
    unsignalized delay as Adams' delay with the walker as the minor stream, with a 30 s
    impatience threshold, and the pack exports neither, so the engine keeps Adams' delay as its
    own default (`midblock-crossing-wait`). Would the pack export that delay and the threshold?

## 5. Drivers' choices the pack leaves open

12. Stopping: the GHM set says how a driver who stops brakes, not where drivers choose, and
    whether choices follow x_0 and x_c is held open (`micro-stop-decision-set`). What amber the
    game should use once streets have speed limits rests on it
    (`design-decision/starter-city-amber-is-dilemma-free.yml`).
13. Lane changing: MOBIL's politeness p is held open (`micro-lane-change-politeness`). The pack
    now carries the keep-right rules' v_crit, 60 km/h, as the preprint's example, and still
    names neither the symmetric nor the keep-right rules for a city street
    (`micro-lane-change-rules`). A lane change's duration is held only in prose, as the authors'
    simulator's timers.
14. Route-driven lane changes on city streets, letting a driver in and dropping back behind a
    queue are outside MOBIL, and the corpus holds them only for motorway off-ramps
    (`micro-lane-change-for-route`, `micro-let-in`, `micro-fall-in`). How hard a turning driver
    brakes to give way is held only in prose, as the authors' simulator's junction rule, and is
    not exported (`micro-give-way-at-b-safe`).
15. Turning speed: the fastest-path speed-radius model exports its exponent and holds its
    coefficient in mph with R in ft, in prose, so the engine quotes the coefficient as a
    labelled gameplay default and caps the pieces either side of a bend in a street by points
    at the relation's speed (`engine-choice/fastest-path-speed-radius-coefficient.yml`). The
    corpus itself warns that the relation overpredicts on a curve drivers are slowing into,
    and that TTI advises against horizontal-curve equations for a right turn, so nothing yet
    sets the speed a micro vehicle takes a turn at a junction at
    (`design-decision/zero-length-connectors.yml`). The schema lists mph and the binding reads
    the set's coefficient in place of the default the day the pack carries one, from `dc75586c`;
    what keeps it out is a unit that carries R's unit, "mph, with R in ft", asked in
    [traffic-design-bend-radius.md](bend-radius.md) question 1.

## 6. Heavy vehicles on city streets

16. No corpus exports how a heavy vehicle drives on a city street; Treiber and Kesting's only
    truck column is for freeways, and the authors' simulator's trucks are held only in prose. The engine borrows the on-ramp scenario's 12 m and its
    desired speed ratio, which were chosen for a freeway run (`fleet-heavy-length`,
    `fleet-heavy-desired-speed-ratio`).
    **Measured at `c07d2129`.** The thirteen figures the corpus holds in prose, the freeway
    column, the time gap of the order of 2 s, the simulator's T × 1.1 and a × 0.8 with its 10 m
    city truck, Kentucky's 4.42 and 2.19 s saturation headways and the 19.8 m semitrailer with
    its 0.57 m/s², are read around the pack as gameplay defaults with their spans, and the
    `heavy-driver-probe` example reads the game's heavy vehicle beside five drivers built from
    them: 1.40 of a car at its position in a placed queue, 1.34 to 1.79 for the drivers that keep
    the car set's acceleration, 4.76 and 4.97 for the column's, where Kentucky's truck is 2.02.
    The 12 m and the 0.667 stand; what a city truck's acceleration is, and a vehicle type the
    pack could export, are asked in [traffic-design-heavy-driver.md](heavy-driver.md).
    The two things the probe found about the engine itself, the observer's second head and a
    lane change under a rear hanging back over the junction, are fixed at `76b83c7a`: a lane is
    single file to its end, a car behind a head belongs to its queue, and no conformance
    outcome moved.

## 7. Walkers

17. The social force model's fluctuations have no amplitude, and borders act through their
    potential alone (`pedestrian-micro-fluctuations`, `pedestrian-walls`). Whether the push's
    lack of a bound holds in denser crowds is held open, so dense crowds stay out of the game
    (`design-decision/walkers-hold-walls.yml`).
18. The time-to-collision law's interaction strength k is held at 1.5 in arbitrary units and
    not exported, and its driving relaxation time and any bound on its push are not held
    (`ttc-interaction-strength`, `ttc-driving-relaxation`, `ttc-push-cap`).
19. Pedestrian volumes for a generic city, signal compliance and route choice through a grid
    are not held in a form an engine can load (`pedestrian-arrivals`,
    `pedestrian-signal-compliance`, `pedestrian-route-choice`).

## 8. Smaller points

20. Which PET marks a serious conflict is not held
    (`design-decision/conflict-points-named-by-the-builder.yml`).
21. Which bottleneck condition a design should assume for a given use is not held beyond
    Seyfried's flows (`divergence/macro-bottleneck-capacity.yml`).
22. The corpus now holds DfT's free-flow compliance, 76% of cars over a 20 mph limit on
    through routes, a share of drivers over a limit. The engine needs a different quantity: how
    far a driver's chosen speed falls when a limit is set below it, which it takes as 40% of the
    excess (`speed-limit-share`). Does a source the corpus holds give that, or the speed
    distribution above a limit from which it could be read?
23. Chen, Chen and Ewing's abstract gives protected-only phasing fewer pedestrian crashes in New
    York, offset by overtaking crashes, with no size
    (`design-decision/starter-city-left-turns-permissive.yml`). How large is the effect, and does
    it hold outside a city that bans right turn on red?
24. The IDM node writes the model's acceleration with no bound and calls it collision-free, and
    holds the authors' 2026 simulator flooring the gap in the interaction term at s0 and
    clipping the result at −18 m/s² as a demonstrator's code.
    Whether the model as published bounds its deceleration, and whether a stand short of the
    jam distance is meant to ask a(s0/s)², is not held. The engine clips nothing and logs the
    ask and the applied apart from `e4b4b11f`; the merge probe at `373d2b60` reads the
    heavy-driver probe's 1.8e4 m/s² peak as that ask of a car standing 0.044 m short of a red
    line, never applied (`traffic-design-idm-deceleration-bound.md`).
25. The corpus holds no node on bringing a vehicle onto a modelled road at its boundary: the
    speed it enters at, the gap it needs, or the test a follower is held to. MOBIL's b_safe
    holds for a lane change. The engine's lens refuses an insert on a kinematic test, even
    braking at b, and the braking-peak probe at `dcfcfce8` reads the one 115 m/s² ask of a
    moving car as an insert that test passed (`traffic-design-vehicle-insertion.md`).

The engine would take any value into the pack as the corpus's. It would turn the matching
default into a selection, or retire it, and fit nothing to its own runs.

## Since the pin

city-engine re-pinned traffic-design at `0bd97e7b` (city-engine `f9b44eba`). That pin takes in
the engine-pack-crossing-delay-and-shares phase (`459ff088`). The critical gap's walking speed
now comes from the pack, so `midblock-crossing-speed` retires for a selection between the two
TCQSM sets, and the 18 m street's gap goes from 19.8 to 21.0 s. The phase's readings of the
crossing delay, DfT's compliance and Chen 2015 are held in nodes. The engine's gap texts now
cite them (`8f32dc12`), and items 11, 22 and 23 above say what remains. Since the pin, main has
moved only by operational commits. Item 16 is measured at `c07d2129`: the pin exports no vehicle
type, and the thirteen truck figures its IDM node and its tractor-semitrailer node hold in prose
reach the engine around the pack, as comparators nothing in play reads. The braking peak that
probe printed is read at `373d2b60`: item 24 says what it is and what the corpus is asked.
