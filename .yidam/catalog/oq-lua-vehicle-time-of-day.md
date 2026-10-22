---
name: "Draft open question: an hourly shape for the vehicle trips ITE's rates make"
description: The engine's draft open question for land-use-activity on exporting ITE's weekday vehicle time-of-day distributions beside its rates, and on saying what its NTS node says of pairing its shares with an ITE vehicle rate.
type: document
location:
  - kind: file
    value: docs/open-questions/land-use-activity-vehicle-time-of-day.md
---

Read at commit 428fe06. It sets out the peak probe's result at f2f6b8a: the NTS shares give 1.28
to 2.17 times ITE's AM peak rate and 0.79 to 1.06 times its PM rate. It quotes the NTS model
node at the pin 96077cdc, "Applying these shares to an ITE vehicle-trip rate would therefore
overstate the 08:00 hour", and "Whether the English distribution transfers to US land uses is
[open]." It says the corpus's catalog reads ITE's weekday sheets for LU 210 and 221, 6.5% and
6.2% of 24-hour vehicle trips at 7:00–8:00 and 8:00–9:00 AM for 210 and 8.6% and 7.8% for 221,
against NTS's 6.1% and 12.9%, and that only LU 820's distribution is held as nodes and the pack
exports none. It asks four things: whether the corpus means to hold ITE's weekday vehicle
time-of-day distributions as a model its pack exports, for all 24 hours; whether the workbook
has sheets for LU 215 and 220, and what holds an industrial park's hours; whether the pack
should say beside `dft-nts-2025` that its shares are English person trips that overstate 08:00
on an ITE vehicle rate; and which clock hour, if any, the peak rates' "one hour between 7 and
9 a.m." should be set against. Its status is open.

Marked answered at commit 1ba9104, at land-use-activity 1e4c97d0. The corpus holds ITE's weekday
vehicle shares for LU 210, 215, 220 and 221, all 24 hours, as a model the pack exports, and
none for LU 130, for which ITE has no sheet. Its ITE node says no single clock hour is the
street's peak hour, the nearest being 7:00–8:00 AM and 5:00–6:00 PM, or 4:00–5:00 PM for 210, at
[inference]. The pack carries no note beside `dft-nts-2025`; the NTS node points to the ITE
model. Nothing has been written to land-use-activity.

At a7e37cf its status adds that the game adopted the ITE shares at 7aa631a, each site's trips
following its own land use's, and that LU 130 keeps NTS's all-purposes shares as a gameplay
default of its own.
