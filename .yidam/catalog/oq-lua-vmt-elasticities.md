---
name: "Draft open question: elasticities for land-use-activity's VMT effects"
description: The engine's draft open question for land-use-activity on giving its density and destination-accessibility effects on VMT a magnitude, and on which of Ewing and Cervero 2010 and Stevens 2017 governs.
type: document
location:
  - kind: file
    value: docs/open-questions/land-use-activity-vmt-elasticities.md
---

Read at commit 0c4e66d6. It says the pack at 5098ad42 exports density-decreases-vmt and
destination-accessibility-decreases-vmt with the sign decrease and land-use-mix-vmt-sign-disputed
with the sign mixed, none with a magnitude, though the schema has one. It lists the corpus's
eight effect estimates, among them −0.04 for density from Ewing and Cervero 2010 and −0.22 from
Stevens 2017. It asks whether the two effects could carry an elasticity, unit 1 and relative,
which estimate governs or whether both are exported, which measure of destination
accessibility the effect stands for, and whether the mix effect stays a sign. It says the
engine would set any elasticity beside what it does and fit nothing to it. Its engine evidence
is the density VKT probe at 0c4e66d6. Nothing in it has been written to land-use-activity.

Re-read at 1110e5f5. Its status says it is answered at d1f781c, the engine's
re-pin. Density exports two effects with elasticities, −0.04 and −0.22, neither held as
governing; destination accessibility exports −0.2 against job accessibility by auto, distance
to downtown not exported; land-use mix stays mixed with no magnitude. The density and
accessibility probes print them beside the engine's figures, fitted to nothing.
