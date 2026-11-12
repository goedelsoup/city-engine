---
name: city-engine tonpa pins
description: The six corpora declared as tonpa path dependencies, each pinned at its pack_commit, and the test that holds the two equal.
type: document
location:
  - kind: file
    value: .yidam/tonpa.toml
    description: the six pinned path dependencies
  - kind: file
    value: crates/pack/tests/load.rs
    description: the test holding each rev at its pack_commit
---

Read at commit 4e2e050. `.yidam/tonpa.toml` declares each corpus with a pack as a path
dependency with a `rev`, and `.yidam/tonpa/tonpa.lock` records that commit and a digest of the
corpus files `yidam tonpa install` writes to `.yidam/tonpa/<name>/` from the sibling's git
objects. The test `tonpa_pins_each_corpus_at_its_pack_commit` asserts, for every corpus in
corpora.toml with a `pack_commit`, a dependency of the same name, path and `rev`. The unpacked
directories are ignored by `.gitignore` as a build product.

With yidam 0.25.0, `yidam check-diff HEAD~400..HEAD` at c315b96 reported "5 of 164 type(s)
introduced in `crates/` by HEAD~400..HEAD match a concept the ontology declares", the same text
line for line as with the 67 mirrored class files at e13ca9d, and "0 of 164" with neither.

At 78046060 urban-land-markets' rev moves with its pack_commit to adfc721cc76a, the first re-pin
since the pins replaced the mirror; `yidam tonpa verify` reports all 6 packages verified.

At c295e2db travel-demand's rev moves with its pack_commit to 3f879794af9d; `yidam tonpa verify`
reports all 6 packages verified.
