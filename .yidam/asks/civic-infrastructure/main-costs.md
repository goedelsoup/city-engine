---
pin: 6024615042aef789d1757fed5fc590c35e980c2c
status: open
---
# Draft open question for civic-infrastructure: which water main cost a city's renewal reads, and what carries it

**For:** a session working in civic-infrastructure. Its maintainer carries this over;
city-engine never writes to a corpus.
**Read against:** civic-infrastructure's pack at `9db9476`, the engine's pin, and the corpus's
main at `d8b44cf`. The pack exports nine water main cost lines: Lubbock's five new-main charges
a foot by diameter in 2022 dollars, Fort Worth's 2023 replacement estimate a foot in six
diameter bands, Philadelphia's 2018 replacement cost a mile for distribution and transmission
mains at inference, and Walski's two 1982 Philadelphia relay means a foot.
**Status:** answered in part at civic-infrastructure `6024615`, re-pinned in city-engine's
repin-civic-infrastructure Extraction (`f8eff523`). Question 1: every cost line carries its
node's component (decision `6d17575`), and the binding's refusals from `fe7a9850` hold against
it. Question 2 is declined: the corpus prefers no one renewal cost a foot, so the engine's
default stands as a selection it declines to make. Question 3 is declined: the Ten States
diameters are floors and stay in the standard (`40f5ac3`). Questions 4 and 5 are not answered
in the pack.

**Status before this pin:** a draft. It gathers the engine's reading of its mains' renewal under every exported
line, made at city-engine `392d5e9a` by the `main-cost-probe` example, and restates item 7 of
[civic-infrastructure-outstanding.md](outstanding.md) with that evidence.
Question 1 had an engine half, a field the pack's schema did not carry; the field exists from
city-engine `10ed2314`, `component` on a cost line, and from `fe7a9850` the binding refuses the
renewal line the day it carries any other part. Ready to carry over. Not yet carried over.
Nothing here is a claim about a city.

**Re-read** at civic-infrastructure `d8b44cf`, its main, in city-engine's asks-refresh Assessment:
since `9db9476` the corpus has a compute and a regen and no node or pack line moved; the nine water
cost lines the pack exports are the ones this draft prices, and questions 1 to 5 stand as drafted.
Not yet carried over.

---

## What the corpus holds and the pack leaves out

Every water main cost node carries a `cost_component`: Fort Worth's estimate, Philadelphia's
2018 figures and the two 1982 relays are `renewal`, and Lubbock's five schedule prices are
`capital` `[verified]`. The pack's cost line has no field for it, so the component leaves the
pack only inside the scope each line quotes, where Lubbock's reads "new main, not renewal" and
Fort Worth's is a "planning estimate of replacement cost". That was the engine's schema's
omission, not the corpus's, and adding the field was the engine's to do: from `10ed2314` the
cost line carries `component`, one of `capital`, `operation`, `maintenance`, `renewal` or
`debt-service`, optional until the corpus exports it; this draft asks what the corpus would do
now that it is there.

The Fort Worth node holds what the estimate includes, engineering, paving and service
reconnection, as `[open]`, and its inventory-weighted average, $2,013,303 a mile, as
`[verified]`. Philadelphia's 2018 node says its price year is the article's date
at inference and that a sworn or engineering per-mile cost is `[open]`; it reads its
distribution rate as "about $331 a foot" and sets it beside Fort Worth's 6–8 in band
`[verified]`. The two relay nodes carry Walski's own adjustment to 1982 dollars by ENR for
Philadelphia `[verified]`.

The Ten States Standards node holds that a main serving hydrants is at least 6 inches and a
main without fire protection at least 3 `[verified]`. No node names a distribution main's
diameter under a residential street, and the standards section is not exported.

The pack's three price index series print CPI-U for 1990 to 2025, ENR's Construction Cost
Index for 1990 to 2022 and the NHCCI for 2003 to mid-2025 `[verified]`. None prints 1982, and
ENR's prints no 2023, the price year of the one line the game reads;
[civic-infrastructure-price-index.md](price-index.md) already holds ENR's
2023 to 2025 open and named ENR as the index for mains.

## What the engine does

