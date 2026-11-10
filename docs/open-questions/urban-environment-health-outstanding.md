# Prompt for urban-environment-health: what the engine still runs on its own defaults

**For:** a session working in urban-environment-health. Its maintainer carries this over;
city-engine never writes to a corpus.
**Read against:** urban-environment-health's pack at `0362e2c`, the engine's pin, and the
corpus's main at `0d7e454`.
**Status:** gathers what is still open, refreshed at city-engine `b1993c83`. Items answered at
the pin are dropped; earlier prompts hold their history.

---

This prompt gathers what the engine still needs from urban-environment-health. Each item names
the gameplay default in `gameplay-defaults.toml` that stands in for an answer. Nothing here is
a claim about health.

## Road noise

1. The exposure node `road-traffic-noise-lden` holds the 5 dB evening and 10 dB night
   penalties, and Annex I's default hours, the day from 07.00, the evening from 19.00 and the
   night from 23.00, which a Member State may move. The pack names the exposure only as the
   cause of `road-noise-raises-ihd-incidence` and exports none of the node's figures, so the
   engine reads them around it (`lden-evening-penalty`, `lden-night-penalty`, `lden-hours`).
   Would the pack carry them?
2. The effect's threshold, 54 dB, is given only in words in the magnitude's basis
   (`road-noise-ihd-threshold`). Would it be exported as a value?

## Heat and pavement

3. Asphalt's reflectance is exported at the start, at seven years and aged, and the seven years
   as a value. The source term holds no course between and nothing on what a resurfacing does
   to a street's reflectance, so the straight line and the restart at the initial value are
   the engine's (`asphalt-albedo-course`). Does a source the corpus could read give either?

## Walking

4. WHO HEAT is stated per minutes walked a week, and holds no number of walks or commutes a
   week. The corpus leaves how many trips a person makes to a sibling, and no bound corpus
   holds the commutes a worker makes in a week (`heat-commutes-a-week`); the same is asked of
   travel-demand ([travel-demand-outstanding.md](travel-demand-outstanding.md)).

The engine would take any value into the pack as the corpus's. It would turn the matching
default into a selection, or retire it, and fit nothing to its own runs.

## Since the pin

Nothing on main since `0362e2c` answers an item; main's computed pack is byte-for-byte the
engine's copy, so there is nothing to re-pin for.

- `5dc8ab5` recomputes the engine pack at `0362e2c`, the pack the engine already holds.
- `0d7e454` settles the phase engine-defaults-answered, whose work lies before the pin. Its
  subject speaks to items 1, 2 and 4 and answers none: "the noise threshold and Lden figures
  wait on the pack format, commutes on a sibling".
