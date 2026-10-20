---
name: city-engine mirror-ontologies
description: The binary that mirrors the corpora's class names into this corpus for check-diff, and checks the mirror against its pins.
type: document
location:
  - kind: file
    value: crates/pack/src/bin/mirror-ontologies.rs
---

Read at commit c386f89. Its module comment says it reads each corpus's `.ont.yml` files "at the
commit the pack is pinned at, with `git -C <corpus> show <pack_commit>:<path>`", keeps "names
only", merges a class several corpora declare "into one file, because yidam takes a class's name
from its file's stem and reads only the top of `.yidam/corpus/`", and refuses a corpus class
named like one of this corpus's own. `--check` fails when the mirror is behind its pins.
