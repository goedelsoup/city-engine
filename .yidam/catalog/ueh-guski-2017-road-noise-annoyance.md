---
name: urban-environment-health's Guski 2017 road noise annoyance node
description: urban-environment-health's dose-response node on road traffic noise and high annoyance, and the outcome node it predicts, read in the sibling corpus at the engine's pin, for the curve, its range and the odds ratio the engine pack leaves out.
type: document
location:
  - kind: file
    value: ../urban-environment-health/.yidam/corpus/dose-response/guski-2017-road-noise-annoyance.yml
    description: the dose-response node
  - kind: file
    value: ../urban-environment-health/.yidam/corpus/health-outcome/high-noise-annoyance.yml
    description: the outcome node
---

Read at urban-environment-health f3704525, the engine's pin, with `git show`, and nothing
written. The dose-response node holds, as verified, that "The odds of being highly annoyed rise
3.033-fold per 10 dB (95% CI 2.592–3.549), pooling the logistic slopes of 19 studies; from
observed %HA at 50 and 60 dB in 12 studies the OR is 2.738 (1.880–3.987)", that "The logistic
slope is ln(OR), so the log-odds are linear in dB", and that "Funnel plots suggest the effect is
overestimated". It holds, as verified, that "The review also fits a tentative absolute curve
over 25 studies, a quadratic regression on modelled %HA in 5 dB steps from 40 to 80 dB:
%HA = 78.9270 − 3.1162 × Lden + 0.0342 × Lden², graded low quality for the spread between
studies (0.78% to 56.41% at 65 dB). Without the five Alpine and ten Asian studies it is
%HA = 116.4304 − 4.7342 × Lden + 0.0497 × Lden²." It infers that the full-dataset curve
"reaches 10% at 53.3 dB, which is WHO's 53.3 dB for 10% highly annoyed", so the guideline was
read from it, and that the curve "has its minimum near 45.6 dB, at about 7.9%, so it does not
fall to zero and cannot attribute annoyance below about 50 dB". Its properties give
functional_form log-linear, relative_risk 3.033 with the interval 2.592–3.549, increment 10 dB
Lden, exposure_range "40–80 dB Lden for the curve; study ranges 16–83 dB Lden", averaging_period
annual and no counterfactual named by the review; it takes-dose-of
exposure/road-traffic-noise-lden.yml and predicts-risk-of health-outcome/high-noise-annoyance.yml.
The outcome node holds, as verified, that highly annoyed residents are those "choosing a high
position on the scale: by the de facto standard the upper 28%, by the ICBEN recommendation the
upper two steps of a five-point verbal scale", that studies differ in the cut-off, and infers
that the outcome "is a change in wellbeing reported by the person, not a diagnosis". The pack
copied at packs/urban-environment-health.json exports no effect on either node. Its figures are
urban-environment-health's claims; this corpus cites them only for what the engine reads around
the pack.
