# Prompt for urban-environment-health: what the engine still runs on its own defaults

**For:** a session working in urban-environment-health. Its maintainer carries this over;
city-engine never writes to a corpus.
**Read against:** urban-environment-health's pack at `f370452`, the engine's pin, and the
corpus's main at `2ac6ee3`.
**Status:** gathers what is still open, refreshed at city-engine `52587c9b`. Items answered at
the pin are dropped; earlier prompts hold their history.

---

This prompt gathers what the engine still needs from urban-environment-health. Each item names
the gameplay default in `gameplay-defaults.toml` that stands in for an answer. Nothing here is
a claim about health.

## Road noise

1. The decision `lden-and-threshold-shapes` proposed an `exposures` section and an effect's
   `magnitude.threshold`. The engine's schema adopts both as proposed from `52587c9b`, with one
   addition: each period carries a `tier`, as every other value does (`movable` is optional).
   The six figures held under awaiting_format, the 5 dB evening and 10 dB night penalties, the
   day, evening and night from 07.00, 19.00 and 23.00, and the 54 dB threshold, have their
   places now. Would the generator emit them? The engine stands on `lden-evening-penalty`,
   `lden-night-penalty`, `lden-hours` and `road-noise-ihd-threshold` until it does, and its
   binding refuses each default once the pack carries the figure, so they are deleted then.

## Heat and pavement

2. The game now ages its streets on `roesler-sen-2016`'s course (`asphalt-albedo-set`, a
   selection). That one test track's course is every street's, that it runs from the day a
   street is laid, and that a reconstruction restarts it as an overlay does are the engine's
   assumptions. Does a source the corpus could read give what a reconstruction lays, or a
   course at more than one site?

## Walking

3. WHO HEAT is stated per minutes walked a week, and holds no number of walks or commutes a
   week. The corpus leaves how many trips a person makes to a sibling, and no bound corpus
   holds the commutes a worker makes in a week (`heat-commutes-a-week`); the same is asked of
   travel-demand ([travel-demand-outstanding.md](travel-demand-outstanding.md)).

The engine would take any value into the pack as the corpus's. It would turn the matching
default into a selection, or retire it, and fit nothing to its own runs.

## Since the pin

`f370452` adds `roesler-sen-2016`, a second albedo set with a course, which answers the course
half of the last prompt's item 3; the engine re-pinned at `52587c9b` and retired its straight
line (`asphalt-albedo-course`). `b2e8987` span-checks the Lden's figures and the threshold and
proposes their places, which the engine adopted at the same commit; what remains of items 1
and 2 is the emitting. Item 3 is unchanged.
