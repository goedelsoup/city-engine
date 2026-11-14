# Prompt for land-use-activity: what the engine still runs on its own defaults

**For:** a session working in land-use-activity. Its maintainer carries this over;
city-engine never writes to a corpus.
**Read against:** land-use-activity's pack at `f966ab04`, the engine's pin, and the corpus's
main at `84838be`.
**Status:** this prompt gathers what is still open, refreshed at city-engine `4f50476f`.
Answered items are dropped; the earlier prompts hold their history.

---

This prompt gathers what the engine still needs from land-use-activity. Each item names the
gameplay default in `gameplay-defaults.toml` that stands in for an answer, where there is one.
Nothing here is a claim about land use.

## When trips come in the day

1. The pack exports two models of when trips come, ITE's shares at a site's driveways and the
   NTS start times, and names neither (`macro-demand-profile`). Does the corpus hold either as
   the one for a generic city's weekday?

## Smaller points

2. Clifton's parameter nodes still write "vehicles per 1000 sq. ft. area" after the rates were
   revised to gross floor area ([land-use-activity-area-units.md](land-use-activity-area-units.md)).
3. Answered at the re-pin `e9ee8a9b` to `f4f05c1`: design's effects are exported, Model I is held to apply
   only at three land uses in one hour, and what counts as an intersection is `[open]`; the
   engine measures intersection density and adjusts nothing by it
   ([land-use-activity-design-measures.md](land-use-activity-design-measures.md)).

The engine would take any value into the pack as the corpus's. It would turn the matching
default into a selection, or retire it, and fit nothing to its own runs. The VMT elasticities
it now prints beside its probes are not part of this prompt; see
[land-use-activity-vmt-elasticities.md](land-use-activity-vmt-elasticities.md).

## Since the pin

The engine re-pinned at `42dbc87c` to `f966ab04`, whose pack adds the QRFM 1996 household
commercial vehicle model. Three of the last prompt's five items are answered:

- QRFM's household truck rates now export under their own model, per occupied dwelling
  (earlier item 4). The game's homes send twice the single-unit and combination destinations a
  dwelling as heavy trip ends, over each housing land use's ITE rate, which is the engine's
  reading; the four-tire vans and pickups drive as cars.
- NCHRP 684 sets no order when a row cap and a column cap both bind, and the authors' NCHRP 8-51
  tool caps the largest excess first, at total less one trip, for five passes (earlier item 3).
  The engine caps exiting and entering shares as two matrices before balancing, so no row cap
  meets a column cap; `nchrp-684-use-cap` keeps its value and its gap says why.
- A warehousing mix can give an industrial park's day but not its peak hours, so the corpus
  holds no shape for LU 130 (earlier item 1). The game keeps spreading 130's trips by the NTS
  fallback (`macro-demand-profile-without-ite-shares`), whose gap now says so.
