---
pin: 1e4c97d0fdba15042b1ff562d935a62253f27ae8
status: answered
answered_at: 1e4c97d0fdba15042b1ff562d935a62253f27ae8
---
# Prompt for land-use-activity: an hourly shape for the vehicle trips ITE's rates make

**For:** a session working in land-use-activity. Its maintainer carries this over; city-engine
never writes to a corpus.
**Read against:** land-use-activity at `96077cdc`, the engine's pin:
`model/nts-2025-weekday-start-time-distribution.yml`, `model/ite-average-rate-method.yml`, the
`trip-generation-rate/` nodes for the AM and PM peaks, `activity-pattern/retail-midday-and-weekend-peak.yml`,
the catalog entry for ITE's vehicle time-of-day appendix, and the engine pack built from them.
**Status:** answered at land-use-activity `1e4c97d0`, the engine's re-pin. The corpus now holds
ITE's weekday General Urban/Suburban vehicle shares as a model, `ite-2022-weekday-vehicle-time-of-day`,
with all 24 clock hours for LU 210, 215, 220 and 221 in percent, from 6 or 7 sites each; the
pack exports them as set `ite-2022`. Rounded, each day sums to 99.9 to 100.2, and the node says
an engine that needs exactly 100 must rescale. ITE has no sheet for LU 130; the industrial
park node says its related uses, 110 and 140, peak at different hours, so its hour depends on
its mix. The NTS node now points to the ITE model and says its own shares are of person trips.
The pack carries no note beside `dft-nts-2025`; the model nodes say it. On the peak hour, the
ITE node says no single clock hour is the street's peak hour, and the nearest for an engine
running in clock hours is 7:00–8:00 AM, and 5:00–6:00 PM except 4:00–5:00 PM for 210, at
`[inference]`. Nothing has been written to land-use-activity. The game adopted the ITE shares
at `7aa631a`: each site's trips follow its own land use's, and LU 130 keeps NTS's all-purposes
shares as a gameplay default of its own.

---

city-engine reads land-use-activity through its engine pack. From `cea2699` its game makes each
site's weekday vehicle trip ends at the pack's ITE daily rate, for LU 210, 215, 220, 221 and 130,
and spreads them over the day by the start-time distribution's `dft-nts-2025` all-purposes
shares. The engine picked that set as a labelled gameplay default. The pack's other set,
`fhwa-nhts-2022`, has five bins from 06:00 to 22:00 and no share for the hours outside them,
and the game's clock runs all day. The figures below are evidence about the engine. They are not
evidence about sites or streets, and they are not offered as claims for this corpus.

## What the engine found

The engine set the trips this gives each land use in ITE's peak windows beside the pack's own
ITE peak-hour rates for the same land use (its `peak-probe` example, at `f2f6b8a`). In the busier
of 07:00 and 08:00 the NTS shares give 1.28 to 2.17 times ITE's AM peak rate. In the busier of
16:00 and 17:00 they give 0.79 to 1.06 times its PM rate. NHTS 2022's bins, spread evenly over
their hours, give 0.59 to 1.00. ITE's AM peak rates are about 6 to 10% of the daily rates, for
example 0.70 of 9.43 for LU 210. The NTS 08:00 share is 12.9%.

The model node already foresees this: "Applying these shares to an ITE vehicle-trip rate would
therefore overstate the 08:00 hour." It also holds "Whether the English distribution transfers
to US land uses is [open]." The pack exports the `dft-nts-2025` set beside the ITE rates and
says neither.

## What the corpus already reads

The catalog entry for ITE's vehicle time-of-day appendix ("Trip Generation Manual 11th
edition, vehicle time-of-day distribution appendix") reads the weekday General Urban/Suburban
sheets for LU 210 and 221, two of the game's five land uses. Its LU 210 table gives 6.5% of
24-hour vehicle trips at 7:00–8:00 AM and 6.2% at 8:00–9:00. Its LU 221 table, "Not Close to
Rail transit", gives 8.6% and 7.8%. NTS gives 6.1% and 12.9% for the same hours. The 7:00–8:00 AM
figures sit near the AM peak rate's share of the daily rate, 7.4% for 210 and 8.1% for 221. That
is the engine's arithmetic on the catalog entry and the pack, not a claim for the corpus. The
entry says Industrial Park (130) has no sheet. It does not say whether the workbook has sheets
for 215 or 220. Only LU 820's distribution is held as nodes, as profile points of the retail
pattern, and the pack exports none of it.

## What the engine asks

1. Does the corpus mean to hold ITE's weekday vehicle time-of-day distributions as a model, by
   land use and setting, that its pack could export, in percent of 24-hour vehicle trips for
   all 24 clock hours? The catalog's tables list only some hours, so an engine could not run a
   whole day from them.
2. Does the workbook have weekday General Urban/Suburban sheets for LU 215 and 220? For LU 130,
   which has none, does the corpus hold anything that says when an industrial park's trips
   come?
3. Should the pack say, beside the `dft-nts-2025` set, what its node already says: that the
   shares are of person trips by residents of England, and that applying them to an ITE
   vehicle-trip rate overstates the 08:00 hour?
4. The ITE peak rates are for the peak hour of adjacent street traffic, "one hour between 7
   and 9 a.m.", not a clock hour. Does the corpus mean to say which clock hour, if any, an
   engine should set them against?

Until one of these is answered the engine keeps the NTS shares as its gameplay default, and
records that the game's morning runs above ITE's.
