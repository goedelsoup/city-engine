---
name: civic-infrastructure's distribution transformer peak load node
description: civic-infrastructure's load-condition node on the peak load a distribution transformer carries against its nameplate, read in the sibling corpus at the engine's pin, for DOE's first-year peak triangle, its per-unit loads and Dominion's measured peak mode, which the engine pack leaves out.
type: document
location:
  - kind: file
    value: ../civic-infrastructure/.yidam/corpus/load-condition/distribution-transformer-peak-load.yml
    description: the load-condition node
---

Read at civic-infrastructure 9db9476c, the engine's pin, with `git show`, and nothing written.
The node holds, as verified, that for its efficiency rulemaking DOE "selected a distribution of
initial peak loadings that had a median of 85 percent, a minimum of 50 percent, and a maximum of
130 percent", kept in 2021 as "consistent with peak load in the supplied utility load data", and
that after installation "load grows 0.5% a year up to 50%". It holds, as verified, that "The
April 2024 final rule kept the distribution. It describes it as "a triangular distribution
between 50 and 130 percent of a transformer's capacity, with a mean of 85 percent"", and infers
that "A triangle on 50–130 with a mean of 85 peaks at 75, which matches the 2021 figure's peak
at 75–80%. Its median is then about 83, so the two descriptions cannot both be exact, though they
differ by only a couple of points". For small single-phase units it holds DOE's mean initial peak
load of 0.60, mean RMS of 0.27 and mean per-unit load of 0.16, and infers that "the per-unit load
is the RMS factor scaled by the peak". It holds, as verified, that "The annual average load is far
lower than the peak. DOE's 2021 per-unit loads run 0.27–0.32 of nameplate across five
representative units, down from 0.34–0.44 in 2013. They rest on hourly loads from more than
60,000 transformers in Virginia and parts of North Carolina (Table 2.8.1; p. 7-6)". It holds, as
verified, that "Dominion Energy's 2018 30-minute meter loads on 60,725 transformer banks give a
peak kW to nameplate kVA ratio with a mode of 0.46, and a spread of 0.24–0.93 at half the mode's
count. The modes are 0.51 for residential banks, 0.53 for mixed use, and 0.41 for commercial
banks with zero loads set aside", and that Kissimmee Utility Authority's 2020 AMI peaks put 2,104
of 7,858 single-phase units over 80% of rated kVA. It infers that the peak distribution "is an
input DOE selected, not a published tabulation of measured peaks", that whether DOE's median and
Dominion's mode agree "cannot be judged from what is held, and is [open]", and holds its
magnitude as open: "Peak loading as a fraction of nameplate varies by utility and feeder; no
representative figure is held". It holds no hourly load shape, and is defined-by
standard/ieee-c57-91-transformer-loading-guide.yml. The pack copied at
packs/civic-infrastructure.json exports no parameter from the node. Its figures are
civic-infrastructure's claims; this corpus cites them only for what the engine reads around the
pack.
