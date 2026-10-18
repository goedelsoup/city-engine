# Engine decisions

Decided 2026-10-18, before any code was written. Each entry gives the choice, the reason, and
what would make us revisit it.

## 1. Language and stack: a Rust simulation core, with Bevy as a thin front end

- `sim-core` is a Rust library with no engine dependency. It is deterministic, steps at a fixed
  rate, and runs headless. The conformance harness drives it with no renderer attached.
- The Bevy front end only reads simulation state and sends player commands into it. No model
  code lives in the front end.
- Why: a single fast language for the hot loops; seeded, reproducible runs, which the
  conformance fixtures need; `cargo test` serves as the gate; and the same toolchain as the
  `yidam` CLI.
- Not a reason: reusing corpus code. traffic-design's capabilities (`idm-ring`,
  `ped-dynamics-archive` and the rest) are Python, and its `crates/` directory holds no crate.
  The engine reimplements its models from the pack's parameters. It never imports corpus code.
- Accepted costs: Bevy is pre-1.0, so its API will churn; there's no visual editor; UI and
  tooling are written by hand.
- Revisit if: front-end iteration speed becomes the bottleneck. Because `sim-core` has no engine
  dependency, Godot through gdext stays possible.

## 2. Fidelity: three tiers, with micro simulation inside a lens

| Tier | Where | Models | Step |
|---|---|---|---|
| macro | citywide | BPR link cost, HCM node capacity, Webster cycle length | assignment every 5 game-minutes |
| meso | citywide | link and queue loading (a cell transmission model): a **gameplay default**, because no corpus holds a meso model | 1 s |
| micro | inside the lens, a cordon around the camera | IDM, MOBIL, social force, Weidmann | 0.05 s |

- **Macro to meso.** Assignment produces link demands. Meso loads them onto the network, so
  queues spill back citywide.
- **Meso to micro, at the cordon.** For each boundary link entering the lens, meso flow `q`
  becomes spawn headways, and meso density `k` sets the spawn speed. That speed is the micro
  model's own equilibrium speed at spacing `1/k`, so a spawned car joins steady traffic instead
  of a shock.
- **Micro to meso.** An agent that leaves the lens is removed, and its link's meso count goes up
  by one.
- **Conserved and matched.** Vehicles and pedestrians are conserved across the cordon. Only
  speeds are matched, not individual identities or routes; at macro level, routes belong to the
  demand that produced them.
- **When a corpus fills the meso gap,** its model replaces the gameplay default, and the default
  is deleted from `gameplay-defaults.toml`.

## 3. Space: a lane graph with continuous positions

- The street network is a directed graph. Nodes are junctions, edges are links, and each link
  holds lanes. A vehicle's position along a lane is a continuous number of metres, because IDM
  and MOBIL act on real gaps.
- Pedestrian spaces are continuous 2-D polygons, for social force and bottlenecks. A floor-field
  grid may be overlaid for routing.
- A tile grid is used only for land-use and zoning layers, never for movement.

## 4. Time and scale: multi-rate clocks and a city of about 250k

- Micro runs at a fixed 0.05 s step, the step traffic-design's `idm-ring` calculator uses. Meso
  steps every 1 s. Macro assignment runs every 5 game-minutes. All three are decoupled from the
  render rate.
- Game speed sets how many simulation steps run per frame. Above some speed, the lens drops to
  meso.
- Sizing targets: about 250k residents, about 20k links, and a lens of up to about 3k vehicles
  and 5k pedestrians in real time.
