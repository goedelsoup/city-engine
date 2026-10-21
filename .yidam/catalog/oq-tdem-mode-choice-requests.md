---
name: "Draft open question: what travel-demand's mode-choice models need to run"
description: The engine's draft open question for travel-demand on McFadden's priced coefficients and Koppelman and Bhat's unheld ones.
type: document
location:
  - kind: file
    value: docs/open-questions/travel-demand-mode-choice-requests.md
---

Read at commit 404e9c9. It says neither of travel-demand's exported mode-choice models can be
run from its pack: McFadden's car–bus logit exports only `auto_constant`, and Koppelman and
Bhat's nested logit only its two nest parameters. Of McFadden's six omitted coefficients,
"Every one of them carries dollars", and no node states their price year. Koppelman and Bhat's
specification divides cost by income and has time in minutes, "So most of this model would need
no price year", but the corpus holds none of its coefficients beyond the nest parameters. It
asks whether the corpus means to hold Model 26W's coefficients, what price year McFadden's
dollars are in, and whether "not values to transfer" should mark the sets. Nothing in it has
been written to travel-demand.
Marked answered at commit 6f0a480. travel-demand's phase ending at f1bd971 holds "Model 26W's
coefficients ... in the units Table 9-3 prints, money in 1990 cents and dollars". It holds
that "McFadden's paper names no price year, so that stays open", and that "no source read says
either model's values do or do not transfer".
