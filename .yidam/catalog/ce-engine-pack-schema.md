---
name: city-engine engine-pack schema
description: "The JSON Schema every corpus's engine pack is held to: units, money units, distributions, parameters, source terms, costs, models, exposures, effects, fixtures and scenarios."
type: document
location:
  - kind: file
    value: schema/engine-pack.schema.json
---

This repository's engine-pack schema, read at commit c17823f. Its `$defs` are nodePath, id,
tier, fidelity, unit, source, distribution, parameter, sourceTerm, parameterSet, model, effect,
target, tolerance, fixture, vocabularyEntry and scenario. Only `unit` and `distribution` have
been read closely for the corpus so far.
Read again at 17c6271 for `$defs/unit`, whose enum gains `1/(1000 ft^2 GFA)`,
`1/(1000 ft^2 GLA)`, `1/dwelling`, `ft^2`, `acre`, `min` and `h/d`. Its description says the two
area rates are "kept apart and each converted to a count per m² of that area, as an ITE trip
rate for the period its set names". The loader's Unit enum in crates/pack/src/units.rs gains
the same seven, and its test every_schema_unit_deserializes passes.
Read again at 49565d1 for `$defs/unit`, whose enum gains `1/min`, `1/(min/mi)`,
`1/(veh/worker)`, `1/(employees/mi^2)`, `1/(cents/1000 dollars)` and `1/(km/h)`. Its
description says the last but one is "a coefficient on a cost over an income, both in the same
year's money, so it carries no price year", and adds "A coefficient on money alone has no unit
here." The loader's Unit enum gains the same six. Its test checks that each coefficient times
its measure gives the same utility in the source's units and in SI, and
every_schema_unit_deserializes passes.
Read again at 716bb20 for `$defs/unit`, whose enum gains `1/(1000 USD1990)`. Its description
now reads "A coefficient on money alone has a unit only with its price year", and says this
unit is "converted to per 1990 dollar and never to another year's, since the engine holds no
price index; another year's dollars would be another unit." The loader's Unit enum gains it too.
Read again at 85d59ec for `$defs/unit`, whose enum gains `1/m`, `veh/h` and `1/(h*km)`. Its
description says 1/m is "a count or a coefficient per metre, already SI", veh/h "a flow of
vehicles, converted to veh/s", and 1/(h*km) "a rate per hour and kilometre, as lane changes per
hour over a kilometre of road, converted to per second and metre". The loader's Unit enum gains
the same three, and its test checks that a per-metre coefficient times a distance, 1,800 veh/h,
and 1,100 changes per hour and kilometre each come out the same in SI, and
every_schema_unit_deserializes passes.

At 6c749e3 the loader's Unit enum gains 1/(km*yr), "A rate a kilometre a year, as a water
main's breaks; SI per metre and second", for a gameplay default; the schema's unit enum does
not gain it, since no pack gives a value in it. Its conversion test checks 0.02 a kilometre a
year back from SI.

Read again at e3b9628, where the schema's unit enum gains 1/(km*yr), its description reading "a
rate a kilometre a year, as a water main's breaks, converted to per metre and second". The loader
has read it since 6c749e3; civic-infrastructure had kept N(t0) out for want of such a unit.

At 977a300 the loader's Unit enum gains m^2, "An area, or a potential per unit mass times a time
squared, as the time-to-collision power law's interaction strength read by the engine; already
SI", for a gameplay default; the schema's unit enum does not gain it, since no pack gives a value
in it.

