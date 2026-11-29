---
name: "Draft open question: export ITE 710's employees per 1,000 sq ft GFA"
description: The engine's draft open question for land-use-activity asking its pack to export the office node's verified employee density, whether the corpus holds one for retail, and whether the light industrial node's figure would be exported.
type: document
location:
  - kind: file
    value: .yidam/asks/land-use-activity/office-employee-density.md
---

Read at commit ccf905a3, against land-use-activity at 3a58d626. It says the general office
building node holds ITE 710's 3.3 employees per 1,000 sq ft GFA at [verified], with whether office
space a worker has changed since the 2000s at [open], and that the pack exports the office's trip
rates and not the density; that the shopping center node gives no employee count and the light
industrial node's 0.9 is at [inference]. It says the engine reads the office figure around the
pack from 6aa8af8f, takes it for retail as a labelled default, and keeps the 24 median for trips
ending at a gate. It asks three things: whether the capability will export the office figure in
`1/(1000 ft^2 GFA)`; whether the corpus holds or would look for a retail figure per GLA; and
whether the light industrial figure would be exported. It cites the work density probe's play
densities, 99.8 to 283.3 employees a commercial/industrial acre. Nothing in it has been written to
land-use-activity.
