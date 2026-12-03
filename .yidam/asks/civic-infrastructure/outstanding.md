---
pin: 6024615042aef789d1757fed5fc590c35e980c2c
status: open
---
# Prompt for civic-infrastructure: what the engine still runs on its own defaults

**For:** a session working in civic-infrastructure. Its maintainer carries this over;
city-engine never writes to a corpus.
**Read against:** civic-infrastructure's pack at `9db9476`, the engine's pin, and the corpus's
main at `d8b44cf`, whose computed pack is the pin's. It exports 5 models with 15 parameter sets,
2 effects, 49 cost lines, 3 revenue rates and 3 price indices.
**Status:** this prompt gathers what is still open, refreshed at city-engine `a0ef8b93`, items 1
and 3 at `8ba96f4c`, item 1 again at `c06c2a4a`, its engine half done, and item 3's subgrade at
`3a74251f`, the psi in the schema and the binding ready to pick a modulus from the pack, and item 5
measured at `ded961a6`, the truck-factor probe reading the pack's eight sets against the game, and
item 6 at `a182fbff`, the water break set probe reading both sets and the held fits by material
against the game's mains, and item 7 at `392d5e9a`, the main cost probe pricing the renewal
under every exported line, and at `10ed2314`, the cost line's component in the schema and the
binding refusing a line named by node that carries another part.
Items 6, 7 and 8 were read as one in the water-comparators Synthesis: of the three water drafts,
[civic-infrastructure-rate-design-points.md](rate-design-points.md) and
[civic-infrastructure-main-costs.md](main-costs.md) have their engine halves
done and are ready to carry over, and
[civic-infrastructure-main-break-rates.md](main-break-rates.md) has none
until the corpus names where a new main's rate and a target break rate would go.
Answered items are dropped; the earlier prompts hold their history.

**Re-read** at civic-infrastructure `d8b44cf`, its main, in city-engine's asks-refresh Assessment:
since `9db9476` the corpus has a compute and a regen and no node or pack line moved, so all fourteen
items and their pointers to the drafts beside this one stand, and the export counts cited match the
pack.

---

This prompt gathers what the engine still needs from civic-infrastructure. Each item names the
gameplay default in `gameplay-defaults.toml` that stands in for an answer. Nothing here is a
claim about infrastructure.

## Streets

1. The HERS overlay thicknesses (Table 4-9) stay out for want of an inch unit
   ([civic-infrastructure-pavement-costs.md](pavement-costs.md)), the one
   reason the pin's omissions file gives. The engine's half is done: the schema holds `in` from
   city-engine `7f56928c`, and from `c06c2a4a` the binding reads the six from the HERS set as
   `df_flexible_<band>_esal` the day the pack carries them, the whole table in inches, and
   refuses the defaults beside them. What remains is the corpus's: an `"in"` entry in its
   generator's `UNITS` table and a regenerated pack
   ([civic-infrastructure-thickness-export.md](thickness-export.md)).
   Until then, from `8ba96f4c`, the engine reads the six around the pack, each its node's figure
   in inches at `[verified]` (`pavement-hers-thickness-*`), for a probe and nothing in play.
   FHWA's 2016 rows now sit beside the 2002 lines. The HERS node leaves open whether D_f is the
   overlay or the pavement after improvement; Eq. 4.1 takes the one figure either way, so the
   engine's reading does not wait on it.
2. FDOT's five new-construction models price a street where there was none, and the engine
   builds at U01's, a two-lane undivided arterial with 4-ft bike lanes, shared over its two
   lanes (`street-build-cost`). Still unheld: how long building a street takes, which FDOT does
   not give (`street-construction-days`); what right of way and design add, which none of the
   five prices; and a local or collector street's cost, without the bike lanes the game's
   streets lack.