Read again at 07cdbe3 for the new top-level `costs` and the `$defs` moneyUnit and cost. `costs`
is "What building, resurfacing or replacing a piece of infrastructure costs, each line in its
own price year's money and with its scope quoted." A cost carries exactly one of a value, a
distribution or `by_key`, at least two keyed values each with its own source, and requires
node, label, unit, tier, source, scope and jurisdiction. Its scope is "the node's cost basis
quoted verbatim. A cost leaves with its scope or not at all." An optional price_year_note holds
"What the unit's year leaves out, as the month a price is of." The moneyUnit is "USD then the
price year, optionally in thousands (1000 USD), over lane-mi*in (a lane-mile of a layer an inch
thick), lane-mi, ft or mi", and the loader "converts the per-unit to SI (per lane-metre-metre,
per lane-metre or per metre) and never the year: the engine holds no price index, so dollars of
different years are different units and are never summed as one." The loader's MoneyUnit in
crates/pack/src/units.rs parses the same spelling, and its test checks 14,250 dollars a
lane-mile-inch, a thousand dollars a lane-mile and a dollar a foot back from SI. The loader
cites each cost's source and each keyed value's at the cost's tier and its scope at either tag,
lists inference costs among the inference values, and refuses a key given twice and a cost below
0; tests in crates/pack/tests/load.rs hold the schema to refusing an undated or non-US money
unit, a cost without scope, one keyed value, and a value with values by key.

Re-read at 4e721a72. The schema adds a revenues section, "What a city takes in, each line one
rate of a revenue instrument as the source publishes it: a fixed charge, a volumetric rate or an
ad-valorem rate, with its scope quoted." A line gives a value, values by key or blocks, which
are "Rates that apply slice by slice to one period's use, as a volumetric rate in rising blocks:
each block's lower bound, its upper bound unless it is the last, in the unit the rate is per,
its rate and the verbatim row it is read from. A bill sums the slices." Of values by key it says
"A block of use is never a key." The revenueUnit is "A rate in the unit the source prints: USD
and the year in force over account*month (one account a month) or CCF (100 cubic feet of water),
or USD/100 USD for an ad-valorem rate on assessed value, a ratio with no price level and so no
year. The loader converts CCF to cubic metres and USD/100 USD to a ratio, leaves account*month
as it is, and never converts the year." The year_note holds "The year an ad-valorem rate was
levied, which its unit cannot carry, or what a dated unit's year leaves out." The scope is "the
node's rate basis quoted verbatim. A rate leaves with its scope or not at all." The tier is "a
line by blocks no firmer than the reading that its blocks apply slice by slice." The loader's
RevenueUnit in crates/pack/src/units.rs parses the same spelling, and its test checks a CCF as
2.8316846592 cubic metres and $0.6725 per $100 as 0.006725. The loader refuses a unit that does
not fit the component (fixed over account*month, volumetric over CCF, ad-valorem over USD/100
USD), an ad-valorem rate without a year_note, blocks on a rate not volumetric, a rate by blocks
tagged verified, a key given twice, a rate below 0, and blocks that do not start at 0 or do not
each begin where the one before ends; it cites each line's source, each key's and each block's
at the line's tier and its scope at either tag, and lists inference rates among the inference
values. Tests in crates/pack/tests/load.rs hold it to each refusal.

Re-read at 7e4cbb59. The schema has a values section, "What an asset is worth, each line one
measure of value as the source gives it: a market, appraised or taxable value or a sale price,
per dwelling or per floor area, with its scope quoted. A stock, never a cost or a revenue." Each
line names its node, a label, a measure, "The market measure the line is a value of, as assessed
property value or house sale price.", a value or values by key, a unit, an optional year_note,
"What the unit's year leaves out, as the roll a value appears on when its prices are of the year
before.", a tier, a source, a scope, "the node's basis quoted verbatim. A value leaves with its
scope or not at all.", and a jurisdiction. The money unit's per now admits dwelling and ft^2, "a
square foot of floor", converted to per dwelling and per square metre, so a cost may be per
square foot of floor too; its test reads $305,370 per dwelling unchanged and a dollar per square
foot as about 10.76 per square metre. The loader refuses a value per anything but a dwelling or
ft^2, a key given twice and a value below 0; it cites each line's source and each key's at the
line's tier and its scope at either tag, and lists inference values among the inference values.
Tests in crates/pack/tests/load.rs hold it to each refusal and check $146.94 per ft^2 converted
to square metres.

