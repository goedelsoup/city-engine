# Prompt for land-use-activity: what the engine still runs on its own defaults

**For:** a session working in land-use-activity. Its maintainer carries this over;
city-engine never writes to a corpus.
**Read against:** land-use-activity's pack at `5ed7e3a5`, the engine's pin, and the corpus's
main at `e868446`.
**Status:** this prompt gathers what is still open, refreshed at city-engine `b1993c83`.
Answered items are dropped; the earlier prompts hold their history.

---

This prompt gathers what the engine still needs from land-use-activity. Each item names the
gameplay default in `gameplay-defaults.toml` that stands in for an answer, where there is one.
Nothing here is a claim about land use.

## When trips come in the day

1. ITE has no vehicle time-of-day sheet for LU 130, and the pack exports no hourly shape for
   it, so the game spreads an industrial park's trips by the NTS all-purposes fallback
   (`macro-demand-profile-without-ite-shares`). The industrial park node finds 110's shape
   comes nearer 130's own peak hours than 140's, and holds open which, if either, stands in
   for 130; it gives no park's mix of the two. Would the corpus name a shape for 130, or a
   mix of 110 and 140 an engine may blend?
2. The pack exports two models of when trips come, ITE's shares at a site's driveways and the
   NTS start times, and names neither (`macro-demand-profile`). Does the corpus hold either as
   the one for a generic city's weekday?

## Rates and their selections

3. The pack's ITE sets give rates for overlapping land uses, and the corpus names none for an
   engine's use (`macro-trip-generation-rates`). Would the corpus name a set, or say none
   should be preferred, as its NCHRP 684 node does for that method's rates?
4. NCHRP 758's baseline occupancy is a range, 1.02 to 1.05, with no value named in it
   (`macro-person-trip-baseline-occupancy`). The engine takes 1.035. Would the corpus name a
   value, or say whether ITE's 1.3 to 1.4 persons a vehicle at its office sites should stand
   in for the baseline?

## NCHRP 684's internal capture

5. The report caps a use's internal trips at its total and reduces that use's interchanges in
   proportion, and the node holds open whether the trips taken from those interchanges come
   off the partner uses' totals as well (`nchrp-684-use-cap`). Does a source the corpus
   holds settle it?

## Heavy vehicles from housing

6. Truck shares are held for 110, 130, 140, 210, 710 and 820, and 210's only for the PM peak.
   None is held for 220 or 221, so the game's housing sends no heavy vehicles. Does a source
   the corpus holds give a daily share for housing?

## Smaller points

7. Clifton's parameter nodes still write "vehicles per 1000 sq. ft. area" after the rates were
   revised to gross floor area ([land-use-activity-area-units.md](land-use-activity-area-units.md)).

The engine would take any value into the pack as the corpus's. It would turn the matching
default into a selection, or retire it, and fit nothing to its own runs. The VMT elasticities
it now prints beside its probes are not part of this prompt; see
[land-use-activity-vmt-elasticities.md](land-use-activity-vmt-elasticities.md).

## Since the pin

Nothing on land-use-activity's main since `5ed7e3a5` answers an item here, and the pack its
main computes is byte-for-byte the engine's copy.

- `096e03d` recomputes the pack at the pin itself; the only change from the one before is LU
  140's entering shares renamed `e_140_weekday_am_peak_gfa` and `e_140_weekday_pm_peak_gfa`.
- `19d7dc6` merges the phase engine-own-defaults, whose content is the pin's: "entering
  shares, 820's AM rate and four hourly shapes now in the pack; 130's shape and a housing
  truck share still open" (items 1 and 6).
- `c72dbb6`, in the phase atus-travel-decline (`e868446`), revises the NHTS 2022 finding: rates
  collected before 2020 "may over-predict trips now, most of all at retail land uses, by about
  a fifth on the ATUS evidence". It touches no exported rate and no item, but bears on the
  rates `macro-trip-generation-rates` selects.
