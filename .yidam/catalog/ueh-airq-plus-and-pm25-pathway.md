---
name: urban-environment-health's AirQ+ model and traffic PM2.5 pathway
description: urban-environment-health's nodes on WHO AirQ+, the traffic PM2.5 mortality pathway and the PM2.5 annual mean exposure, read in the sibling corpus at the engine's pin, for what the engine would need to run AirQ+ on its emissions.
type: document
location:
  - kind: file
    value: ../urban-environment-health/.yidam/corpus/model/who-airq-plus.yml
  - kind: file
    value: ../urban-environment-health/.yidam/corpus/exposure-pathway/traffic-pm25-mortality.yml
  - kind: file
    value: ../urban-environment-health/.yidam/corpus/exposure/pm25-annual-mean.yml
---

Read at urban-environment-health cd5c3380, the engine's pin, with `git show`, and nothing
written. The AirQ+ node gives, as verified, "Attributable cases = attributable proportion ×
baseline incidence × population at risk", counting exposure "above a cut-off concentration
the user enters", and infers "It takes concentrations as given, so the emission and dispersion
stages of a pathway are outside it." The pathway's chain, held at [inference], runs "Vehicle
activity (traffic-design) → non-exhaust and exhaust PM2.5 per veh-km → dispersion to the
residential annual mean → inhaled dose → raised natural-cause mortality"; it gives measured
non-exhaust PM2.5 contributions below 1 µg/m³ and infers that at those increments "the 8% per
10 µg/m³ gives a relative risk raised by well under 1%". The exposure is "The annual mean mass
concentration ... at the residential address". No node at the pin, in this corpus or in any
other the engine binds, has dispersion or concentration in its name; traffic-design's three
matches are crowds and platoons dispersing. The pack copied at packs/urban-environment-health.json
exports AirQ+'s who-europe-2020 set, a cut-off of 10 µg/m³ and a relative risk of 1.062, and no
baseline incidence, population or background concentration. Its figures are
urban-environment-health's claims; this corpus cites them only to say what the engine does not
have.
