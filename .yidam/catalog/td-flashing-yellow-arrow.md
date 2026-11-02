---
name: traffic-design control device on the flashing yellow arrow
description: traffic-design's node on the permissive left-turn display and the sequence that ends a protected arrow, read in the sibling corpus at the engine's pin.
type: document
location:
  - kind: file
    value: ../traffic-design/.yidam/corpus/control-device/flashing-yellow-arrow.yml
---

Read at traffic-design b3f596a7, the engine's pin, with `yidam query` and `yidam neighbors` and
nothing written; the node is the same at the sibling's head, 998433a1. It says, verified to the
MUTCD 11th edition §4F.08 ¶03 C, "After the protected green arrow comes a steady yellow arrow. A
steady red arrow may then follow "to provide a red clearance interval", so the red clearance is
optional." It records, verified to Tainter 2018 p. 64, "Turners entering after the yellow onset
were 0.127 vehicles per second of yellow at the site with a red clearance and 0.674 at the site
without", and adds, inferred, "So the gap may be the sites, not the red clearance." This corpus
cites the node for what a left lane shows between its protected arrow and the opposing green; no
rate from it is adopted.
