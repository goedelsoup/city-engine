---
name: urban-environment-health's road noise Lden and heart disease pathway
description: urban-environment-health's nodes on road traffic noise as a façade Lden and on road noise raising the incidence of ischaemic heart disease, read in the sibling corpus at the engine's pin, for the indicator's penalties and the effect's threshold that the engine pack leaves out.
type: document
location:
  - kind: file
    value: ../urban-environment-health/.yidam/corpus/exposure/road-traffic-noise-lden.yml
    description: the exposure node
  - kind: file
    value: ../urban-environment-health/.yidam/corpus/exposure-pathway/road-noise-ischaemic-heart-disease.yml
    description: the pathway node
---

Read at urban-environment-health 2d04b462, the engine's pin, with `git show`, and nothing
written. The exposure node holds, as verified, "The day–evening–night level of road traffic
noise at the most exposed façade of the dwelling, outdoors. It is an A-weighted level averaged
over 24 hours, with a 5 dB penalty added to the evening and 10 dB to the night, held as a
long-term, typically annual, average." It names no hours for the day, evening and night. The
pathway node holds, as verified, that in nine Danish and Swedish cohorts "The curve suggests a
threshold at 54 dB, with 1.05 (1.02–1.08) per 10 dB above it", and infers that WHO's 8% "is
near what these cohorts show above about 55 dB, not over the whole 40–80 dB range". It puts the
pooled effect at "4.1% (2.3–5.9%) per 10 dB". The pack copied at
packs/urban-environment-health.json exports the effect road-noise-raises-ihd-incidence as 0.05
relative per 10 dB at inference, with the threshold only in its basis text, and exports neither
the 5 dB nor the 10 dB penalty. Its figures are urban-environment-health's claims; this corpus
cites them only for what the engine reads around the pack.

Read again at 5ad1102. exposure/road-traffic-noise-lden.yml holds Annex I's default hours: "The
day is 12 hours, the evening 4 and the night 8, by default 07.00 to 19.00, 19.00 to 23.00 and 23.00
to 07.00 local time. A Member State chooses when the day starts, and may shorten the evening by one
or two hours and lengthen the day or night to match", at verified, held since 4fb28bf. The pack
still exports none of the node's figures.
