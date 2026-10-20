---
name: city-engine yidam overlay proposal
description: The proposal to overlay yidam onto city-engine so check-diff flags engine names no corpus ontology declares.
type: document
location:
  - kind: file
    value: docs/proposals/yidam-overlay.md
---

Read at commit 1f975a6. Its option (a) has a script copy each corpus's `.ont.yml` files, "read
from the corpus at its pinned commit, into `corpus/mirrored/<corpus>/` here, with a header
naming the source commit", with a `check-mirror` step that "fails when a mirror falls behind its
pin", and allows "a light transform, for example keeping only names and dropping links" if the
mirror breaks the gate. It proposes listing `crates/pack` and `crates/conformance` in
`.yidam/authorship.yml` as `excluded`.
