# Prompt for land-use-activity: what the engine still runs on its own defaults

**For:** a session working in land-use-activity. Its maintainer carries this over;
city-engine never writes to a corpus.
**Read against:** land-use-activity's pack at `f3e8e5bb`, the engine's pin, and the corpus's
main at `8200c8d`.
**Status:** this prompt gathers what is still open, refreshed at city-engine `5a50200c`.
Answered items are dropped; the earlier prompts hold their history.

---

This prompt gathers what the engine still needs from land-use-activity. Each item names the
gameplay default in `gameplay-defaults.toml` that stands in for an answer, where there is one.
Nothing here is a claim about land use.

## When trips come in the day

1. ITE has no vehicle time-of-day sheet for LU 130, and the pack exports no hourly shape for
   it, so the game spreads an industrial park's trips by the NTS all-purposes fallback
   (`macro-demand-profile-without-ite-shares`). The industrial-park node now holds that no
   blend of 110 and 140 fits a park. Would the corpus hold a shape for 130 itself?
2. The pack exports two models of when trips come, ITE's shares at a site's driveways and the
   NTS start times, and names neither (`macro-demand-profile`). Does the corpus hold either as
   the one for a generic city's weekday?

## NCHRP 684's internal capture

3. Step 4a caps a use's balanced internal trips at its total, for one use in one direction,
   exiting over a row or entering over a column (`nchrp-684-use-cap`). When both a row cap and
   a column cap bind on the same interchange, in which order do they apply, or does the report
   settle it?

## Heavy vehicles from housing

4. Truck shares are held for 110, 130, 140, 210, 710 and 820, and 210's only for the PM peak.
   None is exported for 220 or 221, so the game's housing sends no heavy vehicles. The corpus
   now holds QRFM 1996's heavy commercial trip ends a household a day, at inference, and does
   not export it. Would the pack carry it, under its own model or as a share?

## Smaller points

5. Clifton's parameter nodes still write "vehicles per 1000 sq. ft. area" after the rates were
   revised to gross floor area ([land-use-activity-area-units.md](land-use-activity-area-units.md)).

The engine would take any value into the pack as the corpus's. It would turn the matching
default into a selection, or retire it, and fit nothing to its own runs. The VMT elasticities
it now prints beside its probes are not part of this prompt; see
[land-use-activity-vmt-elasticities.md](land-use-activity-vmt-elasticities.md).

## Since the pin

The engine re-pinned at `5a50200c` to `f3e8e5bb`, whose pack adds LU 945's hourly shares, which
no game land use reads. The phase engine-defaults-b1993c8 (`3d91af8`) answered this prompt's
earlier items in prose, and none changes a parameter:

- no blend of 110 and 140 fits LU 130 (earlier item 1 narrows to a shape for 130);
- no ITE rate set is preferred over another (earlier item 3, dropped);
- neither the report nor the corpus names an occupancy point, and ITE's 1.3 to 1.4 stands for
  the whole factor at an office, not the occupancy (earlier item 4, dropped);
- a capped interchange comes off the partner's internal trips too (earlier item 5, dropped;
  item 3 above asks what remains).

The engine's gap texts now say so. Its own share-scaling reading of the cap departs from step
4a; that is the engine's to change, not a question for the corpus.