3. The only growth factor exported is SUDAS's 1.692, for a 50-year analysis period at 2% a year;
   none is held for the 15-year initial service life the engine designs for, or for traffic
   that does not grow, and nothing says when a street is designed again
   (`pavement-design-growth-factor`, `pavement-design-load`). Whether a street is rebuilt
   thicker the HERS node does answer, at `[verified]`: every resurfacing or reconstruction
   raises SN to at least NEWSNC1 + NEWSNC2 · D_f, D_f by the ESALs forecast over the design
   life (item 1), so under HERS a street is thickened at its first improvement to what its
   forecast calls for, and never designed again as such. The engine read the rule beside its
   own at city-engine `8ba96f4c`: on the starter city the floor, 4.5 or 5.25, stands 1.4 to
   2.1 above every designed structural number, and a street raised so lasts 146 to 423 years
   at its day's ESALs, where the engine's streets are improved every 14 to 16. The engine keeps
   its improvements at serviceability only and asks: does HERS's step hold for a city street
   designed by the AASHTO equation for its own ESALs, where Table 4-9's floor is built for a
   national section's forecast and not the street's; and is there a reading of when a street
   is designed again, SUDAS's analysis period or any other, that the design-ESAL node could
   carry beside Y and G? The 15-year initial life assumes 0 % growth in its node; a G for that
   life, at SUDAS's formula over a stated rate, would let the engine design to a rate the
   corpus holds rather than its own regional growth, which gives 1.0708. Nothing gives a city's
   subgrade: the two seasonally adjusted moduli held are FHWA's baseline soils, 7,500 psi silty
   clay and 3,800 psi soft clay, and they leave the pack at `9db9476` for want of a psi unit,
   which the engine's schema holds from `00053a55`; from `3a74251f` the engine reads its
   `pavement-subgrade-resilient-modulus-psi` in psi and, the day the pack carries the two, must
   name one of them in place of its figure ([the thickness and modulus
   prompt](thickness-export.md), ask 2). SUDAS gives terminal serviceability by city
   street class, and the engine takes the major collector or arterial's 2.5 for every street
   until a street has a class (item 4; `pavement-terminal-serviceability`).
4. HERS exports levels by functional class, and nothing places a street in one: no volume or
   share of mileage, and nothing says what traffic makes a road high- or low-volume
   (`pavement-hers-functional-class`, `pavement-arterial-class`, `pavement-arterial-share`).
   HERS decides at the start of a funding period and gives none
   (`pavement-improvement-period-years`). HERS-ST's costs are by urban area size, and the
   game's city has none (`street-cost-urban-area-size`); the 2016 lines add major urbanized,
   whose bounds the corpus holds open.
5. The truck factors come in eight sets and the corpus prefers none
   (`pavement-esal-heavy-factor`). SUDAS's city-street truck mixes give no car's factor, so a
   game with cars and one heavy vehicle cannot take its set whole. The empty truck's factor and
   the AASHTO load-equivalency equation are held open. At city-engine `ded961a6` the truck-factor
   probe runs the starter city under every pairing the pack allows: heavy vehicles carry 98 to
   99.8 percent of its ESALs, so a car's factor moves them under 1 percent and a SUDAS mix could
   take NHI's light vehicle; the game's dwelling mix, QRFM's single-unit and combination trucks,
   weighs NHI's classes 5 and 9 to 0.519, beside SUDAS Type A's 0.492 and half the default's
   1.09, and classes 6 and 9 to 1.263. Which factor the heavy vehicle takes is the engine's
   choice, not the corpus's; what the corpus could add is Table 5F-1.06's class-by-class rows,
   asked in [civic-infrastructure-truck-mix.md](truck-mix.md).

## Water

6. Shamir and Howard's model now has two sets, and the engine reads the restated range, a 0.05
   to 0.15 a year with no distribution and no value by material, diameter or soil
   (`water-main-break-set`, `water-main-break-coefficient-draw`). Kleiner and Rajani's N(t0),
   0.054 a km a year, is the whole network's rate in 1973, which its node says is not the rate
   of new pipe; the engine grows each main's rate from when it is laid and needs that rate
   (`water-main-initial-break-rate`). No replacement rule is exported
   (`water-main-replacement-break-rate`), and nothing gives a main's age or laying year
   (`water-main-age-at-founding`).
   The fits by material the N(t0) and a nodes hold, Kleiner, McDonald and Rajani 2003's N0 0.073
   and a 0.046 for cast iron of 1961–71 and 0.064 and 0.037 for ductile iron of 1972–77, and the
   0.1 at age zero, are read around the pack as gameplay defaults (`water-main-n0-cast-iron-1961-71`,
   `water-main-a-cast-iron-1961-71`, `water-main-n0-ductile-iron-1972-77`,
   `water-main-a-ductile-iron-1972-77`, `water-main-n0-at-age-zero`) and read against the game's
   mains by `water-break-set-probe`: every held starting rate lies above the game's 0.02 and every
   held a below the exported range, so a main laid at the game's rate reaches its replacement
   level in 85 to 145 years under the fits against 26 to 72 under the range, and the level is 161
   breaks per hundred miles a year beside the 11 the corpus holds as a target. What the corpus
   could add is asked in [civic-infrastructure-main-break-rates.md](main-break-rates.md).