Re-read at 65040e9d. The schema gains an optional price_indices section, "Price index series as
their publishers print them, each a list of index values by year, quarter or month on the
publisher's base, for a reader to carry a line between price years. Held, never applied: a
conversion made with one is the engine's step and labelled as the engine's." A series names its
node, a label, a publisher, a scope, "What the series prices, verbatim from the node, character
for character.", a base or a base_note, "Why no base is given, where the source read does not
print one.", exactly one of the two, a period of annual-average, january, quarterly or monthly,
a unit that must be index, its values, a tier, a source and a jurisdiction. Each value has a
year, a value above 0, a span and an optional note, "What a reader must know of this value
alone, as a value resting on fewer months or a change in the recipe."; the values are "one per
period the source prints. A period the source does not print is absent, never filled in." The
loader refuses a key that does not fit the period, a year for annual-average and january, a year
and quarter such as 2003-Q1 for quarterly and a year and month for monthly, and a key given
twice. The span check cites a series' source at its tier and checks its scope, base and each
value's span only for appearing verbatim in the node, the series' source governing their tier,
since "A series' scope, base and values sit in its node's typed properties, out of reach of any
tag". PriceIndex::get gives a printed value or none, and inference series list each value among
the inference values in unit index. docs/corpus-contract.md now says dollars of different years
are never converted "unless an exported price index is used, and then the conversion is the
engine's". Two tests in crates/pack/tests/load.rs hold it to each refusal, a missing year read
as none and a value's span missing from its node reported. No committed pack has the section.

At bcdfe582 the unit enum adds mo, the Julian month, a twelfth of yr, and %/yr, a rate in percent a
year converted to per second; crates/pack/src/units.rs adds Month and PercentPerYear, each tested
against yr and 1/yr.

At 52587c9b the schema adopts the places urban-environment-health's engine-pack decision proposed,
both optional so a pack without them stays valid. A top-level exposures array holds one entry
per exposure node, with its node, label, metric, unit, parameters held as a parameter set's are,
and periods, each a name, a local start and end as HH:MM, a movable flag, a tier and a source;
a period runs past midnight when its end is earlier than its start. An effect's magnitude may
carry a threshold, a value, unit, tier and source, the level below which the value is not
applied. crates/pack/src/model.rs adds Exposure, Period and Threshold; check-spans holds each
period's and threshold's span, and inference_uses surfaces those at inference. Two tests in
crates/pack/tests/load.rs load both shapes and refuse a period without a clock time and a
threshold without a source. No committed pack has either yet.

At 9e509ad9 the unit enum adds mph, a speed in miles an hour converted to m/s, 1609.344/3600,
tested to 0.44704; at 6b1e52df the schema's closed list names it too. It is the unit the
gameplay default fastest-path-speed-radius-coefficient is quoted in.

At cb44e0e6 the unit enum adds four units for money alone and the measures Model 26W's
coefficients multiply: 1000 USD1990, thousands of US dollars of 1990, as a household's income,
converted ×1000 to 1990 dollars and never to another year's, as 1/(1000 USD1990) is;
veh/worker, vehicles a worker, held as stated, the measure 1/(veh/worker) multiplies;
cents1990/mi, money over a distance in 1990 cents a mile, as a car's running cost, converted to
1990 dollars a metre (0.01/1609.344); and cents1990/trip, money a trip in 1990 cents, converted
×0.01. Each is spelled as travel-demand's estimation-sample nodes state the value, 55.0, 1.00,
9.19 and 6.2, since the pack's generator puts no converted number in the pack. Tests hold 55.0
thousand to 55,000, a coefficient per thousand times an income in thousands to their product,
9.19 cents a mile over 7.67 miles to 0.0919 × 7.67 dollars and 6.2 cents to 0.062; every
enum string still deserializes and round-trips. The pinned pack at 3f879794 predates them, so
none of the four values reaches the engine until travel-demand's generator emits them and the
engine re-pins.

