# Actions — Component

## Queries

- Which components depend on this one: follow incoming `depends-on` edges.
- Which design decisions constrain it: follow incoming `constrains` edges.
- Which contract terms it enforces: follow `enforces` edges.

## Transitions

- A component is revised when its crate gains or loses a dependency, a scenario kind, or a contract term it enforces; the `revise:` cites the code commit.

## Skills and calculators

- `engine-state` (planned) reports, per corpus, how many outcomes the conformance component produced.
