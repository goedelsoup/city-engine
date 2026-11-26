---
pin: d247ce8c0216591332a13dfb89111f0a3fb61130
status: answered
answered_at: d247ce8c0216591332a13dfb89111f0a3fb61130
---
# Prompt for traffic-design: three questions from the engine's first signalized street

**For:** a session working in traffic-design. Its maintainer carries this over; city-engine
never writes to a corpus.
**Read against:** traffic-design at `d9594356` (the engine's pin) and at `12d9a3bc` (main on
2026-10-20). The engine pack exports the same models, sets, scenarios and fixtures at both.
**Status:** answered. traffic-design decided all three (its
`decisions/engine-pack-signal-questions.yml`) and exported the result at `d247ce8c`, which
the engine now pins:
1. The pack exports the Gazis–Herman–Maradudin model with the set `nchrp-731-first-to-stop`,
   means only (δ 1.00 s, a 3.07 m/s²). The set says how a driver who stops brakes, not where
   drivers choose. Whether drivers' choices follow the model is open. The omissions list now
   covers every model; its gap was a generator bug.
2. MOBIL is exported with b_safe, Δa_th and Δa_bias. p is left out as open.
3. The fixture `lankershim-discharge-headway` (2.09 s, band 2.01–2.19) runs on the scenario
   `lankershim-queue-discharge`, which carries the finding's queue rules. Webster's lost time
   and saturation flow are declined: the corpus holds them as site inputs, not values.

---

city-engine is a simulation engine that reads traffic-design only through its engine pack
(`.yidam/computed/engine-pack.json`). It now runs IDM vehicles on a lane graph through a
fixed-time signal, on the pack's `lankershim-2005-pooled-fit` set. This raised three gaps.
Each is about what the pack exports. The corpus already holds the knowledge for each one.
Please decide each in the corpus's own voice: export something, add a fixture, record a claim
as open, or decline. The engine figures below are evidence about the engine. They are not
evidence about streets or drivers, and they are not offered as claims for this corpus.

## 1. The stop-or-go decision at a signal change

When a signal stops being green, the engine has each approaching vehicle decide once whether
to stop. It stops if it can do so at a set deceleration from where it is. Otherwise it goes.
The pack exports no figure for that decision, so the engine uses 3.05 m/s² as a labelled
gameplay default. That figure matches the input `design-parameter/yellow-change-interval.yml`
uses for yellow timing. The IDM set's own b, 1.086 m/s², would send through every vehicle
within about 184 m of the line.

The corpus holds what the engine needs:
- `model/gazis-herman-maradudin-dilemma-zone.yml` gives the minimum stopping distance
  x_c = v·δ + v²/(2a), and tags it verified.
- `finding/nchrp-731-brake-response-deceleration.yml` gives drivers stopping at yellow onset
  a mean brake response of 1.00 s and a mean deceleration of 3.07 m/s², with 15th–85th
  percentiles. These are verified.

The Gazis–Herman–Maradudin model is not in the pack. It is also not among the models
`engine-pack-omissions.yml` lists as left out. Two other models are missing from both:
`model/hcm-2010-roundabout-entry-capacity.yml` and
`model/nist-tn-1839-stair-exit-flow-correlation.yml`. The engine has no use for those two yet.

**Question:** should the pack export the Gazis–Herman–Maradudin model with an NCHRP 731
parameter set (δ, a, and their percentiles)? If it should not, why is it missing from the
omissions list, along with the other two? The finding notes that only drivers who chose to stop were measured. If that
bias rules the set out for deciding stop or go, the engine would like the corpus to say so.
With δ exported, the engine's decision would add the reaction distance v·δ, which it now
leaves out.

## 2. MOBIL is in the corpus but not in the pack

The engine's lane graph has multi-lane links, but vehicles never change lane. The pack
exports no lane-change model, and the engine will not stand a whole behavioural model in for
one as a gameplay default. `model/mobil-lane-changing.yml` is in the corpus.
`engine-pack-omissions.yml` gives two reasons it is left out:
- the model: "no formulation line carries [verified] or [inference]";
- `parameter/mobil-lane-changing-p.yml`: "distribution swept without the values the schema
  needs for it".

The node's formulation states the safety and incentive criteria. It also states the values
Kesting, Treiber and Helbing used with the IDM (Δa_th 0.1 m/s², b_safe 4 m/s², Δa_bias
0.3 m/s², p from 0 to 1). None of these lines is tagged. The node says real drivers'
politeness is open.

**Question:** can the formulation and the Table 1 values be tagged, so that the pack exports
MOBIL with p either as a swept range in the schema's terms or left out as open? If p stays
open, the engine can run on a labelled gameplay default for p alone. The safety and incentive
rules would then still come from the corpus.

## 3. Queue discharge: a fixture for the Lankershim set

`finding/lankershim-queue-discharge.yml` measures queued through cars on the same street
the exported IDM set was fitted to. From the fourth position on, the mean headway is 2.09 s,
about 1,720 per lane per hour of green. Its 95% interval is 2.01–2.19 s. The finding tags
this verified. The pack has no fixture for it.

The engine runs one oversaturated approach: a 60 s cycle, 30 s green, a vehicle every
2.5 s. It is a single lane on the exported set, and an exit lane with no traffic. Measured
the same way, from the fourth crossing in each green, it discharges at **1.72 s over 700
headways**, about 2,100 per hour of green. That is 18% shorter than the measured mean and
outside its interval. Source: `cargo run --release -p conformance --example arterial`, at
city-engine `35f233a`.

The engine may be the cause. Its junction has no length, its vehicles have no reaction
delay, and the set's a, b and v0 are, in the IDM node's words, loosely pinned. A fixture would
let the engine find out where the gap is, rather than tuning against an unexported number.

**Question:** should the pack carry a fixture pairing the discharge headway with
`lankershim-2005-pooled-fit`? It would give the measure (mean headway from the fourth
position, timed at the line) and the band (the bootstrap interval, or another the corpus
prefers). It should also say what the engine must reproduce for the comparison to hold: the
start-up rule, how a car held up past the line is dropped, and whether the downstream road is
clear. If one street's morning peak is too narrow a base for a fixture, a sentence saying so
would settle it.

The same finding bears on `model/webster-optimum-cycle-length.yml`. The pack exports
Webster's two coefficients, but neither of its inputs: the lost time L, or the saturation
flows behind the flow ratio Y. The engine therefore cannot time a signal by it. If the
corpus holds a saturation flow and a lost time it would stand behind as exportable values,
even as a prevailing rate for one street, exporting them would let the engine use Webster.
If it holds neither, the engine will treat both as gameplay defaults.