At ca8bf504 the unit enum adds CCF, "100 cubic feet, as of water an account uses a month,
converted to m³", which the loader held before the schema did, and lane-mi, "a lane-mile of
street, as the lane-miles a city maintains, converted to lane-metres", both entering the list for a
rate line's design points. The revenue definition gains design_points, an array of one or more
designPoint, optional, "a line whose source prints none leaves it out, and nothing here is a
rate": each requires key, value (minimum 0), unit, tier and source, allows year matching
^(FY)?(19|20)[0-9]{2}$, and refuses other fields; unit is anyOf revenueUnit, unit and moneyUnit;
tier is "The point's own claim tag, which may differ from the line's"; source may sit on another
node than the line's. The loader mirrors it as PointUnit (Rate, Quantity, Money) and DesignPoint,
refuses a duplicate key, a rate unit other than the line's and a year beside dated money, cites
each point's span at its own tier and lists an inference point on a verified line among the
inference uses. Tests round-trip USD/100 USD, %, CCF, lane-mi, USD2025/lane-mi, 1000
USD2025/lane-mi and USD2025/CCF as point units, reject USD, lane-miles, USD2025 and percent, and
hold a lane-mile to 1609.344 lane-metres. The pinned civic-infrastructure pack at 9db9476c carries
no point.

At 7f56928c the unit enum adds in, "a thickness in inches, as a pavement layer's or HERS Table
4-9's thickness after improvement, the measure 1/in multiplies, converted to m (×0.0254)",
after lane-mi. The loader mirrors it as Unit::Inch with factor 0.0254 and symbol "in"; the test
that every schema unit deserializes covers it, and the conversion tests hold 1.5 in to 0.0381 m
and 1/in × in to the dimensionless product. The pinned civic-infrastructure pack at 9db9476c
states no value in it.

At 00053a55 the unit enum adds psi, "a pressure or modulus in pounds-force a square inch, as a
subgrade's resilient modulus the AASHTO 1993 equation takes, converted to Pa (×6894.757293168)",
after in. The loader mirrors it as Unit::Psi with factor 4.4482216152605 / 0.0254² and symbol
"psi"; the test that every schema unit deserializes covers it, and the conversion tests hold
1 psi to 6894.757293168362 Pa and 3800 psi through SI and back. The pinned civic-infrastructure
pack at 9db9476c states no value in it.

At dabc23f0 the unit enum adds ft/s, "a speed in feet a second, as the MUTCD states a pedestrian
clearance walking speed, converted to m/s (×0.3048)", after psi. The loader mirrors it as
Unit::FootPerSecond with factor 0.3048 and symbol "ft/s"; the test that every schema unit
deserializes covers it, and the conversion tests hold 3.5 ft/s to 1.0668 m/s and 15 mph to
22 ft/s. The pinned traffic-design pack at 0bd97e7b states no value in it.

Read again at 19fac922 for the unit-series census: the enum lists 64 units. Against the six
pins' omissions files, 97 parameters are left out for a unit; the enum lists the unit of ten,
civic-infrastructure's 'in' 6 and 'psi' 2 and traffic-design's 'ft/s' 2, and not of the other 87.

At 10ed2314 the cost definition gains component, an enum of capital, operation, maintenance,
renewal and debt-service, "which part of the life cycle the line prices, as the node's
cost_component holds it … optional until the corpus exports it; a reader that prices one part
refuses a line carrying another the day it is carried". It is not required, so every pinned pack
still validates. The loader mirrors it as pack::CostComponent, Option on Cost, with name() and
Display giving the schema's spelling; the loader test holds the five values, the absence and
refuses "upkeep", "Renewal", "debt_service" and "". The pinned civic-infrastructure pack at
9db9476c carries it on no line.

At c435ac1d the schema gains moneyStockUnit, `^(1000 )?USD(19|20)[0-9]{2}$`, a stock of money in
one year's dollars, allowed in designPoint.unit only: "the year is never converted", no year
field beside it, and nominal sums due in later years are not carried in it. The loader mirrors it
as pack::MoneyStock in PointUnit::Stock, the thousands converted and the year kept; "1000 USD1990"
still parses as the listed unit. The loader test reads 1000 USD2025 at 826,890 as 826,890,000 and
refuses a stock with a year beside it, "USD" and "USD2025/yr". The pinned pack carries no such
point.
