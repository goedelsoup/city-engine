---
name: "Draft open question: units for land-use-activity's trip rates and screens"
description: The engine's draft open question for land-use-activity on mapping its trip-rate and screen units to the engine's, and on the area basis of Clifton's coefficients.
type: document
location:
  - kind: file
    value: docs/open-questions/land-use-activity-area-units.md
---

Read at commit a49d9fa. It says the engine's schema lists, from 17c6271, units that fit 17 of
the 44 parameters land-use-activity leaves out for their unit, and tables the mapping for each:
the ITE rates to `1/(1000 ft^2 GFA)`, `1/(1000 ft^2 GLA)` and `1/dwelling`, and the NCHRP 684
and 758 screens to `ft^2`, `acre`, `count`, `min` and `h/d`. It asks whether Clifton's
"vehicles per 1000 sq. ft. area" is per gross floor area, and whether a pack should carry a
coefficient per unit of a measure with the measure's unit beside it. Nothing in it has been
written to land-use-activity.
Marked answered at commit 6f0a480. land-use-activity's pack at 96077cdc maps the ITE rates per floor
area and per dwelling, and the screens, to the engine's units. Nine ITE average rates, per
employee, student or vehicle fueling position, stay out for units the schema does not list. Its phase says "Clifton's rates are per gross floor area", but
the parameter nodes keep "vehicles per 1000 sq. ft. area", and its decision 86e87f9 leaves
"Clifton's unnamed area and its slopes out".
