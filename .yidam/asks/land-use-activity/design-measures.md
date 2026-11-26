---
pin: f4f05c166a0634ce2c498c65bf36d394911637d1
status: answered
answered_at: f4f05c166a0634ce2c498c65bf36d394911637d1
---
# Prompt for land-use-activity: design's effects, and what Clifton's Model I is for

**For:** a session working in land-use-activity. Its maintainer carries this over;
city-engine never writes to a corpus.
**Read against:** land-use-activity's pack at `f966ab04`, the engine's pin: the model
`model/clifton-2015-urban-context-adjustment.yml` and its parameter set `model-i`, the
parameter nodes `parameter/clifton-2015-urban-context-adjustment-model-i-beta-0.yml` to
`-beta-3-intersection-density.yml`, the dimension `built-environment-dimension/design.yml`
and the finding `finding/ewing-cervero-2010-vmt-elasticities.yml`.
**Status:** answered at `e9ee8a9b`, the engine's re-pin at land-use-activity's `f4f05c1`
(its phase `design-effects`, settled at `42eb3f5`). The pack exports design's effects: on vehicle-miles
traveled by sign and at −0.12 (Ewing and Cervero 2010) and −0.14 (Stevens 2017), two estimates
neither held as governing, as density's are; on walking at 0.39, with a basis saying the
measure pools walk trip counts with the probability or share of walking. The model node now
says Clifton's models apply only to ITE's 5 to 6 p.m. rate at LU 851, 925 and 932 within each
measure's range, that β0 to β3 are what is applied, and that the standardized coefficient ranks
the measures and adjusts nothing; its coefficients stay unexported on the area unit, as before.
Neither source says what counts as an intersection: the design node holds whether a count of
junctions of three or more legs matches what the studies counted as `[open]`, so nothing typed
goes out and `intersection-legs` stays a gameplay default, now on that open claim. The engine
retired `design-vmt-elasticity` and `design-walking-elasticity`, reads the pack's effects, and
the probe prints them beside its own, fitted to nothing; `design-buffer-radius` stays, the
buffer still unexported.

---

The engine's plan for free geometries named a seventh phase in which intersections per area
around each block would adjust ITE's rates by Clifton's Model I, as a trial. Reading the pack
and the corpus at `f966ab04` stopped it:

- The pack exports one parameter of Model I, `beta_std_intersection_density` = −0.117, and the
  corpus's own parameter node says it "compares the measure's weight in the adjustment with the
  other eight models' and is not applied on its own; Model I's β0 to β3 are the coefficients
  that are." Those four are held in their own nodes and not exported.
- Model I adjusts a weekday p.m. peak-hour rate, 5 to 6 p.m., at convenience markets (LU 851),
  restaurants (925) and drinking places (932) in Portland, over 78 sites, and the β3 node says
  the model may not be valid outside the measure's range there, 0.01 to 0.56 intersections an
  acre. The game's land uses are housing, offices, industry and a shopping centre at weekday
  daily rates: none of Clifton's, at none of its hours.

So the engine built the measure and not the adjustment. It counts a junction of three or more
legs within half a mile of each block's centre, clipped to the city's extent, and reports it
beside the day's driving and walking (`--example design-measures-probe`). Three questions
would let it do more, or do this on the corpus's terms:

1. **Export the design dimension's effects.** `built-environment-dimension/design.yml` holds
   Ewing and Cervero's elasticities to intersection density, −0.12 of VMT over six studies and
   0.39 of walking over seven, both `[verified]`, and the pack's eight effects carry none from
   design. An `effect` from `built-environment-dimension/design.yml` on
   `activity-measure/vehicle-miles-traveled.yml` with its magnitude, and one on walking if the
   corpus holds walking as an activity measure, would let the engine retire the two defaults
   and print the pack's figures beside its own. The engine fits nothing to them either way.
2. **What is Model I for, in an engine?** If the corpus means Model I to be applied, export its
   β0 to β3 with the adjustment's unit and the buffer, and say which land uses and hour it
   adjusts, so an engine can refuse it elsewhere. If it is held only as a published model,
   compared and not applied, a line on the model node saying so would close this item; the
   standardized coefficient alone exports a number nothing can use.
3. **What counts as an intersection?** The design node operationalizes design as intersections
   per unit area or the share that are four-way, and Clifton counts intersections an acre.
   Neither says whether a bend, a dead end or a street's end at a city's edge is one. The engine
   counts three or more legs (`intersection-legs`), its own choice; a corpus statement, even
   that the sources leave it open, would be read in its place.

The engine would take any of these into the pack as the corpus's, retire the matching defaults,
and fit nothing to its own runs. Nothing here is a claim about cities.
