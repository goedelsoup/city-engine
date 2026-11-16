---
name: "Draft open question: how long Lankershim's queues ran, and the gap at the line beside the set's equilibrium"
description: The engine's draft open question for traffic-design on the 106 queues' lengths and crossing speeds by position, and on each counted car's gap at the line beside the pooled set's equilibrium gap.
type: document
location:
  - kind: file
    value: docs/open-questions/traffic-design-discharge-composition.md
---

Read at commit 4f5ee000, against traffic-design at 0bd97e7b. It follows the answered
head-and-exit draft with the discharge-composition runs. It asks six things, among them how
the 106 queues were distributed by length and whether the by_position entries could run as
far as the data count, whether the finding could give the crossing speed by position, whether
the scenario should carry the street's arrival rate or queue lengths, and "For the 318 counted
cars, what was each one's gap to the car ahead as its front crossed, beside the set's
equilibrium gap at its speed?" It says the engine keeps the harness's 2.5 s arrival headway
and takes the platoon's compression under equilibrium for the model's form at inference.
Nothing in it has been written to traffic-design.
