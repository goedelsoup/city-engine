---
name: "Draft open question: what urban-environment-health's source terms need to run"
description: The engine's draft open question for urban-environment-health on the non-exhaust PM2.5 Tier 2 set's missing factors and the CNOSSOS rolling-noise coefficients.
type: document
location:
  - kind: file
    value: docs/open-questions/urban-environment-health-pack-requests.md
---

Read at commit 5f56626. It says the engine runs the non-exhaust PM2.5 source term's tier-1 set
from 5652e4c and cannot run tier-2 as exported: "With `f_r_pm25` and no road-wear `ef_tsp`,
Tier 2 gives no road-wear PM2.5 at all", and the tyre and brake speed factors stop at 40 km/h.
It asks whether the guidebook gives a road-wear TSP factor and a speed correction at 40 km/h and
above for the pack to export, and which car the tier-2 set is for. It adds that the CNOSSOS
rolling-noise set exports no A_R or B_R. Nothing in it has been written to
urban-environment-health.
Revised at 5de6029 after the corpus's omissions file was read: the corpus holds EF_R and the
CNOSSOS coefficients, so it now asks whether EF_R is per vehicle-kilometre and what unit the
coefficients carry, and adds two questions on the stage between emission and AirQ+: whether
the corpus means to hold dispersion to the residential annual mean, and a background, baseline
incidence and population at risk.
