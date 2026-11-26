---
pin: d1f781c450bb02ce3777a6370b135ab19809cad0
status: answered
answered_at: d1f781c450bb02ce3777a6370b135ab19809cad0
---
# Prompt for land-use-activity: give the built environment's VMT effects their elasticities

**For:** a session working in land-use-activity. Its maintainer carries this over;
city-engine never writes to a corpus.
**Read against:** land-use-activity's pack at `5098ad42`, the engine's pin, and its main at
`d7eb0b1`: the pathways `pathway/density-reduces-vmt.yml`,
`pathway/destination-accessibility-reduces-vmt.yml` and `pathway/land-use-mix-reduces-vmt.yml`,
their eight `effect-estimate` nodes, and the findings `finding/ewing-cervero-2010-vmt-elasticities.yml`
and `finding/stevens-2017-meta-regression.yml`.
**Status:** answered at `d1f781c`, the engine's re-pin. Density exports two effects with
elasticities, −0.04 (Ewing and Cervero 2010) and −0.22 (Stevens 2017), neither held as
governing; destination accessibility exports −0.2 against job accessibility by auto, distance
to downtown not exported; land-use mix stays `mixed` with no magnitude. The density and
accessibility probes print them beside the engine's figures from this re-pin, fitted to nothing.

---

The pack exports three effects of the built environment on vehicle miles traveled:
`density-decreases-vmt` and `destination-accessibility-decreases-vmt`, each with the sign
`decrease` at verified, and `land-use-mix-vmt-sign-disputed`, with the sign `mixed` and the
note "−0.09 uncontrolled; +0.03 and +0.11 controlling for self-selection." None gives a
`magnitude`, although the schema has one, `{value, unit, relative, basis}`, and
urban-environment-health's `road-noise-raises-ihd-incidence` uses it. So the engine can say
which way these effects run and not how far. This prompt asks whether the corpus would give
them their elasticities. Nothing here is a claim about cities. It is about what the pack lets
an engine run.

## What the corpus holds

The effect estimates are typed nodes, each linked by `estimate-of` to its pathway:

- density, Ewing and Cervero 2010: "-0.04, weighted average, 9 studies (1 controlling for
  self-selection)";
- density, Stevens 2017: "-0.22, meta-regression controlling for self-selection and
  publication bias";
- destination accessibility, Ewing and Cervero 2010: "-0.22, weighted average, 3 studies" for
  distance to downtown and "-0.2, weighted average, 5 studies" for job accessibility by auto;
- destination accessibility, Stevens 2017: "-0.63" for distance to downtown and "-0.2" for job
  accessibility by auto, each a "meta-regression controlling for self-selection and publication
  bias";
- land-use mix: "-0.09, weighted average, 10 studies (none controlling for self-selection)"
  for Ewing and Cervero 2010, and "0.11" from Stevens 2017's meta-regression.

## What the engine asks

1. Would the engine-pack step give `density-decreases-vmt` and
   `destination-accessibility-decreases-vmt` a `magnitude`: an elasticity, unit `1`, `relative`
   true, with a `basis` naming the measure of density or accessibility it is taken against?
2. Which estimate governs each? The 2010 weighted averages and the 2017 meta-regression differ
   by a factor of five for density. If the corpus holds neither as governing, would it export
   both, as two effects or as one effect with the other in its note? The engine would show
   whichever it uses beside the other, and would not choose between them itself.
3. Destination accessibility has two measures in each study, distance to downtown and job
   accessibility by auto. Which does the exported effect stand for? The engine holds each
   block's floor for work and the drive between its blocks, which is nearer the second than the
   first; a map has no downtown it names.
4. Would `land-use-mix-vmt-sign-disputed` stay as it is, sign `mixed` with the estimates in its
   note? The engine would carry no magnitude for it while the sign is disputed.

An elasticity is about a household's VMT against its own surroundings, holding other things
equal. The engine will not take it as a target for its trip distribution to be fitted to. It
would set it beside what the engine does, labelled as the corpus's, as it now sets the signs.

## Engine evidence

`crates/game/examples/density-vkt-probe.rs` at `0c4e66d6` runs rounds of development on a map
and prints arc elasticities against the dwellings, beside the exported sign. On the starter
city, over six rounds that add 96 dwellings: −0.1577 for vehicle-km a person trip, −0.1116 for
a vehicle trip, and +0.0363 for the blocks' trips' vehicle-km a dwelling, the last pushed up as
floor for work grows. On a larger map with 49 blocks, over seven rounds that add 752 dwellings:
−0.4639, −0.3347 and −0.6491. Each mixes in trips that do not grow, as the probe's doc comment
says. These figures are evidence about the engine and its defaults, not about any city, and
nothing in the engine is fitted to them or to the corpus's estimates.
