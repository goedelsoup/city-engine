# Contract term

A contract term is a family in the engine-pack schema that every corpus's pack must honour:
units, distribution kinds, source terms, tolerance kinds. Its `schema_pointer` names the place
in `schema/engine-pack.schema.json` that defines it. The node says what the term allows, what
it refuses, and how the loader enforces it. It never states a domain value.

See the [contract-term class definition](../contract-term.ont.yml).
