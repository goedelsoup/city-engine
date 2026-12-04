---
pin: 6024615042aef789d1757fed5fc590c35e980c2c
status: answered
answered_at: 6024615042aef789d1757fed5fc590c35e980c2c
---
# Prompt for civic-infrastructure: the inch and the psi, Table 4-9's thicknesses and the baseline moduli

**For:** a session working in civic-infrastructure. Its maintainer carries this over;
city-engine never writes to a corpus.
**Read against:** civic-infrastructure at `9db9476`, the engine's pin: its
`.yidam/computed/engine-pack-omissions.yml`, the `UNITS` table in
`.yidam/capabilities/engine-pack.py`, `model/hers-pavement-improvement.yml` and its six
`parameter/hers-pavement-improvement-df-flexible-<band>-esal.yml` nodes,
`model/aashto-1993-flexible-structural-number.yml` and its two
`parameter/aashto-1993-flexible-structural-number-m-r-<soil>-clay.yml` nodes.
**Status:** answered at civic-infrastructure `6024615`, re-pinned in city-engine's
repin-civic-infrastructure Extraction (`f8eff523`). The generator maps `in` and `psi`: the HERS-ST
set carries the six Table 4-9 thicknesses and the AASHTO set both moduli, at verified. From
`2691ed98` the binding reads the thicknesses from the pack and the six defaults are retired, and
`pavement-subgrade-resilient-modulus-psi` names `m_r_silty_clay` in place of its 7,500.

**Status before this pin:** drafted in city-engine's inch-unit Extraction, from main at `5befabac`; the psi
added in its psi-unit Extraction, from main at `c184440f`. The engine's half is done for both:
the schema holds `in` from city-engine `7f56928c` and `psi` from `00053a55`; the binding reads
the six thicknesses from the pack from `c06c2a4a` and picks the modulus from it from `3a74251f`.
Ready to carry over. Not yet carried over.

**Re-read** at civic-infrastructure `d8b44cf`, its main, in city-engine's asks-refresh Assessment:
the generator's unit table still maps only "per inch", the six thicknesses are still omitted for
"in" and both moduli for "psi", and the eight parameter nodes stand under the names asked. Ready to
carry over. Not yet carried over.

---

city-engine reads civic-infrastructure through its engine pack. The pin's omissions file leaves
out eight parameters for a unit: the six HERS-ST Table 4-9 thicknesses, each because "unit 'in'
has no engine unit", and the AASHTO 1993 equation's two subgrade moduli, each because "unit 'psi'
has no engine unit". With both mapped one parameter would stay out, the design-ESAL node's N(t0),
for its standing. Nothing here is a claim about pavements or soils. It is about what the pack
lets an engine run.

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

The AASHTO 1993 model node exports its equation whole, the regression's constants and the
reliability deviates, and two of its parameters stay out. They are FHWA's seasonally adjusted
baseline soils from NHI-05-037, each `standing: verified`, `unit: "psi"`, `distribution: point`,
`basis: chosen`: M_R 7,500 psi for the non-expansive silty clay (A-7-5/MH) of the baseline, and
3,800 psi for the soft clay the guide weakens it to, "even lower than the NCHRP 1-37A default
values for an A-7-6/CH material". The silty-clay node holds at `[open]` what a given city's
subgrade is, and its drainage. The equation takes log10 of M_R in psi, so an engine that
designs with it holds the modulus in that unit whatever the pack's SI.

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
2. **A psi in the `UNITS` table.** Would the corpus map `"psi"` to the schema's `psi`, and
   regenerate? Read by the generator at the pin, the two moduli would export in the AASHTO set as
   `m_r_silty_clay` and `m_r_soft_clay`, point values in `psi` at `verified`, each node's value a
   figure on its own line in the properties `[inference]`. The engine would then name one of
   them where it now holds a figure of its own: its subgrade entry would read
   `value = "m_r_silty_clay"`, the baseline's soil, and the 7,500 it carries today would go. The
   export is not an answer to what a city's subgrade is, which the node holds open; it lets the
   engine's choice point at a node instead of standing beside nothing.

The engine's half is done. From city-engine `7f56928c` the pack schema's unit list holds `in`, a
thickness in inches converted to metres (×0.0254), the measure `1/in` multiplies; the schema is
`schema/engine-pack.schema.json`, `$defs/unit`. From `c06c2a4a` the binding reads the HERS set's
`df_flexible_<band>_esal` parameters where the set carries them, in inches and the whole table or
none of it, and refuses a thickness in any other unit, a band alone, and the pack's thicknesses
beside the gameplay defaults, naming the entries to delete; until the pack carries them it reads
the six defaults, `pavement-hers-thickness-*`, each its node's figure in `in`. From `00053a55`
the unit list holds `psi`, a pressure or modulus in pounds-force a square inch converted to Pa
(×6894.757293168), and from `3a74251f` the binding reads the subgrade entry
`pavement-subgrade-resilient-modulus-psi` as a quantity in `psi`, refusing a figure in any other
unit or in none; the day the AASHTO set carries `m_r_*` parameters it requires the entry to name
one of them, refuses a figure beside them, a name the set lacks and a modulus not in `psi`, and
designs at the one named, converted back to psi for the regression.

What the mapping would close: the six gameplay defaults, and item 1 of [the outstanding
prompt](outstanding.md). What it would not close: item 3's questions,
whether HERS's step holds for a city street designed by the AASHTO equation for its own ESALs and
when a street is designed again, and the node's own open reading of D_f, which Eq. 4.1 takes as
the one figure either way, so the engine's reading does not wait on it.

What the psi mapping would close: the figure in the engine's subgrade entry, which would become
the name of the baseline soil's node, and the modulus half of item 3. What it would not close: a
city's subgrade, `[open]` in the silty-clay node and absent from every corpus, so the entry
stays a gameplay default whichever node it names; nothing in play moves, since the baseline soil
it would name is the 7,500 psi it holds now.

## Engine evidence

Read at city-engine `8ba96f4c` by the `street-redesign-probe` example, the six figures as the
defaults hold them put HERS's floor at 4.5 for the 49 starter streets forecast under 2 million
ESALs and 5.25 for the 31 over, against structural numbers designed at 2.89 to 3.41; a street
raised so at its first resurfacing lasts 146 to 423 years at its day's ESALs. At `c06c2a4a` the
game's test carries the same six figures into the pack in `in`, with the defaults deleted, and
the binding reads the same rule from them; carried per inch, or one band alone, or beside the
defaults, it refuses. At `3a74251f` the `street-design-probe` example takes a modulus in psi
as its second argument: on the soft clay's 3,800 over the same 15 years the starter streets'
structural numbers run 3.75 to 4.38, median 3.94, against 2.89 to 3.41, median 3.05, on the
7,500 the game designs at, and still under HERS's floors of 4.5 and 5.25; the game's test
carries both moduli into the AASHTO set in `psi` and the binding designs at whichever the entry
names, the soft clay thicker. These figures are evidence about the engine, never about
pavements or soils.
