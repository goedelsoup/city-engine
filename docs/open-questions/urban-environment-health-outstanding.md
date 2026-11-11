# Prompt for urban-environment-health: what the engine still runs on its own defaults

**For:** a session working in urban-environment-health. Its maintainer carries this over;
city-engine never writes to a corpus.
**Read against:** urban-environment-health's pack at `5ad1102`, the engine's pin, and the
corpus's main at `f7137b4`.
**Status:** gathers what is still open, refreshed at city-engine `3503c53a`. Items answered at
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
   engine quotes them around it as unexported (`lden-evening-penalty`, `lden-night-penalty`,
   `lden-hours`). Would the pack carry them?
2. The effect's threshold, 54 dB, is given only in words in the magnitude's basis
   (`road-noise-ihd-threshold`). Would it be exported as a value?

## Heat and pavement

3. Asphalt's reflectance is exported at the start, at seven years and aged, and the seven years
   as a value, and the set's context holds that an asphalt-concrete resurfacing starts again at
   the fresh value. It holds no course between, and calls the straight line a reader's
   assumption, so the line and the hold are the engine's (`asphalt-albedo-course`), as is the
   restart on a reconstruction. Does a source the corpus could read give a course, or what a
   reconstruction lays?

## Walking

4. WHO HEAT is stated per minutes walked a week, and holds no number of walks or commutes a
   week. The corpus leaves how many trips a person makes to a sibling, and no bound corpus
   holds the commutes a worker makes in a week (`heat-commutes-a-week`); the same is asked of
   travel-demand ([travel-demand-outstanding.md](travel-demand-outstanding.md)).

The engine would take any value into the pack as the corpus's. It would turn the matching
default into a selection, or retire it, and fit nothing to its own runs.

## Since the pin

`f7137b4` settles the phase asphalt-albedo-course, which answers half of item 3. Its context on
the epa-2012 set, carried into the pack at `5ad1102`, holds that no course is held, that an
asphalt-concrete resurfacing restarts at the fresh value, and that a chip seal does not. The
engine re-pinned at `3503c53a`, taking the resurfacing restart as the pack's, and quoting the
exposure node's hours in `lden-hours` as unexported. Items 1, 2 and 4 are unchanged.
