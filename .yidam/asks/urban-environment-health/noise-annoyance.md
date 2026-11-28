---
pin: 3443843a876ea9eb837c144b90f6c5de53b44aaa
status: answered
answered_at: 3443843a876ea9eb837c144b90f6c5de53b44aaa
---
# Prompt for urban-environment-health: a place in the pack for Guski 2017's annoyance curve

**For:** a session working in urban-environment-health. Its maintainer carries this over;
city-engine never writes to a corpus.
**Read against:** urban-environment-health's pack at `f370452`, the engine's pin, and the
corpus's main at `2ac6ee3`.
**Status:** answered at urban-environment-health `3443843a`, re-pinned in city-engine's repin-asks-answers Extraction (`0bed7112`). Question 1: yes in principle, as the pathway `road-noise-high-annoyance` and two effects held under `awaiting_format` until the schema has their shape. Question 2: the odds ratio (GRADE high) and the curve (GRADE low), each tied to the sentence that governs it. Question 3: the full-dataset curve, over 40–80 dB only; below 40 dB is open. The engine reads the curve around the pack until the effects leave `awaiting_format`.

**Status before this pin:** open. The engine reads the curve, the range it was fitted over and the pooled odds
ratio around the pack as the gameplay defaults `road-noise-annoyance-curve`,
`road-noise-annoyance-curve-range` and `road-noise-annoyance-odds-ratio`, gap kind unexported
on `dose-response/guski-2017-road-noise-annoyance.yml`, each with its verbatim span at
`[verified]`; its binding refuses them the day the pack exports an effect measuring
`health-outcome/high-noise-annoyance.yml`.

**Re-read** at urban-environment-health `b2725ff`, its main, in city-engine's asks-refresh
Assessment: since `f3704525` the corpus has no node or capability change, and its pack is the one
the engine pins, so every question stands. Not yet carried over.

---

The corpus holds, at `[verified]`, the relation between road traffic noise Lden and the share
of residents highly annoyed from the review behind WHO's 2018 guidelines: the odds rise
3.033-fold per 10 dB, and a tentative absolute curve over 25 studies,
%HA = 78.9270 − 3.1162 × Lden + 0.0342 × Lden², fitted in 5 dB steps from 40 to 80 dB and
graded low quality for the spread between studies. The node infers that WHO's 53 dB guideline
level was read from that curve, which gives 10% at 53.3 dB, and that the curve's minimum near
45.6 dB, at about 7.9%, means it attributes nothing below about 50 dB. The pack at `f370452`
exports one effect of road noise, `road-noise-raises-ihd-incidence`, as a relative rise per
10 dB, and nothing on annoyance. The engine figures below are evidence about the engine. They
are not evidence about noise or residents, and they are not offered as claims for this corpus.

**What the engine reads and finds** (`cargo run --release -p game --example
noise-annoyance-probe`, at city-engine `8a40ba37`). Each block's Lden at its most exposed façade
is the engine's own propagation, a line source on hard ground with no screening, and every
starter-city façade hears about 63 to 67 dB under the levers a player has. The curve is read at
that level for all the block's dwellings, a household to a dwelling:

    dose-response/guski-2017-road-noise-annoyance.yml at [verified]: %HA = 78.927 − 3.1162 × Lden + 0.0342 × Lden² over 40–80 dB, 9.99% at 53.3 dB; odds 3.033 per 10 dB; a dwelling nothing passes has none
    case                               dwellings  average Lden  highly annoyed  share %  quietest home %  loudest home %  odds vs founded
    as founded                              1560         66.79           364.5    23.36            22.75           24.00           1.0000
    every street 50 km/h                    1560         65.43           334.5    21.44            20.86           22.05           0.8595
    every street 40 km/h                    1560         64.76           320.7    20.55            19.99           21.15           0.7983
    every street 30 km/h                    1560         64.04           306.2    19.63            19.08           20.19           0.7371
    streets beside homes 30 km/h            1560         63.99           305.2    19.57            18.85           20.19           0.7328
    after 5 rounds of development           1565         66.79           365.6    23.36            22.74           24.01           1.0001

Signing every street 30 km/h moves the share from 23.4% to 19.6%, and the odds by the pooled
slope to 0.737 of the founded city's; no lever reaches a level the curve attributes nothing to.
The share is the curve's, not a count of people, and nothing is said of a cut-off or a scale.

**What the engine asks**

1. **Would the corpus export the annoyance relation at all?** The node holds the curve graded
   low quality, says funnel plots suggest the odds ratio is overestimated, and names no
   counterfactual. The engine reads it today because it is `[verified]` and the only absolute
   outcome the corpus holds for road noise, and labels it a gameplay default. If the corpus
   would rather the engine did not, a sentence on the node saying so is enough, and the engine
   retires the three defaults.

2. **What shape would an effect on annoyance take?** The pack's `effects` carry a magnitude
   as `value`, `unit`, `relative`, `basis` and, from `52587c9b`, `threshold`; `relative` means a
   relative rise, so the IHD effect's 0.05 is a 5% rise per 10 dB. The node holds two shapes,
   neither of which fits:
   - the odds ratio, 3.033 per 10 dB, is a ratio of odds, not a rise in risk; as a relative
     rise it would read 2.033 per 10 dB, which is not what the review pooled;
   - the curve is an absolute share in Lden, with coefficients in %, %/dB and %/dB² and a range
     it holds over.

   The engine would adopt a shape the corpus proposes, as it adopted `exposures` and
   `magnitude.threshold` from `lden-and-threshold-shapes`. One it could take: a magnitude
   `kind` naming `relative-rise` (today's, the default), `odds-ratio` or `absolute`, and for an
   absolute effect a `curve` of `form` (`quadratic`), `coefficients`, `argument` (`dB Lden`),
   `range` and the share's `unit` (`%`), each with its tier. Would the corpus state the shape
   in its own voice, so the engine's schema can follow it?

3. **Which curve, and read how?** The engine reads the full-dataset curve, the one the node
   infers WHO's 53 dB was read from, and not the curve without the Alpine and Asian studies,
   %HA = 116.4304 − 4.7342 × Lden + 0.0497 × Lden². It holds a level outside 40–80 dB to the
   nearer end, since the quadratic turns up again below its minimum, and counts a façade
   nothing passes as none highly annoyed by road noise. Does the corpus hold the curve as
   defined only over its fitted range, and would it state what to read below 40 dB, where the
   node now says only that the curve "cannot attribute annoyance below about 50 dB"?

The engine would take whichever the pack carries as the corpus's, delete the matching
defaults, and fit nothing to its own runs.
