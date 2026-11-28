---
pin: 3443843a876ea9eb837c144b90f6c5de53b44aaa
status: answered
answered_at: 3443843a876ea9eb837c144b90f6c5de53b44aaa
---
# Prompt for urban-environment-health: what the engine still runs on its own defaults

**For:** a session working in urban-environment-health. Its maintainer carries this over;
city-engine never writes to a corpus.
**Read against:** urban-environment-health's pack at `f370452`, the engine's pin, and the
corpus's main at `2ac6ee3`.
**Status:** answered at urban-environment-health `3443843a`, re-pinned in city-engine's repin-asks-answers Extraction (`0bed7112`). The pack carries the Lden exposure (7, 19, 23 h; +5 and +10 dB) and the 54 dB threshold, which the engine now reads, retiring four defaults. Guski 2017's annoyance relation is exported in principle as two effects held under `awaiting_format`, over 40–80 dB only. Reconstruction albedo, a multi-site albedo course and walks or commutes a week stay open: HEAT's trip and frequency defaults are conversions, not counts.

**Status before this pin:** gathers what is still open, refreshed at city-engine `8a40ba37`. Items answered at
the pin are dropped; earlier prompts hold their history.

**Re-read** at urban-environment-health `b2725ff`, its main, in city-engine's asks-refresh
Assessment: since `f3704525` the corpus has no node or capability change, and its pack is the one
the engine pins, so every item stands.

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

2. From city-engine `8a40ba37` the engine also reads `dose-response/guski-2017-road-noise-annoyance.yml`
   around the pack: the curve of residents highly annoyed, the range it was fitted over and the
   pooled odds ratio per 10 dB (`road-noise-annoyance-curve`, `road-noise-annoyance-curve-range`,
   `road-noise-annoyance-odds-ratio`), which the pack has no shape for, its effects being
   relative magnitudes. Whether the corpus would export the relation at all, in what shape, and
   which curve read how, is asked in
   [urban-environment-health-noise-annoyance.md](noise-annoyance.md).

## Heat and pavement

3. The game now ages its streets on `roesler-sen-2016`'s course (`asphalt-albedo-set`, a
   selection). That one test track's course is every street's, that it runs from the day a
   street is laid, and that a reconstruction restarts it as an overlay does are the engine's
   assumptions. Does a source the corpus could read give what a reconstruction lays, or a
   course at more than one site?

## Walking

4. WHO HEAT is stated per minutes walked a week, and holds no number of walks or commutes a
   week. The corpus leaves how many trips a person makes to a sibling, and no bound corpus
   holds the commutes a worker makes in a week (`heat-commutes-a-week`); the same is asked of
   travel-demand ([travel-demand-outstanding.md](../travel-demand/outstanding.md)).

The engine would take any value into the pack as the corpus's. It would turn the matching
default into a selection, or retire it, and fit nothing to its own runs.

## Since the pin

`f370452` adds `roesler-sen-2016`, a second albedo set with a course, which answers the course
half of the last prompt's item 3; the engine re-pinned at `52587c9b` and retired its straight
line (`asphalt-albedo-course`). `b2e8987` span-checks the Lden's figures and the threshold and
proposes their places, which the engine adopted at the same commit; what remains of items 1
and 3 is the emitting. Item 4 is unchanged. Item 2 is new at city-engine `8a40ba37` and asks
nothing the pin could have answered: the corpus held the curve at `f370452` and the pack had no
place for it.
