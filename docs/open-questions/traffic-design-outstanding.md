# Prompt for traffic-design: what the engine still runs on its own defaults

**For:** a session working in traffic-design. Its maintainer carries this over; city-engine
never writes to a corpus.
**Read against:** traffic-design's pack at `d51c46fb`, the engine's pin, which matches the
corpus's computed pack today.
**Status:** answered in part, read at traffic-design `14f6ff14`, re-pinned at `8f81dc0`. The
Lankershim set exports `free_start_clear_distance`, 60 m, so `micro-free-start-clear-distance` is
retired (item 19). MUTCD pedestrian signal timing exports the walk's floor, 7 s, and the
low-volume 4 s, so `pedestrian-walk-interval` is a selection of `walk_minimum`; the clearance
speed stays a default, the 3.5 ft/s given only in the formulation, and the 2 s buffer is not yet
in the crossings' check (item 11, in part). Webster's set exports the FHWA manual's lost time a
phase, 4 s, and start-up lost time, 2 s, and HCM 2000's lane-group capacity exports a base
saturation headway and its adjustment factors (items 2 and 4); the engine prints both beside
its own in the webster timing probe and keeps meso's lost times and macro's capacity on the meso
curve, so `macro-movement-capacity` becomes a selection. The gap-acceptance model is exported
with the time-dependent M/M/1 delay and two queue factors, not Adams' form, and the engine keeps
its default (item 5, in part). Treiber and Kesting's city-car IDM set is exported and named for
no city, and the engine keeps Lankershim (item 17, in part). Still out: items 1, 3, 6 to 10,
12 to 16, 18 and 20 to 27.

---

This prompt gathers in one place what the engine still needs from traffic-design. Each item
says what the engine runs in place of an answer. That is a gameplay default in
`gameplay-defaults.toml`, labelled as not a corpus claim, or an engine-corpus node. Earlier
prompts are answered, or answered in part; the parts still out are folded in here. Nothing
here is a claim about streets. Engine figures are evidence about the engine.

The items are grouped by how much of the game rests on them, the first most.

## 1. Signals and lost time on the meso tier

The meso tier is a cell transmission model, and no corpus holds one (`meso-model`,
`meso-vehicle-flow-density`). Its lost times are all the engine's own: how much of the amber
counts (`meso-amber`), the start-up lost time (`meso-start-up`, `meso-head-lag`), and the slowing
coming down to a queue and behind one (`meso-stood-slowing`, `meso-approach-slowing`).

1. Does the corpus hold, or would it take in, a network-loading model with a flow–density
   relation for vehicles, such as Daganzo's cell transmission model?
2. Would it export a start-up lost time, an extension of effective green and a deceleration
   lost time as values? Earlier the corpus declined Webster's lost time and saturation flow as
   "site inputs, not values" (the signal-requests decision). The question is whether the HCM's
   defaults for them can be held as defaults, labelled so.
3. Webster's node gives the cycle and no rule for sharing it among phases
   (`webster-green-split`), and says nothing of which hour's flows to time a fixed plan by
   (`webster-design-flows`). Does a source the corpus holds give either?

## 2. Capacity for the macro tier

BPR divides volume by capacity, and the pack exports no capacity for a street, a lane or a
signalized movement (`macro-movement-capacity`). The engine uses meso's curve while a line is
open. The decisions record names HCM node capacity for the macro tier.

4. Would the pack export a saturation flow or lane capacity the macro tier could take, with
   its adjustment factors?

## 3. Giving way within a permissive green

`model/gap-acceptance-queue-delay.yml` holds Adams' delay and its two companions, and the
corpus holds open how far they hold within a permissive green. The pack exports neither the
model nor a fixture. Meso charges Adams' delay by the default `meso-giving-way-delay`.

5. Would the pack export the model, with its bounds, so that the engine's default can become a
   selection?
6. What does the corpus say of gaps in an opposing stream that is a queue just released? A
   rule giving such a turn nothing while the queue discharges would follow the model into a
   span outside its bounds, so the engine keeps it as a trial, off
   (`engine-choice/meso-walker-holds.yml`).
7. How much of the yellow does a permissive left-turner waiting at its line use, and how many
   such turners go? The corpus does not hold it, so a micro rule for it would rest on a gameplay
   default.

## 4. Turns across crosswalks

The pack exports the FHWA conflict-zone occupancy procedure for f_Rpb and f_Lpb, and the macro
tier runs it (`macro-pedestrian-turns`). The parts still out from
[traffic-design-pedestrian-turn-saturation.md](traffic-design-pedestrian-turn-saturation.md):

