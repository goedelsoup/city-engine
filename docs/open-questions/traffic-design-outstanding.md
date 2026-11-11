# Prompt for traffic-design: what the engine still runs on its own defaults

**For:** a session working in traffic-design. Its maintainer carries this over; city-engine
never writes to a corpus.
**Read against:** traffic-design's pack at `14f6ff14`, the engine's pin, and the corpus's main
at `35c53464`.
**Status:** this prompt gathers what is still open against traffic-design, refreshed at
city-engine `b1993c83`. Items answered are dropped; earlier prompts hold their history.

---

This prompt gathers in one place what the engine still needs from traffic-design. Each item
says what the engine runs in place of an answer. That is a gameplay default in
`gameplay-defaults.toml`, labelled as not a corpus claim, or an engine-corpus node. Where an
earlier prompt is answered in part, the part still out is folded in here. Three items are held
out of the pack only for a unit the engine's schema does not yet carry, ft/s or mph; those wait
on the engine, and are kept so that each default is accounted for. Nothing here is a claim
about streets. Engine figures are evidence about the engine.

The items are grouped by how much of the game rests on them, the first most.

## 1. Signals and lost time on the meso tier

The meso tier is a cell transmission model, and no corpus holds one (`meso-model`,
`meso-vehicle-flow-density`). Its lost times are the engine's own: how much of the amber counts
(`meso-amber`), what a start costs a vehicle (`meso-start-up`, `meso-head-lag`), and the slowing
coming down to a queue and behind one (`meso-stood-slowing`, `meso-approach-slowing`).

1. Would the corpus take in a network-loading model with a flow–density relation for vehicles,
   such as Daganzo's cell transmission model? It holds no such node and has read no source
   for one.
2. Webster's set exports a start-up lost time of 2 s and 4 s a phase, as a signal plan's inputs.
   Still out: a value for the extension of effective green, for which HCM 2000 prints no
   default and the FHWA manual names yellow extension with no value; a deceleration lost time,
   a term in neither source; and what a stop costs each vehicle in a queue, or how far a queue
   falls behind a slow head through its green. Does a source the corpus holds give any of
   these?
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
[traffic-design-pedestrian-turn-saturation.md](traffic-design-pedestrian-turn-saturation.md):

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

10. MUTCD pedestrian signal timing gives its clearance walking speed, 3.5 ft/s, only in the
    formulation (`pedestrian-clearance-speed`). The corpus keeps it out until the engine's
    schema carries ft/s, which it does not yet; nothing more is asked of the corpus here.
11. The HCM critical gap for a midblock crossing takes a walking speed Sp, held at 4 ft/s and
    kept out for the same unit (`midblock-crossing-speed`). The HCM's pedestrian delay is in
    its Chapter 18, which the corpus has not read (`midblock-crossing-wait`). Would the corpus
    read and export that delay?

## 5. Drivers' choices the pack leaves open

12. Stopping: the GHM set says how a driver who stops brakes, not where drivers choose, and
    whether choices follow x_0 and x_c is held open (`micro-stop-decision-set`). What amber the
    game should use once streets have speed limits rests on it
    (`design-decision/starter-city-amber-is-dilemma-free.yml`).
13. Lane changing: MOBIL's politeness p is held open (`micro-lane-change-politeness`), and the
    pack names neither the symmetric nor the keep-right rules, the latter needing a v_crit no
    source states (`micro-lane-change-rules`). A lane change's duration is not stated either.
14. Route-driven lane changes on city streets, letting a driver in and dropping back behind a
    queue are outside MOBIL, and the corpus holds them only for motorway off-ramps
    (`micro-lane-change-for-route`, `micro-let-in`, `micro-fall-in`). How hard a turning driver
    brakes to give way is not held either (`micro-give-way-at-b-safe`).
15. Turning speed: the fastest-path speed-radius model is held in mph with R in ft, and kept
    out for its unit, so nothing sets the speed a micro vehicle takes a turn at
    (`design-decision/zero-length-connectors.yml`). Like item 10, it waits on the schema.

## 6. Heavy vehicles on city streets

16. No corpus exports how a heavy vehicle drives on a city street; Treiber and Kesting's only
    truck column is for freeways. The engine borrows the on-ramp scenario's 12 m and its
    desired speed ratio, which were chosen for a freeway run (`fleet-heavy-length`,
    `fleet-heavy-desired-speed-ratio`).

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
22. The corpus holds mean speeds before and after a cut in the limit, and the 85th percentile
    against the posted limit, and no share of drivers keeping to a limit set below the speed
    they would choose (`speed-limit-share`).
23. Whether protected-only phasing, kept apart from protected/permissive, reduces pedestrian
    crashes is not held (`design-decision/starter-city-left-turns-permissive.yml`).
24. In the IDM, whether the authors' code floored the gap is held open; the source states no
    floor on s* ([traffic-design-three-units.md](traffic-design-three-units.md)).

The engine would take any value into the pack as the corpus's. It would turn the matching
default into a selection, or retire it, and fit nothing to its own runs.

## Since the pin

traffic-design's main has moved from `14f6ff14` to `35c53464`, and nothing in the move answers
or speaks to an item above. The commits are operational and a merge: `df29674a` recomputes the
engine pack at `14f6ff14`, and the pack it writes is byte-identical to the engine's copy;
`652872e1` and `fd41a742` re-run idm-ring and ngsim-arterial; `6dc12f90` and `35c53464` refresh
REGEN blocks; and `61022e91` merges the engine-pack-outstanding phase, whose decision is
unchanged since the pin. No corpus node and no decision differs between the two. No re-pin is
called for.
