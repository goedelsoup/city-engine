# Prompt for urban-environment-health: what the engine still runs on its own defaults

**For:** a session working in urban-environment-health. Its maintainer carries this over;
city-engine never writes to a corpus.
**Read against:** urban-environment-health's pack at `2d04b46`, the engine's pin, which matches
the corpus's computed pack today.
**Status:** answered in part, read at urban-environment-health `0362e2c`, re-pinned at
`ef6c1c9`. The pack exports asphalt's `seven_year_age`, 7 yr, so `asphalt-albedo-aged-years` is
retired (item 6, in part). Tier-1's context names the tier: vehicle-km disaggregated by speed go
to Tier 2, which the engine's are, so `emission-non-exhaust-pm25-set` is retired (item 3).
CNOSSOS's eu-2021 is now said to be category 1, light motor vehicles, and the Tier 2 factors the
medium ICE car (item 1, in part). Still out: the Lden hours, which the exposure node holds and
the pack does not, the penalties and the threshold, which wait on the pack's format (items 4
and 5); asphalt's course and resurfacing (6); and commutes a week, which the corpus leaves to a
sibling (7).

---

This prompt gathers what the engine still needs from urban-environment-health. Each item names
the gameplay default in `gameplay-defaults.toml` that stands in for an answer. Earlier prompts
are answered but for the parts folded in here. Nothing here is a claim about health.

## Emissions

1. CNOSSOS's A_R and B_R are left out as unstated in unit, and which car the `tier-2` set is
   for is not said
   ([urban-environment-health-pack-requests.md](urban-environment-health-pack-requests.md)).
2. The Tier 2 speed slope nodes still write their unit as unstated. The capability maps them
   to `1/(km/h)` from the nodes' own sentence, at inference
   ([urban-environment-health-speed-slope-unit.md](urban-environment-health-speed-slope-unit.md)).
3. The non-exhaust PM2.5 source term ships Tier 1 and Tier 2 and names neither
   (`emission-non-exhaust-pm25-set`). The game runs Tier 2.

## Road noise

4. The pack names `road-traffic-noise-lden` only as the cause of
   `road-noise-raises-ihd-incidence` and exports none of the exposure node's figures, so the
   evening and night penalties are the engine's (`lden-evening-penalty`,
   `lden-night-penalty`). No node says at which hours the day, evening and night begin
   (`lden-hours`).
5. The effect's threshold is given only in words in the magnitude's basis
   (`road-noise-ihd-threshold`). Would it be exported as a value?

## Heat and pavement

6. Asphalt's reflectance is exported at the start and at seven years, and the seven years only
   in the parameter's name (`asphalt-albedo-aged-years`). No course between is held, and no
   corpus says what a resurfacing does to it (`asphalt-albedo-course`).

## Walking

7. WHO HEAT is stated per minutes walked a week. No bound corpus holds the commutes a worker
   makes in a week (`heat-commutes-a-week`); the same is asked of travel-demand.

The engine would take any value into the pack as the corpus's. It would turn the matching
default into a selection, or retire it, and fit nothing to its own runs.
