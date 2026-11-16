---
name: "Draft open question on the inch and civic-infrastructure's Table 4-9 thicknesses"
description: The engine's draft open question for civic-infrastructure asking it to map the inch in its engine-pack generator's UNITS table and regenerate, so the six HERS Table 4-9 thickness nodes export in the HERS set and the six gameplay defaults that stand in for them retire.
type: document
location:
  - kind: file
    value: docs/open-questions/civic-infrastructure-thickness-export.md
---

Read at its first commit, 0b082d7d. It is read against civic-infrastructure at 9db9476, the
engine's pin: the omissions file, the UNITS table of the generator, the HERS node and its six
Table 4-9 nodes. Its status says the engine's half is done, the schema holding `in` from
city-engine 7f56928c and the binding reading the six from the pack from c06c2a4a; ready to carry
over, not yet carried over.

It asks one thing: an `"in"` entry mapping to the schema's `in` in the UNITS table, as the table
maps "per inch" to `1/in`, and a regenerated pack. It reasons that the generator as it stands at
the pin would then export the six nodes in the HERS set as df_flexible_50000_esal,
df_flexible_150000_esal, df_flexible_500000_esal, df_flexible_2000000_esal,
df_flexible_7000000_esal and df_flexible_over_7000000_esal, each a point in `in` at verified,
since the omissions file names no other reason and each node's value sits on its own line with
its tag within reach, and marks that an inference. It records what the corpus already says, the
HERS rule at verified with D_f's reading open, the six figures 1.5, 2.5, 3.0, 4.0, 5.0 and 5.5
inches each at verified, and that the pack exports NEWSNC1 and NEWSNC2 and not the thicknesses the
coefficient multiplies. It says what the mapping would close, the six defaults and the
outstanding prompt's item 1, and what it would not: item 3's questions and the node's open
reading of D_f, which Eq. 4.1 takes as one figure either way; and that the two resilient moduli
in psi stay out for a unit the engine does not ask for. Its engine evidence is the street
redesign probe's figures at 8ba96f4c and the game's test at c06c2a4a, which carries the six into
the pack in `in` with the defaults deleted and reads the same rule, and refuses them per inch,
one band alone, or beside the defaults.

Re-read at 5c527a8e. Retitled to the inch and the psi, Table 4-9's thicknesses and the
baseline moduli. Read against adds the AASHTO model node and its two m_r nodes; the status adds
the psi-unit Extraction from c184440f and says the engine's half of both is done, psi in the
schema from 00053a55 and the binding picking the modulus from the pack from 3a74251f. The
opening counts eight parameters out for a unit and N(t0) as the one that would remain. "What the
corpus already says" gains the two moduli, verified, psi, point, chosen, 7,500 silty clay and
3,800 soft clay, the silty-clay node's open city subgrade, and that the equation takes log10 of
M_R in psi. Ask 2 asks for "psi" in UNITS, exporting m_r_silty_clay and m_r_soft_clay, the
engine's entry then reading value = "m_r_silty_clay" and its 7,500 going. What the psi would
close: the figure in the subgrade entry and the modulus half of item 3; what not: a city's
subgrade, open and absent, so the entry stays a default and nothing in play moves. The engine
evidence adds the street-design probe at 3,800 psi, 3.75 to 4.38 median 3.94 against 2.89 to
3.41 median 3.05, under HERS's floors, and the game's test carrying both moduli into the set.
