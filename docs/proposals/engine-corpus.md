# Proposal: a corpus in this repo that tracks the engine's own design and work

**Status:** every step of [Order](#order) done; step 6 was the engine-corpus section the overlay
appended to the README. A dry run in a throwaway clone passed the gate,
and the same commits were fast-forwarded here (`a077983` overlay to `5a89b61`). `engine-state`
was implemented in `5ab7442` and first run in `414fc8a`. The `seed-engine-corpus` phase took
the corpus from 14 nodes to 48 on `phase/seed-engine-corpus`. Step 5 is the
`mirror-corpus-ontologies` phase. The run differed from this text in nine ways:
- `README.md` and `.gitignore` were merged rather than restored: the engine's README keeps its
  text, with a section on the corpus appended; `.gitignore` keeps `target/` under yidam's rules.
- `drafted-as` became a `source_path` property, and `engine-choice` gained `stands-in-for`
  corpus-binding.
- Genesis seeded 14 nodes, not about 40; the rest is the `seed-engine-corpus` phase.
- The divergence state that is not yet explained is `unexplained`, not `open`, which lint reads
  as an evidence tag.
- `[object] paths` uses `docs/**` and adds `README.md` and `.gitignore`, because engine commits
  keep the README truthful as they go
  ([.yidam/decisions/registers.yml](../../.yidam/decisions/registers.yml)).
- The dry-run checks answered:
  - a repo-relative `kind: file` location is accepted;
  - no out-of-repo location was needed;
  - `lint --commits` honours `[object] paths`, and flags a mixed commit as a warning only;
  - a corpus cannot declare its own REGEN generator, so the README's pack table stays
    hand-written, with `engine-state` as the check against it.
- `engine-state` is Rust, a binary in the `conformance` crate, not Python. A Python calculator
  would have been a second parser of packs and the baseline beside the engine's own, which the
  prelude warns against ("a second parser is a second answer"). The cargo build in `yidam run`'s
  scratch tree took 10.6 s in the trial, not the rebuild cost feared below.
- Seeding came to 48 nodes in all, against about 40 planned:
  - 13 design decisions: the 4 from `docs/decisions.md`, the 2 seeded at genesis, and 7 more
    from commit history. Two not in the list below came out of the divergences: SplitMix64 is
    kept, and bottleneck capacity comes from the one exported model. Each settles a
    divergence.
  - 6 components, not 7: the three crates plus sim-core's idm, pedestrian and handover modules.
  - 4 divergences: the three drafts, plus the `occ_base` question as a divergence whose label
    started with `? `. It was never drafted: land-use-activity settled it itself, and the
    re-pin at `5479913` (`9e5390c`) let it close as resolved.
  - `docs/decisions.md` keeps its section numbers in the pointer, because code comments cite
    `§2`.
- The mirror is not under `mirrored/<corpus>/`. `check-diff` reads only the top of
  `.yidam/corpus/`, and yidam names a class by its file stem, so `mirror-ontologies` (a binary
  in the `pack` crate) writes one file per class name there, names only, merged across corpora,
  each with a header naming its sources. `check-mirror` is its `--check` mode. Why the other
  layouts failed is the design decision `check-diff-reads-mirrored-class-names`.
**Builds on:** [yidam-overlay.md](yidam-overlay.md). This uses the same overlay at the same pin
(yidam `960ceae`, cli 0.19.0), with one change. There, city-engine declared no ontology of its
own (option (a)). Here it declares one, about the engine and not about cities, and keeps the
mirrored corpus ontologies for `check-diff` as well.

## What the corpus answers

**Question:** *What is the engine built to do, why is it built this way, and how well does it
reproduce what the corpora claim?*

It holds:
- the design decisions, from the four in [`docs/decisions.md`](../decisions.md) to the ones
  that so far live only in commit messages;
- the contract with the corpora: the schema, units, distribution kinds, scenario kinds and
  measures;
- the state of each corpus binding: its pin, what that pin made runnable, and what it still
  lacks;
- the engine's divergences from corpus figures;
- the values the engine picks for itself (gameplay defaults and harness rules);
- the work that is open, and the work in flight.

It never holds a claim about cities. A node that needs a domain value links the corpus node
that holds it, by path, or the pinned pack. It never restates that value as its own claim.
This corpus exports nothing to the engine or to any corpus, and has no `engine-pack`
capability.

## Ontology

This is a sketch. It gets settled in the bootstrap dialogue's step 2. Every class is about the
engine. None is a domain noun, so `check-diff` still reports a new `Lane` or `Junction`: the
check is against the mirrored corpus ontologies, and this corpus does not declare those names.

| Class | One node per | Examples | Main edges |
|---|---|---|---|
| `component` | crate or module | `pack::units`, `sim-core::idm`, `conformance::binding` | `depends-on` component; `implements` scenario-kind |
| `design-decision` | choice made between alternatives | Rust core with Bevy; three fidelity tiers; observed ranges are never sampled; a run error is not-runnable, not a failure | `constrains` component; `supersedes` design-decision |
| `contract-term` | family in the schema | units; distribution kinds; source terms; tolerance kinds | `defined-in` component |
| `scenario-kind` | kind the harness runs | `idm-ring`, `smart-growth-site`, `active-travel-volume` | `implemented-by` component; `binds` corpus-binding |
| `corpus-binding` | sibling corpus | `land-use-activity`: pinned at `b0993b6`, 4 of 5 pass, NCHRP 758 lacks `occ_base` | `cites` its pack's catalog entry |
| `divergence` | failure pattern | Seyfried flows 24–38% above Weidmann's macro capacity; Table I draws differ | `observed-in` scenario-kind; `drafted-as` docs/open-questions file |
| `engine-choice` | gameplay default or harness rule | `micro-idm-parameter-set`; `land-use-derivation-precision` | `constrains` component |

There is no work-item class. yidam already supplies the three states of work:
- **open:** a question node, its label starting `? `, which the due clocks age;
- **in flight:** a phase on a `phase/<name>` branch;
- **done:** a settled `phase:` merge, or a `close:`.

## What the tiers mean here

- **`[verified]`:** checked against this repo at a named commit, by code, a test or a
  conformance outcome that a reader can rerun. Or quoted verbatim from a pinned pack.
- **`[inference]`:** the engine author's reasoning, such as why a design should scale or why
  a divergence probably has a given cause.
- **`[open]`:** unsettled.

Conformance output here is evidence about the engine, and every node that uses it says so.
"The engine's macro capacity sits 24–38% below Seyfried's flows" is a claim this corpus can
make. "Seyfried's flows are high" is not.

## Sources

- **This repo's own documents:** the schema, `corpus-contract.md`, `scenario-kinds.md` and
  the README. Each is a catalog entry with a `kind: file` location, and its body names the
  commit it was read at.
- **Each pinned pack:** one catalog entry per corpus, `file: packs/<corpus>.json`. On each
  re-pin it is refreshed (`refresh:`), so its sha256 artifact records the exact pack.
- **Sibling corpus nodes:** reached through the pack's entry, with the node path given in
  prose. Not through a catalog entry pointing outside the repo. Whether yidam accepts an
  out-of-repo `file` location is to be checked in the dry run.
- **Outside literature:** only for engine craft, such as an integration scheme or Bevy. Never
  for a domain value.

## Capabilities

- **`engine-state`**, a calculator. (Planned in Python with no cargo; built in Rust, see
  Status.)
  - Reads `corpora.toml`, `packs/**`, `conformance/baseline.toml`,
    `conformance/harness.toml` and `gameplay-defaults.toml`.
  - Writes `.yidam/computed/engine-state.yml`: each pin, each pack's counts, and outcome
    counts per corpus.
  - Commits as `compute:`.
  - The harness keeps writing `baseline.toml` and `report.md` as now; `engine-state` only
    reads them. Running cargo inside `yidam run`'s scratch checkout would rebuild the
    workspace every time.
- **The README table and conformance line from `engine-state`.** If the pin lets a corpus
  declare its own REGEN generator, the README's pack table and conformance line get generated
  from `engine-state`, and "keep README.md truthful" becomes mechanical. If it doesn't, the
  README stays hand-written and `engine-state` is the check against it.

## Commits: two registers

The brief asks for ordinary descriptive messages. yidam's vocabulary is closed. Both rules can
hold if the engine code is declared yidam's *object register*:

```toml
[object]
paths = ["crates/**", "schema/**", "packs/**", "conformance/**", "corpora.toml",
         "gameplay-defaults.toml", "Cargo.toml", "Cargo.lock", "docs/open-questions/**",
         "docs/scenario-kinds.md", "docs/corpus-contract.md", "docs/proposals/**"]
```

Commits that touch only these paths keep ordinary messages. Commits under `.yidam/` use the
corpus verbs. A commit touching both registers falls under the corpus register, so no commit
mixes them. Each engine change goes:

1. A code commit, with an ordinary message.
2. If it changes the design, a `establish:` or `revise:` of the decision or component node,
   citing the code commit.
3. On a re-pin, the existing code commit (pack plus pin), then `yidam run engine-state`
   (`compute:`), then a `revise:` of that `corpus-binding` node.
4. For a new failure, `open:` a divergence. When it is resolved, `close:` it.

Work that spans several commits, such as the macro tier or the mirror script, runs as a
phase. Single changes don't need one.

## Overlay

This follows yidam-overlay.md, with these differences:
- **No `--backfill`.** Past messages carry no verbs.
- **Restore `README.md` and `.gitignore` from HEAD after bootstrap.** Keep the new
  `AGENTS.md` and `.claude/CLAUDE.md`: this repo has neither, and they become its agent
  instructions. Add to them the brief's standing rules: no writes to siblings, labelled
  gameplay defaults, and `[open]` values not exported.
- **Step 2 settles the classes above.** The answer to the old proposal's (a) or (b) becomes
  "both".
- **`.github/workflows/` stays inert.** There is no remote.

## Seeding

Seeding is one phase, `seed-engine-corpus`, of about 40 nodes:
- 4 `design-decision` nodes from `docs/decisions.md`. That file then becomes a pointer to
  them.
- About 8 decisions now only in commit history, each citing its commit:
  - observed ranges are bounds only;
  - run errors are not-runnable;
  - outcomes are cached by model node;
  - tolerances at the stated precision;
  - each corpus's parameter names are read as given (`b1_pm`);
  - source terms;
  - one pack per commit;
  - copied packs are never hand-edited.
- About 7 `component` nodes, 4 `contract-term` nodes, 8 `scenario-kind` nodes and 6
  `corpus-binding` nodes.
- 3 `divergence` nodes from `docs/open-questions/`, plus one `? ` question for NCHRP 758's
  `occ_base`.
- 2 gameplay defaults and 5 harness rules as `engine-choice` nodes.

## Decisions needed

1. **The no-write-back rule.** The brief says simulation output "is never written back to a
   corpus". Recommendation: read that as *a domain corpus*. This corpus records engine output
   as evidence about the engine and exports none of it. That relaxes the letter of a standing
   rule, so it needs your yes.
2. **Two commit registers,** as above. Recommended, because it keeps ordinary messages for
   code.
3. **Where design decisions live.** Recommended: move `docs/decisions.md` into nodes and leave
   a pointer, rather than keeping both.

## Order

1. Do a dry run in a throwaway clone. Overlay and bootstrap there, and record every file
   changed. Check these points:
   - a repo-relative `kind: file` catalog location;
   - whether out-of-repo paths break `graph-check`;
   - whether `lint --commits` honours `[object] paths`;
   - whether a corpus can declare its own REGEN generator.
2. Overlay the real repo and restore `README.md` and `.gitignore`. Commit as `overlay:`.
3. The `engine-state` capability (`implement:`, then `compute:`).
4. The `seed-engine-corpus` phase.
5. The mirror script from yidam-overlay.md (a), as its own phase, when `check-diff` is wanted.
6. Have the README describe the corpus. `corpora.toml` stays as it is, because it lists the
   corpora the engine reads, and this corpus is not one of them.

Expected size: steps 1–2 take about an hour, mostly the dialogue. Step 4 is the bulk, a few
sessions.
