# Prompt for civic-infrastructure: the inch, and Table 4-9's thicknesses

**For:** a session working in civic-infrastructure. Its maintainer carries this over;
city-engine never writes to a corpus.
**Read against:** civic-infrastructure at `9db9476`, the engine's pin: its
`.yidam/computed/engine-pack-omissions.yml`, the `UNITS` table in
`.yidam/capabilities/engine-pack.py`, `model/hers-pavement-improvement.yml` and its six
`parameter/hers-pavement-improvement-df-flexible-<band>-esal.yml` nodes.
**Status:** drafted in city-engine's inch-unit Extraction, from main at `5befabac`. The engine's
half is done: the schema holds `in` from city-engine `7f56928c` and the binding reads the six
from the pack from `c06c2a4a`. Ready to carry over. Not yet carried over.

---

city-engine reads civic-infrastructure through its engine pack. The pin's omissions file leaves
out the six HERS-ST Table 4-9 thicknesses, each for one reason: "unit 'in' has no engine unit".
Nothing here is a claim about pavements. It is about what the pack lets an engine run.

## What the corpus already says

The HERS node holds, at `[verified]`, that every resurfacing or reconstruction sets the
structural number to at least NEWSNC1 + NEWSNC2 · D_f, Eq. 4.1, and holds open whether D_f is
the overlay alone or the pavement after improvement. Its six Table 4-9 nodes give D_f for a
section forecast to carry up to 50,000, 150,000, 500,000, 2,000,000 and 7,000,000 ESALs over its
design life, and over 7,000,000: 1.5, 2.5, 3.0, 4.0, 5.0 and 5.5 inches, each `standing:
verified`, `unit: "in"`, `distribution: point`, with its value stated in the sentence that opens
the description and tagged there. The pack exports the rule's coefficients, NEWSNC1 at 1.5
dimensionless and NEWSNC2 at 0.75 per inch (`1/in`, the node's reading, at `[inference]`), the
deficiency and reconstruction levels and the PSR a resurfacing adds, and not the thicknesses the
coefficient multiplies.

## What the engine asks

1. **An inch in the `UNITS` table.** Would the corpus map `"in"` to the schema's `in`, as the
   table maps `"per inch"` to `1/in`, and regenerate the pack? Read by the generator as it stands
   at the pin, the six nodes would then export in the HERS set as `df_flexible_50000_esal`,
   `df_flexible_150000_esal`, `df_flexible_500000_esal`, `df_flexible_2000000_esal`,
   `df_flexible_7000000_esal` and `df_flexible_over_7000000_esal`, each a point value in `in` at
   `verified`, since the omissions file names no other reason and each node's value sits on a
   line of its own with its tag within reach `[inference]`. The engine would read them from the
   pack where it now reads them around it, and the six entries that stand in for them would be
   deleted.

The engine's half is done. From city-engine `7f56928c` the pack schema's unit list holds `in`, a
thickness in inches converted to metres (×0.0254), the measure `1/in` multiplies; the schema is
`schema/engine-pack.schema.json`, `$defs/unit`. From `c06c2a4a` the binding reads the HERS set's
`df_flexible_<band>_esal` parameters where the set carries them, in inches and the whole table or
none of it, and refuses a thickness in any other unit, a band alone, and the pack's thicknesses
beside the gameplay defaults, naming the entries to delete; until the pack carries them it reads
the six defaults, `pavement-hers-thickness-*`, each its node's figure in `in`.

What the mapping would close: the six gameplay defaults, and item 1 of [the outstanding
prompt](civic-infrastructure-outstanding.md). What it would not close: item 3's questions,
whether HERS's step holds for a city street designed by the AASHTO equation for its own ESALs and
when a street is designed again, and the node's own open reading of D_f, which Eq. 4.1 takes as
the one figure either way, so the engine's reading does not wait on it. Two other parameters stay
out for a unit, the AASHTO equation's resilient moduli for silty and soft clay in `psi`; the engine
designs at its own `mr_psi` and asks nothing of them here.

## Engine evidence

Read at city-engine `8ba96f4c` by the `street-redesign-probe` example, the six figures as the
defaults hold them put HERS's floor at 4.5 for the 49 starter streets forecast under 2 million
ESALs and 5.25 for the 31 over, against structural numbers designed at 2.89 to 3.41; a street
raised so at its first resurfacing lasts 146 to 423 years at its day's ESALs. At `c06c2a4a` the
game's test carries the same six figures into the pack in `in`, with the defaults deleted, and
the binding reads the same rule from them; carried per inch, or one band alone, or beside the
defaults, it refuses. These figures are evidence about the engine, never about pavements.