7. Nine main costs are exported and none is named for a city's use
   (`water-main-replacement-cost`). Fort Worth's is by diameter band, and the game's mains have
   none (`water-main-replacement-cost-key`). Measured at `392d5e9a` by `main-cost-probe`: the
   century's renewal priced at every line, Lubbock's new-main charges carrying to 0.13 to 0.42
   of the game's 350 a foot, Fort Worth's bands one to 2.6 times it, Philadelphia's 2018
   distribution rate 1.15 by CPI-U and 1.60 by the NHCCI, the 1982 relays carried by nothing.
   Every node holds a cost component; from `10ed2314` the engine's cost line carries a field
   for it, empty until the corpus exports it, and from `fe7a9850` the binding refuses the
   replacement line the day it carries any part but renewal. What the corpus could add is asked
   in [civic-infrastructure-main-costs.md](main-costs.md), ready to carry
   over.
8. Water use by dwelling type is held open. The billed residential average, 10.09 CCF a month,
   leaves the pack only in a scope (`water-use-per-account`). Nothing says how many accounts a
   dwelling has, or what meter it has (`water-accounts-per-dwelling`, `water-meter-size`). From
   `a0ef8b93` the engine reads the billed winter volume, 6.00 CCF, and the utility's 30 percent
   fixed revenue target around the pack as comparators (`water-indoor-use-per-account`,
   `water-fixed-revenue-share`); the `water-bill-probe` example sets the game's bill beside them
   and sweeps the pack's meter sizes for a block billed as one master-metered account, since
   which dwellings are so billed, and on what class, the service charge node holds open. The
   revenue draft's question 8 asks for that
   ([civic-infrastructure-revenue.md](revenue.md)).

## The budget

9. The streets' share of the property tax levy and a state fuel-tax distribution stay open
   ([civic-infrastructure-revenue.md](revenue.md)). From `387c9d91` the engine
   reads Fort Worth's 7.25-cent PAYGo portion and the rate node's ceiling of about $10,000 a
   lane-mile a year around the pack as two gameplay defaults, `street-paygo-rate` and
   `street-paygo-per-lane-mile`, comparators the budget readout sets the street line beside; the
   draft's follow-up asks for the portion as a line, what it spent on streets with the lane-miles
   it maintained, and the street rental fees as instruments.
10. No rate at which a city borrows and no limit on what it may owe are held. The property tax
    line notes a debt service share of Fort Worth's rate, $0.1475 of $0.6725, and no interest
    rate, term or debt stock behind it (`ledger-borrowing-rate`, `ledger-debt-limit-years`);
    from `60d4cc01` the engine reads the split and the Charter's $1.90 cap around the pack as
    comparators (`property-tax-rate-split`, `property-tax-rate-cap`) and asks for the rest in
    [civic-infrastructure-debt-service.md](debt-service.md). The comparators of items 8, 9 and 10 are gathered into one ask, a
    design-point field on each rate line, in
    [civic-infrastructure-rate-design-points.md](rate-design-points.md).
11. The pack exports three series. ENR's ends at 2022, and the NHCCI is quarterly from 2003 Q1 to
    2025 Q2, with no annual value, no 2002 and no whole 2025, so no construction series carries
    the ledger's 2002 and 2021 street dollars to 2025. No source read settles an index for the
    water rates or the property tax (`ledger-price-index`). The engine carries every line by
    CPI-U to 2025. The corpus's word on averaging is in its `price-index-class` decision and
    the NHCCI node: the corpus computes no year and which quarter or mean stands for one is the
    reader's step. From `090aae9e` the engine takes it, as a gameplay default labelled its own
    (`quarterly-index-year`, the mean of the printed quarters), and its `price-index-probe`
    example reads the three series beside each other: from 2021 to 2022 ENR's index carries the
    ring's charge 0.7% below CPI-U and the NHCCI 17.0% above, and into the two-quarter 2025 the
    NHCCI carries it 30.2% above. Nothing is asked of the corpus for the NHCCI. What would still
    let a construction series reach the takings' years is ENR's 2023, 2024 and 2025 annual
    averages, which its node holds `[open]` for want of a source read; a source for them would
    close that gap, and the engine would then weigh ENR's carry beside the NHCCI's. Whether a
    highway index carries a city street's cost the node leaves to the reader, and the engine
    has not chosen it.

