# Proposal: overlay yidam onto city-engine so `check-diff` flags unmodelled engine names

**Status:** proposed, not run. Nothing below has been executed against this repo.
**Pin:** yidam `960ceae` (cli 0.19.0), the same pin traffic-design runs.

## The goal, and the gap between it and `check-diff`

The aim is for the corpora to hear about it when the engine introduces a domain concept, such
as `Lane`, `Intersection` or `Pedestrian`, that no corpus ontology names. `yidam check-diff`
is the tool for this. Read at the pin (`yidam/cli/src/cmd/check_diff/mod.rs`,
RFC-0021), it:

- reads the type and enum declarations a git range **adds** in `.rs` files under `crates/`;
- kebab-cases each name and checks it against the classes, properties and relationships
  declared in `.ont.yml` files **in the repository it runs in** (`walk_ont_files` over this
  repo's corpus directory);
- reports the names that don't match, with a near match where there is one;
- never gates, and takes its exclusions only from `.yidam/authorship.yml`.

It does **not** read peers' bundles or ontologies. Installing traffic-design with `yidam tonpa`
would not change what it checks against. Overlaying alone would therefore check engine names
against whatever ontology city-engine declares for itself, not against the corpora's. Closing
that gap is most of what this proposal is about.

## What the overlay involves

### 1. Copy the scaffold, from a yidam checkout at the pin

`yidam overlay` runs from a yidam template checkout and copies three subtrees into the target:
`yidam/` (the prelude and harness), `sadhana/` (the scaffold) and `samudaya/` (seeds, only if
the checkout has live ones). It refuses to run from inside the target.

```sh
git clone https://github.com/goedelsoup/yidam /tmp/yidam-960ceae
cd /tmp/yidam-960ceae && git checkout 960ceae
yidam overlay ~/Code/goedelsoup/city-engine       # writes into city-engine; does not commit
```

`--backfill` would also write a decision record for each past "epistemic" commit, classified
heuristically by verb. This repo's commits use ordinary messages, not yidam's verbs, so
backfill would mostly misclassify them. **Recommend: no `--backfill`.**

### 2. The bootstrap dialogue (interactive)

The bootstrap skill (`yidam/prelude/skills/bootstrap.md`) detects existing-repo mode: there
are commits, but no `.yidam/`. It then works through these steps, with you answering where
asked:

- **Step 1.5** reads the repo to ground a class sketch. A Rust repo "might yield `Crate`…".
- **Step 2** is the ontology dialogue: your domain theme, and the classes. This is where the
  decision below gets made.
- It asks who maintains the repo, then a kuten (aim) confirmation.
- It installs the root files. **At the pin, with `sadhana/` present, it overwrites six of
  them without merging:** `README.md`, `AGENTS.md`, `.claude/CLAUDE.md`, `mise.toml`,
  `.gitattributes` and `.gitignore`. It replaces `.github/workflows/` as a directory.
- It seeds instances, which in existing-repo mode may represent repo artifacts directly.
- It writes the first commit with an `overlay:` subject.

### 3. Point `check-diff` at the corpora's vocabulary

Choose one:

- **(a) Mirror the corpora's ontologies (recommended).** A script in this repo copies each
  corpus's `.ont.yml` files, read from the corpus at its pinned commit, into
  `corpus/mirrored/<corpus>/` here, with a header naming the source commit. The engine
  then declares no domain classes of its own. `check-diff` reports a name the corpora don't
  know, which is a draft question for whichever corpus should own it. This writes only to
  city-engine. A `check-mirror` step, like `check-spans`, fails when a mirror falls behind
  its pin.
- **(b) An engine ontology of its own** (`parameter-set`, `fixture`, `lens-cordon`, …).
  `check-diff` would then ask "did the engine name something its own ontology lacks?". That
  is a different question from the one the brief asks.

To verify for (a) before relying on it:
- whether `graph-check` and `lint` accept classes with no instances in this repo;
- whether mirrored `.ont.yml` files that link to nodes outside this repo break
  `graph-check`.

If either fails, the mirror needs a light transform, for example keeping only names and
dropping links. That is still read-only toward the corpora.

## What it would report today

The crates declare 37 types. Against traffic-design's 21 class names, two match: `Model`
(`model`) and `Scenario` (`scenario`). Its property and relationship names were not checked,
so a few more might match. The rest are a mix:

- engine plumbing: `LoadError`, `Interval`, `Outcome`, `SplitMix64`, `ChoicesFile`;
- contract vocabulary: `Fixture`, `Tolerance`, `ParameterSet`, `Tier`;
- model parameters: `IdmParams`, `WeidmannParams`, `RingConfig`.

`check-diff` reads only what a range adds. After the overlay commit, existing types would not
be reported unless the range reached back past it. The useful signal starts with the next
domain types: lanes, junctions, signals, vehicles, zones. RFC-0021 expects the report to be
quiet. Where it is not, the vocabulary is what to look at.

To keep plumbing out of the report, list `crates/pack` and `crates/conformance` in
`.yidam/authorship.yml` as `excluded`. That is the only exclusion mechanism.

## Conflicts with how this repo works now

| Conflict | Proposed handling |
|---|---|
| Bootstrap overwrites `README.md`, `.gitignore`, `mise.toml`, `AGENTS.md` and `.claude/CLAUDE.md` | Restore `README.md` and `.gitignore` from HEAD after the bootstrap, keeping yidam's REGEN blocks only if wanted. Or run the overlay from a checkout with `sadhana/` removed, which the skill then treats as "skip template reads". The second path needs checking. |
| Closed commit vocabulary (`yidam vocabulary`) and decision records | The brief exempts this repo. Either accept that `log` and `score` will classify ordinary messages as pipeline work, or opt out in `.yidam/config.toml`, if the pin allows it. |
| `.github/workflows/` replaced | This repo has none, and has no remote by instruction. The installed workflows would sit unused. |
| mise tasks (`yidam-build` installs from `.yidam.toml`'s pin) | Harmless. It gives this repo its own `.yidam/bin/yidam` at `960ceae`, instead of borrowing traffic-design's. |
| Simulation output must never reach a corpus | The overlay adds `propose`, `gather` and `dispatch`, which write branches **here**. None writes to a sibling, but none should ever be pointed at engine output as findings. |

## Suggested order, when you decide to go ahead

1. Do a dry run on a throwaway clone of city-engine (`git clone city-engine /tmp/ce-trial`).
   Overlay and bootstrap there, and record every file that changed.
2. Decide (a) or (b) in the step 2 dialogue. Under (a), write and run the mirror script.
3. Run `yidam doctor`, `graph-check`, `lint` and `check-diff HEAD~1` on the trial.
4. If the trial is clean, repeat on the real repo, restore `README.md` and `.gitignore`, and
   commit as `overlay: …`.

Expected size: an hour of dialogue and checking, most of it in step 2 and the mirror.