8. Does the measured occupancy profile over the pedestrian green have the shape the procedure
   assumes, busiest at its start?
9. How far into the turn does a driver wait, how long is one turner held, and what happens
   behind a held turner in a shared lane?
10. How does a walker on the receiving leg's crosswalk change the turn, and how often do drivers
    yield at a signalled crossing? The engine has no corpus model of a vehicle giving way to a
    walker (`vehicle-yielding-to-walkers`, `meso-walker-holds`).

## 5. Pedestrian signal timing and crossing

11. Would the pack export the walk interval (the MUTCD floor and FHWA's 4 to 15 s by volume)
    and the clearance walking speed, which the nodes hold in prose
    (`pedestrian-walk-interval`, `pedestrian-clearance-speed`)?
12. The HCM critical gap for a midblock crossing takes a walking speed Sp the pack does not
    export (`midblock-crossing-speed`). Its node says the HCM computes pedestrian delay from the
    critical gap and the flow, a formula not read (`midblock-crossing-wait`). Would the corpus
    read and export that delay?

## 6. Drivers' choices the pack leaves open

13. Stopping: the GHM set says how a driver who stops brakes, not where drivers choose, and
    whether choices follow x_0 and x_c is held open (`micro-stop-decision-set`). What amber the
    game should use once streets have speed limits rests on it
    (`design-decision/starter-city-amber-is-dilemma-free.yml`).
14. Lane changing: MOBIL's politeness p is held open (`micro-lane-change-politeness`), and the
    pack names neither the symmetric nor the keep-right rules, the latter needing a v_crit the
    pack does not export (`micro-lane-change-rules`). A lane change's duration is held open.
15. Route-driven lane changes on city streets, letting a driver in and dropping back behind a
    queue are outside MOBIL, and the corpus holds them only for motorway off-ramps
    (`micro-lane-change-for-route`, `micro-let-in`, `micro-fall-in`). How hard a turning driver
    brakes to give way is not held either (`micro-give-way-at-b-safe`).
16. Turning speed: nothing the engine can use sets the speed a micro vehicle takes a turn at
    (`design-decision/zero-length-connectors.yml`).

## 7. Vehicles and the IDM on city streets

17. The pack names none of its three IDM sets for city streets, and labels the Lankershim fit
    as not a general urban set (`micro-idm-parameter-set`). Would the corpus name one, or export
    the urban ranges it holds?
18. No corpus exports how a heavy vehicle drives on a city street. The engine borrows the
    on-ramp scenario's 12 m and its desired speed ratio, which were chosen for a freeway run
    (`fleet-heavy-length`, `fleet-heavy-desired-speed-ratio`).
19. The 60 m that makes a start free is named only in the note of
    `free_start_max_acceleration` (`micro-free-start-clear-distance`). Would it be exported as a
    value?

## 8. Walkers

20. The social force model's fluctuations have no amplitude, and borders act through their
    potential alone (`pedestrian-micro-fluctuations`, `pedestrian-walls`). Whether the push's
    lack of a bound holds in denser crowds is held open, so dense crowds stay out of the game
    (`design-decision/walkers-hold-walls.yml`).
21. The time-to-collision law's interaction strength k, its driving relaxation time and any
    bound on its push are not exported (`ttc-interaction-strength`, `ttc-driving-relaxation`,
    `ttc-push-cap`).
22. Pedestrian volumes for a generic city, signal compliance and route choice through a grid
    are not held in a form an engine can load (`pedestrian-arrivals`,
    `pedestrian-signal-compliance`, `pedestrian-route-choice`).

## 9. Smaller points

23. Which PET marks a serious conflict is held open
    (`design-decision/conflict-points-named-by-the-builder.yml`).
24. Which bottleneck condition a design should assume for a given use is held open
    (`divergence/macro-bottleneck-capacity.yml`).
25. The speed-choice node gives mean speeds before and after a cut in the limit, and no share
    of drivers keeping to it (`speed-limit-share`).
26. Whether protected-only phasing, kept apart from protected/permissive, reduces pedestrian
    crashes is held open (`design-decision/starter-city-left-turns-permissive.yml`).
27. In the IDM, whether the authors' code floored the gap, and whether any source the corpus
    holds states it, is held open
    ([traffic-design-three-units.md](traffic-design-three-units.md)).

The engine would take any value into the pack as the corpus's. It would turn the matching
default into a selection, or retire it, and fit nothing to its own runs.
