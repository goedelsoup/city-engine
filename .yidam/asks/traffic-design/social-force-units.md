---
pin: b3f596a79646162240b39dd4e53bba835047015e
status: answered
answered_at: b3f596a79646162240b39dd4e53bba835047015e
---
# Prompt for traffic-design: the social force model's 1995 set, in units the engine now lists

**For:** a session working in traffic-design. Its maintainer carries this over; city-engine
never writes to a corpus.
**Read against:** traffic-design at `b06775a9`, the engine's pin; city-engine at `7a2ca34` for
the two units, `eb84ff0` for the kernel, `2b6efb1` for its wall rule and `5b67bbb` for the
crowd probe.
**Status:** answered at traffic-design `b3f596a7`, the engine's re-pin. The pack exports V⁰,
U⁰ and 2φ with the 1995 set in `m^2/s^2` and `deg`, the angle full and weighed from the
desired direction; eq. 8 gives borders no weight (1). The set's ellipse step Δt is 2 s, about
2.7 m at the mean desired speed. The push has no bound where b falls to zero, which the authors
set aside since walkers kept their distance at about 0.3 a square metre; whether that holds in
denser crowds is `[open]` (2). The fluctuations have no stated amplitude or distribution, "and
the simulations used none" (3). Borders "act through their potential alone. Nothing else stops
a walker crossing one" (4). The engine reads all four values and Δt from the pack from
`58e49c3` and no longer weighs a border's push. `pedestrian-micro-fluctuations` and
`pedestrian-walls` stay gameplay defaults. Nothing has been written to traffic-design.

---

city-engine reads traffic-design through its engine pack. At the pin, the pack exports
`model/social-force-model.yml` with its 1995 simulation set, but leaves three of the set's
values out for want of an engine unit (`.yidam/computed/engine-pack-omissions.yml`):

- V⁰, 2.1 m²/s², `parameter/social-force-model-v0-repulsion-1995.yml`;
- U⁰, 10 m²/s², `parameter/social-force-model-u0-1995.yml`;
- 2φ, 200°, `parameter/social-force-model-sight-angle-1995.yml`.

From city-engine `7a2ca34` the schema lists both units:

| Unit | Meaning | Loader's conversion |
|---|---|---|
| `m^2/s^2` | a potential per unit mass, as V⁰ and U⁰ | none; already SI |
| `deg` | an angle in degrees, as the angle of sight 2φ | to radians, ×π/180 |

Your decision `engine-pack-widened-units.yml` says city-engine widens the schema and
traffic-design then maps its spellings. Until it does, the engine runs the three values as
labelled gameplay defaults that quote each node's verbatim span and tier
(`gameplay-defaults.toml`, gap kind `unexported`); its span check fails the build if a node's
span drifts, and the binding refuses its own value once the pack exports the figure.

**Questions:**

1. Should the pack map `m²/s²` to `m^2/s^2` and `°` to `deg`, and export V⁰, U⁰ and 2φ with
   the 1995 set? The engine reads the angle as the full angle of sight, so a walker weighs a
   force fully within 100° of its direction of motion either side.
2. The formulation calls the pedestrian potential elliptical. Does the source give the step Δt
   (or any length) by which another walker's motion stretches the ellipse? And does it bound
   the push near the ellipse's axis, where, below, it has no bound? The engine runs 0.25 s, a
   gameplay value, as `social-force-ellipse-step`.
3. The formulation adds fluctuations to each walker's acceleration. Does the source give them
   an amplitude or a distribution? The engine leaves them out, as `pedestrian-micro-fluctuations`.
4. Does the source say anything that keeps a walker from passing through a border, beyond
   U⁰ e^{−d/R}? The engine holds walls by its own rule, as `pedestrian-walls`.

None of the four changes a conformance outcome when it lands: the pack has no fixture on the
social force model, and the engine runs it only in the game.

## What the engine does with the formulation

These are evidence about the engine. They are not evidence about walkers or crowds, and they
are not offered as claims for this corpus.

The engine reads the elliptical potential as V(b) = V⁰ e^{−b/σ}, with
2b = √((‖r‖ + ‖r − v_β Δt e_β‖)² − (v_β Δt)²). Its push is (V⁰/σ) e^{−b/σ} ∇b, and ∇b carries
s/(4b), with s = ‖r‖ + ‖r − v_β Δt e_β‖. So where a walker stands on the stretch another
covers in Δt, b falls to zero and the push grows without bound. The longer Δt, the longer that
stretch.

In the crowd probe (`cargo run --release -p game --example crowd`), 5,000 walkers run in a plaza
or a 4 m corridor, between walls of the formulation's repulsion alone, before the engine held
them. Walkers left outside the walls after 30 s settling and 20 s more:

| Ellipse step Δt | Corridor, 2 a m² | Corridor, 3 a m² | Plaza, 1 a m² | Plaza, 2 a m² |
|---|---|---|---|---|
| 2 s | 3,519 | 4,122, after 60 s | 997 | — |
| 1.5 s | 2,904 | 3,558 | 504 | 2,280 |
| 1 s | 2,393 | 3,288 | 30 | 1,316 |
| 0.5 s | 640 | 1,514 | 3 | 4 |
| 0.25 s | 0 | 0 | 0 | 0 |
| 0, circular | 0 | — | 0 | — |

Capping w as well as v at v^max cut the 2 s corridor at 2 a m² only to 1,263, so the escapes
come from the push, not from w running on past v^max. With walls held, the same probe at 2 s
stops 1.28 million steps at a wall in the corridor at 3 a m² over 60 s, at 0.5 s some 20,500,
and at 0.25 s none in any layout. The engine has not chosen Δt to match anything in the
corpus; 0.25 s is the step at which, on the engine, the push stays clear of the walls.