The game replaces a main when its break rate reaches one a kilometre a year and prices the
replacement at Fort Worth's 2023 estimate, 350 dollars a foot at the 6–8 in band
(`water-main-replacement-cost`, `water-main-replacement-cost-key`), both gameplay defaults
whose gap is a selection: the pack names no line for a city's use, and the game's mains have no
diameter. Over a century the starter city's 40 mains, 6.08 km, are replaced 85 times, relaying
12.76 km, for 14.65 million 2023 dollars, 24.10 thousand a kilometre of network a year.

At `392d5e9a` the `main-cost-probe` example prices that same length at every exported line in
its own year's dollars, and carries each a foot into 2023 by CPI-U and the NHCCI and into 2022
by ENR's CCI where the series prints both years, as the engine's arithmetic and not the
corpus's. Nothing is carried from a year no series prints.

## Engine evidence

Evidence about the engine, never about cities.

- **Lubbock's new-main schedule, 2022.** 45 to 128 dollars a foot by diameter price the
  renewal at 1.88 to 5.36 million 2022 dollars, 3.10 to 8.81 thousand a kilometre a year.
  Carried into 2023 they are 46.9 to 133.3 a foot by CPI-U and 52.1 to 148.3 by the NHCCI,
  0.13 to 0.42 of the game's 350. The 6 and 8 inch lines, the diameters the game's band names,
  carry to 68 to 103 a foot: a fifth to three tenths of the renewal estimate the game reads,
  with the scope's own warning that renewal under built streets would likely cost more.
- **Fort Worth's bands, 2023.** The six bands price the renewal at 14.65, 14.65, 16.75, 20.93,
  27.21 and 37.68 million 2023 dollars, 1.00 to 2.57 of the game's, 24.10 to 61.97 thousand a
  kilometre a year. The inventory-weighted average the scope quotes, $2,013,303 a mile, is
  381.3 a foot, 1.09 of the game's band, in the engine's arithmetic. ENR's CCI carries nothing
  from 2023.
- **Philadelphia's 2018 figures, at inference.** The distribution rate, 1.75 million a mile,
  is 331.4 a foot and prices the renewal at 13.88 million 2018 dollars; carried into 2023 it
  is 402.2 a foot by CPI-U, 1.15 of the game's, and 559.3 by the NHCCI, 1.60; into 2022 by
  ENR's CCI, 389.7. The transmission rate, 4.25 million a mile, is 804.9 a foot and 2.79 to
  3.88 of the game's once carried.
- **Walski's 1982 relays.** 96.6 and 115.5 dollars a foot price the renewal at 4.04 and 4.84
  million 1982 dollars and cannot be carried: no held series prints 1982. CPI-U's base,
  1982-84=100, is three years' mean and the engine does not read a year from it.
- **The game's line among them.** Carried into 2023 by CPI-U, the renewal lines the pack
  exports and a series can reach run from 350 (Fort Worth 6–8 in) through 381 (its average)
  and 402 (Philadelphia distribution) a foot, within 15 percent of one another; the new-main
  lines sit at a fifth to two fifths of them; the transmission and large-diameter lines at two
  to four times. The game's default sits at the low end of the renewal lines.

## What the engine asks

1. Now that the engine's cost line carries `component`, would the corpus export each node's
   `cost_component` as it holds it, `renewal` or `capital`, so that a reader can take the
   renewal lines without naming one by node? Among four renewal lines the reader would still
   choose, so the selection would narrow and not close. The engine's half is done: from
   `fe7a9850` the binding refuses the replacement line the day it carries any part but renewal,
   and the street build line any part but capital.
2. Does the corpus prefer one renewal cost a foot for a distribution main under a residential
   street, or a way of reading one: Fort Worth's 6–8 in band, its inventory-weighted average,
   or Philadelphia's distribution rate? If none, would it say so, so the engine's default
   stands as a selection the corpus declines to make rather than one it has not been asked?
3. Would the Ten States Standards' 6-inch least diameter for a main serving hydrants leave the
   pack as a parameter, so that an engine whose mains have no diameter could read the band from
   the standard the corpus holds rather than from a gameplay default?
4. For the two 1982 relays, would the corpus hold the ENR value Walski adjusted to, or an ENR
   Construction Cost Index value for 1982 in its series, so that a 1982 line can be carried at
   all? Today the series begins in 1990 and the two lines are read beside nothing.
5. Does the corpus mean the inclusions of Fort Worth's estimate to stay `[open]`, or is a
   source expected? The engine prices a replacement at the line and books nothing for
   engineering, paving or services beside it, so what the line includes is what the game
   includes.
