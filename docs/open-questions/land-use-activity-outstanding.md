# Prompt for land-use-activity: what the engine still runs on its own defaults

**For:** a session working in land-use-activity. Its maintainer carries this over;
city-engine never writes to a corpus.
**Read against:** land-use-activity's pack at `d1f781c`, the engine's pin, which matches the
corpus's computed pack today.
**Status:** answered in part, read at land-use-activity `5ed7e3a`, re-pinned at `92ad336`. The
pack gives ITE's hourly shares for LU 710 and 820, and for 110 and 140, so the offices and
shopping centre follow their own and the NTS fallback stands for LU 130 alone; 110 and 140 come
with no mix for a park (item 1, in part). It gives the PM-peak share entering for 710, 820 and
221, so `ite-710-pm-entering-share`, `ite-820-pm-entering-share` and
`ite-221-pm-entering-share` are retired (items 5 and 6); retail's 48% is at inference, and
office's comes from Montgomery's set beside San Mateo's rate, the engine's choice. 820's AM peak
rate is exported, and the peak probe sets it beside the game's; the capture probe does not run
the AM yet. Items 2, 3, 4 and 7 to 11 stand.

---

This prompt gathers what the engine still needs from land-use-activity. Each item names the
gameplay default in `gameplay-defaults.toml` that stands in for an answer. Every earlier prompt
is answered; the few parts left out are folded in here. Nothing here is a claim about land use.

## When trips come in the day

1. ITE has no vehicle time-of-day sheet for LU 130, and the pack exports no hourly shape for LU
   710 or LU 820 either. The game spreads all three by the NTS all-purposes fallback
   (`macro-demand-profile-without-ite-shares`). The industrial park node says 130's hour
   depends on its mix of 110 and 140. Would the corpus hold a shape for any of the three, or say
   which related use's shape an engine may borrow?
2. The pack exports two models of when trips come, ITE's shares at a site's driveways and the
   NTS start times, and names neither (`macro-demand-profile`). Does the corpus hold either as
   the one for a generic city's weekday?

## Rates and their selections

3. The pack's six ITE sets give rates for overlapping land uses, and the corpus names none for
   an engine's use (`macro-trip-generation-rates`). The same holds for NCHRP 684's PM peak rates
   (`nchrp-684-pm-peak-rates`). Would the corpus name a set, or say none should be preferred?
4. NCHRP 758's baseline occupancy is a range, 1.02 to 1.05, with no value named in it
   (`macro-person-trip-baseline-occupancy`). The engine takes 1.035.
5. ITE 710's and 221's PM entering shares are held in their trip-generation-rate nodes and not
   exported (`ite-710-pm-entering-share`, `ite-221-pm-entering-share`). Would the pack export
   them?
6. No ITE 820 page has been read, and its PM directional split is held open
   (`ite-820-pm-entering-share`). The pack also has no AM rate for 820, so the internal capture
   probe cannot run the AM.

## NCHRP 684's internal capture

7. The PM rates to office sum to 124%, and the report caps any use's total at 100%. How is a
   total past 100% brought down (`nchrp-684-use-cap`)?
8. The PM proximity factor is exported as straight lines in walking distance. Is that the
   report's form, or the corpus's reading of a chart (`nchrp-684-proximity-form`)?
9. The method converts ITE vehicle trips to person trips by occupancy and back by mode. The
   pack exports no occupancy or mode shares for it (`nchrp-684-trip-basis`).

## Heavy vehicles from housing

10. Truck shares are held for 110, 130, 140, 210, 710 and 820, and 210's only for the PM peak.
    None is held for 220 or 221, so the game's housing sends no heavy vehicles. Does a source
    the corpus holds give a daily share for housing?

## Smaller points

11. Clifton's parameter nodes still write "vehicles per 1000 sq. ft. area" after the rates were
    revised to gross floor area ([land-use-activity-area-units.md](land-use-activity-area-units.md)).

The engine would take any value into the pack as the corpus's. It would turn the matching
default into a selection, or retire it, and fit nothing to its own runs. The VMT elasticities
it now prints beside its probes are not part of this prompt; see
[land-use-activity-vmt-elasticities.md](land-use-activity-vmt-elasticities.md).
