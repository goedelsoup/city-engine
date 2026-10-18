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
- **Gameplay defaults** fill only the gaps where a corpus is `[open]` or silent. They live in
  [`gameplay-defaults.toml`](gameplay-defaults.toml), each labelled not a corpus claim with
  the gap it fills, and are never written back to a corpus.
- **Divergences** — the engine failing a fixture — go back to the corpus as an open question,
  never as a finding. Simulation output is evidence about the engine, not about cities.

[`docs/corpus-contract.md`](docs/corpus-contract.md) has the detail.

## Status

The stack, fidelity tiers, space and time model are decided ([`docs/decisions.md`](docs/decisions.md)):
a headless deterministic Rust core, with a Bevy front end still to come.

Built so far is the corpus contract's consumer side, plus one slice of traffic:

- [`schema/engine-pack.schema.json`](schema/engine-pack.schema.json) defines the engine pack
  every corpus is held to.
- `crates/pack` is the loader. It refuses `[open]` claims, validates against the schema, and
  lists every `[inference]` value for debug tools. It also reads `gameplay-defaults.toml`.
- `crates/sim-core` holds IDM on a single-lane ring, Weidmann speed–density and the
  meso → micro cordon handover. There is no city, network or game loop yet.
- `crates/conformance` runs every fixture against sim-core.
- [`packs/traffic-design.interim.json`](packs/traffic-design.interim.json) is the only pack.
  It is hand-written because no traffic-design capability publishes one yet. Each value
  records its node, a verbatim span and its tier.

**Conformance: 12 of 26 outcomes pass** ([`conformance/report.md`](conformance/report.md)).

| Outcome | Fixtures |
|---|---|
| Pass | The Sugiyama ring refit passes all of Sugiyama's bands. Weidmann's derived figures pass. |
| Fails, and the corpus says it should | IDM Table I fails Sugiyama's ring. |
| Fails | Seyfried's bottleneck flows are 24–38% above the macro capacity Weidmann's peak gives. |
| Fails | Three Table I reference figures miss, because the engine's perturbation draw differs from the corpus calculator's. Replaying the calculator's draws matches every figure. |

Each failure is written up as a draft `[open]` question in
[`docs/open-questions/`](docs/open-questions/), for carrying to traffic-design.

## Commands

```sh
cargo test --workspace                       # unit tests, loader tests
cargo run --release -p conformance           # run fixtures; writes conformance/report.md;
                                             # exits 1 if any outcome differs from baseline.toml
cargo run --release -p conformance -- --bless   # accept changed outcomes
cargo run -p pack --bin check-spans          # fail if any cited span is no longer verbatim
cargo run -p pack --bin pack-inspect -- --inference   # list [inference] values in use
```

`check-spans` reads each corpus through its own pinned CLI (`<corpus>/.yidam/bin/yidam`).

## Layout

| Path | What |
|---|---|
| `corpora.toml` | the corpora, and the pack read from each |
| `docs/corpus-contract.md`, `docs/decisions.md` | the contract; the architecture decisions |
| `schema/` | the engine-pack JSON Schema |
| `packs/` | engine packs (interim, hand-written for now) |
| `gameplay-defaults.toml` | values no corpus supplies, labelled as such |
| `conformance/harness.toml` | harness rules where a fixture states no tolerance or definition |
| `conformance/baseline.toml`, `conformance/report.md` | recorded outcomes; the latest report |
| `docs/open-questions/` | draft `[open]` questions for corpora |
| `docs/proposals/` | proposals not yet acted on |
