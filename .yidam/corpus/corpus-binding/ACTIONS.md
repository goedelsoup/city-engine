# Actions — Corpus binding

## Queries

- Which components read this binding: follow `read-by` edges.
- Which divergences concern it: follow incoming `concerns` edges.
- Which engine choices stand in for something it lacks: follow incoming `stands-in-for` edges.

## Transitions

- Re-pin: the code commit (pack plus `corpora.toml`), then `compute:` from `engine-state`, then a `revise:` of this node with the new `pack_commit` and counts.

## Skills and calculators

- `engine-state` (planned) gives each binding's pin and outcome counts.
