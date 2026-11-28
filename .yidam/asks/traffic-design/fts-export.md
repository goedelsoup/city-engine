---
pin: 7df02bdad0414150cc0df77eea7a03c457bb75dc
status: answered
answered_at: 7df02bdad0414150cc0df77eea7a03c457bb75dc
---
# Prompt for traffic-design: the foot a second, the MUTCD's clearance speed and the HCM's gap walking speed

**For:** a session working in traffic-design. Its maintainer carries this over; city-engine
never writes to a corpus.
**Read against:** traffic-design at `0bd97e7b`, the engine's pin: its
`.yidam/computed/engine-pack-omissions.yml`, the `UNITS` table in
`.yidam/capabilities/engine-pack.py`, `model/mutcd-pedestrian-signal-timing.yml` and
`parameter/mutcd-pedestrian-signal-timing-clearance-walking-speed.yml`,
`model/hcm-pedestrian-critical-gap.yml` and `parameter/hcm-pedestrian-critical-gap-walking-speed.yml`,
and `parameter/fastest-path-speed-radius-coefficient-minus.yml` and `-plus.yml`.
**Status:** answered at traffic-design `7df02bda`, re-pinned in city-engine's repin-asks-answers Extraction (`0bed7112`). The pack maps ft/s and mph: the MUTCD set carries `clearance_walking_speed`, 3.5 ft/s, which the engine now reads (1.0668 m/s), and the gameplay default `pedestrian-clearance-speed` is retired. The HCM gap's 4 ft/s is declined as a third set, since the gap's two TCQSM sets already carry a walking speed in m/s (decision `engine-pack-units-and-positions`).

**Status before this pin:** drafted in city-engine's fts-unit Extraction, from main at `abadc273`. The engine's
half is done: the schema holds `ft/s` from city-engine `dabc23f0` and `mph` from `6b1e52df`; the
binding reads the clearance speed from the pack from `67ef622e` and the fastest-path coefficient
from `dc75586c`, each the day its set carries the parameter. Ready to carry over. Not yet carried
over.

**Re-read** at traffic-design `615c32e`, its main, in city-engine's asks-refresh Assessment: its
pack is byte for byte the one the engine pins at `ee5badb4`, and no node this draft names changed
since `0bd97e7b`, so its three questions stand: the unit table still maps no ft/s, and the clearance
walking speed and the HCM gap's 4 ft/s are still omitted for it. Not yet carried over.

---

city-engine reads traffic-design through its engine pack. The pin's omissions file leaves out
four parameters for a unit: the MUTCD timing's clearance walking speed and the HCM critical gap's
walking speed, each because "unit 'ft/s' has no engine unit", and the fastest-path relation's two
coefficients, each because "unit 'mph, with R in ft' has no engine unit". Nothing here is a claim
about walkers or drivers. It is about what the pack lets an engine run.

## What the corpus already says

The MUTCD timing node's formulation gives "PCT = D_c / v_p, the pedestrian clearance time (s)
from the crossing distance D_c and the walking speed v_p, 3.5 ft/s", at `[verified]`, and its
parameter node holds v_p as 3.5 ft/s, a point value, basis standard, standing verified, from the
MUTCD 11th edition §4I.06 ¶07, adding "It is about 1.07 m/s; the source states ft/s" at
`[inference]`. The pack at the pin exports the timing with one set, `mutcd-11th-edition`, carrying
the buffer interval, 2 s, and the walk at low volume and at minimum, 4 and 7 s; the speed is left
out for its unit.

The HCM critical gap's walking speed node holds Sp, 4 ft/s, at `[verified]` from NCHRP Report 562
Table 11, and names no parameter set. The gap's model exports two TCQSM sets,
`elderly-over-20-percent` and `elderly-20-percent-or-less`, each with a `walking_speed` of its own,
1.0 and 1.2 m/s, and a start-up time of 3 s.

The two coefficient nodes hold A as "3.4614 mph, with R in ft" and "3.4415 mph, with R in ft",
both `[verified]`, for the cross slopes e = −0.02 and +0.02; the relation's two sets export only
the exponent B.

The `UNITS` table maps `m/s`, `km/h`, `ft` and `mi`, among others, and neither `ft/s` nor `mph`;
the generator looks a unit up by its exact string, and the omissions file names the lookup's
failure as each node's reason.

## What the engine does

The schema's unit list holds `ft/s`, a speed in feet a second converted to m/s at 0.3048, from
city-engine `dabc23f0`, beside the `mph` it has held from `6b1e52df`. `binding::game_walk_signals`
reads the timing set's `clearance_walking_speed`, the name the generator gives a parameter node
by its stem past the model's, in ft/s or another speed, the day the pack carries it, and refuses
the gameplay default `pedestrian-clearance-speed` beside it, as the engine's other defaults read
around the pack are refused (`67ef622e`). Until then the default quotes the MUTCD walking speed
node's own conversion, 1.07 m/s. 3.5 ft/s is 1.0668 m/s, 0.3% slower; the game's 18 m crossing
clears in 16.87 s at it against 16.82 s, and the game's test carries the parameter into the set and
reads 1.0668 back. The clearance speed times the check that refuses a level whose green, amber and
all-red leave a crossing less than its walk and clearance, and the pedestrians' green in the HCM
turning adjustment; nothing in play moves at this commit.

`binding::game_pedestrian_gap` reads a gap set's `walking_speed` and `start_up_time`, the slower
TCQSM set by the gameplay default `midblock-crossing-gap-set`; a 4 ft/s loose beside the sets
would reach the pack and be read by nothing.

`binding::game_bend_speed` reads the relation's coefficient from the set the day it carries one,
in mph, and refuses the gameplay default `fastest-path-speed-radius-coefficient` beside it
(`dc75586c`). The schema's `mph` is a speed; a unit that carries its argument's, "mph, with R in
ft", is not one the schema can list, and is the matter of
[traffic-design-bend-radius.md](bend-radius.md) question 1, not repeated here.

## Questions

1. Can the `UNITS` table map `"ft/s": "ft/s"`? With it the timing's set would carry
   `clearance_walking_speed`, 3.5 ft/s at verified, from the parameter node, and the engine would
   read it in place of its default, which it then deletes.
2. Where would the HCM gap's 4 ft/s go once the unit maps? Its node names no parameter set, and
   the gap's two sets each carry a `walking_speed` in m/s. Whether NCHRP 562's Sp becomes a third
   set, a parameter beside the sets, or stays as the sets' source is the corpus's call; the engine
   reads a set, and asks nothing of the placement.
3. For the coefficients, [traffic-design-bend-radius.md](bend-radius.md) question 1
   stands: A in mph with R's unit declared on the set, or restated in SI.

## What the engine will do when this is answered

Re-pin, delete `pedestrian-clearance-speed` from `gameplay-defaults.toml`, and let the binding
read the set's speed; the walking speed node's span leaves check-spans with the default. The
game's crossing check and the turning adjustment's pedestrian green then run on 1.0668 m/s unless
a decision keeps the rounded figure, which would need a reason the corpus does not give.
