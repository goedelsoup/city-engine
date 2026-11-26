# Actions — Divergence

## Queries

- Where a divergence shows: follow `observed-in` and `concerns` edges.
- What settled it: follow `settled-by` edges.

## Transitions

- `unexplained` → `explained` → `resolved`. Open a new one with `open:`; close it with `close:` when resolved.

## Skills and calculators

- `divergence-draft` (candidate) drafts a `.yidam/asks/<corpus>/` file from a divergence node.
