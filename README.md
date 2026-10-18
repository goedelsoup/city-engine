# city-engine

A city-builder game engine whose simulation is grounded in a family of knowledge corpora
rather than in hand-tuned constants. Each corpus is a sibling repository owning one question;
[`corpora.toml`](corpora.toml) lists them.

```
land use ──trips──▶ travel demand ──loads──▶ traffic-design
   ▲                     ▲   ◀──delay, safety──┘        │
   │                     └─accessibility─┐       emissions, noise
urban land markets ◀───────────────────────┘             ▼
   ▲                                       urban environment / health
   └──costs, tax base── civic infrastructure ◀──right-of-way──┘
```

## How the engine uses the corpora

- **Parameters and rules** come from each corpus's engine pack: models with structured
  parameters, and mechanism effect tables, each value carrying its evidence tier.
- **Conformance tests** come from corpus findings: the engine must reproduce, within stated
  tolerance, the empirical results its models are validated against.
- **Gameplay defaults** fill only the gaps where a corpus is `[open]`. They live here,
  labelled as gameplay assumptions, and are never written back to a corpus.
- **Divergences** — the engine failing a fixture — go back to the corpus as an open question,
  never as a finding. Simulation output is evidence about the engine, not about cities.

[`docs/corpus-contract.md`](docs/corpus-contract.md) has the detail.

## Status

Scaffold only. The implementation language and engine architecture are not yet chosen.