## Transformers

12. The pack exports no load on a transformer. DOE's assumed peak loading is held and not
    exported, a representative peak loading is held open, no daily load shape is held, and an
    hourly ambient series and aging to failure are held open (`transformer-load-per-unit`,
    [civic-infrastructure-transformer-loading.md](transformer-loading.md)).
    From `856023b9` the engine reads DOE's triangle, its per-unit load range and Dominion's
    measured peak mode around the pack as labelled defaults (`transformer-initial-peak-load-triangle`,
    `transformer-per-unit-load-range`, `transformer-measured-peak-mode`), refused the day the
    pack carries them, and can shape a unit's day by its block's trip ends by hour
    (`transformer-load-cycle`), the engine's stand-in for a load shape the corpus does not hold;
    the draft's question 8 asks for the shape and for C57.91's scaling of the oil time constant.
13. Nothing says how a block's homes or floor load a transformer: no demand per dwelling or per
    square metre, no count of what one unit serves, no sizing rule (`transformer-load-share`).
    From `cd2af07d` the engine reads three figures the peak-load node holds around the pack as
    comparators read by nothing in play: Dominion's modes by bank type
    (`transformer-measured-peak-mode-by-bank`), KUA's 2 to 3 homes on a 25 kVA unit
    (`transformer-homes-per-unit`) and Central Hudson's sizing at 80%
    (`transformer-new-unit-sizing`). The transformer-loading draft's question 9 asks for them
    and for a count and a sizing rule;
    [land-use-activity-electric-demand.md](../land-use-activity/electric-demand.md) asks for the
    demand itself, which the node places in land-use-activity.
14. The loss ratio R is an observed range, 2.67 to 3.57, with no distribution and no value by
    rating (`transformer-loss-ratio-draw`).

The engine would take any value into the pack as the corpus's. It would turn the matching
default into a selection, or retire it, and fit nothing to its own runs.

## Since the pin

The engine re-pinned at `ffeec9a4` to `9db9476`. Four phases on civic-infrastructure's main
answer parts of items 2, 3, 5, 6 and 11; `d8b44cf`, main's tip, changes no line in the pack.

- sudas-city-pavement (`2aa356d`) gives SUDAS 2019's terminal serviceability by street class,
  a 50-year analysis period, a growth factor at 2% and three urban truck mixes (items 3 and 5).
  The engine reads the terminal serviceability from SUDAS's set, still 2.5, and keeps its own
  design period, growth factor and truck factors.
- shamir-howard-fit (`fb29096`) exports Kleiner and Rajani's fit beside the restated range
  (item 6). The engine keeps the range and its own rate for new pipe; at `a182fbff` it reads the
  fit and the held fits by material against its mains (`water-break-set-probe`), nothing applied.
- fdot-new-construction (`6322870`) prices a street where there was none (item 2). The engine
  builds at U01's cost and retires its reconstruction stand-in, and a build is booked to a
  2021 account.
- nhcci (`9c8c1b9`) exports FHWA's NHCCI quarterly (item 11). The engine keeps CPI-U.

The engine re-pinned at `f8eff523` to `6024615`. Phases on civic-infrastructure's main from
`d8b44cf` answer parts of items 1, 3, 5, 7, 8, 9 and 10:

- the generator maps `in` and `psi` (items 1 and 3): the binding reads HERS's six thicknesses from
  the pack from `2691ed98` and the subgrade default names `m_r_silty_clay`;
- each revenue line carries its node's design points (`4485de7`, items 8, 9 and 10): the split,
  the caps, the PAYGo portion and the water volumes are read by key and their defaults retired;
- each cost line carries its component (`6d17575`, item 7);
- SUDAS's class factors and shares leave as a ninth design-ESAL set and the GO debt's coupons
  and term as design points (`3b94bbe`, items 5 and 10), read beside the game at `5c9e0149`.
  The debt stock waits on a unit for a stock of money, answered from the engine's side in
  [money-stock-unit.md](money-stock-unit.md).
