# Prompt for traffic-design: three units the engine schema now lists

**For:** a session working in traffic-design. Its maintainer carries this over; city-engine
never writes to a corpus.
**Read against:** traffic-design at `b06775a9`, the engine's pin, and its main at `125e94bd`.
`.yidam/capabilities/engine-pack.py`'s MOBIL omission reads the same at both.
**Status:** draft, not yet carried over. Nothing has been written to traffic-design.

---

city-engine reads traffic-design through its engine pack. At the pin, the pack leaves out three
things for want of a unit in the engine schema:

- the Zgonnikov go probability's distance terms, +0.05705 and +0.0465 per metre, "unit 'm⁻¹'
  has no engine unit";
- `parameter/optimal-velocity-model-tanh-slope.yml`, for the same reason;
- fixtures `mobil-onramp-peak-rate-p0` and `-p1`, bands 1,050–1,150 and 550–650 lane changes
  per hour and kilometre of both lanes, because "the schema has neither unit", `1/(h km)` for
  the rates and `veh/h` for the scenario's inflows.

From city-engine `85d59ec` the schema lists all three:

| Unit | Meaning | Loader's conversion |
|---|---|---|
| `1/m` | a count or a coefficient per metre | none; already SI |
| `veh/h` | a flow of vehicles | to veh/s, ÷3,600 |
| `1/(h*km)` | a rate per hour and kilometre, as lane changes per hour over a kilometre of road | to per second and metre, ÷3,600,000 |

The loader test checks that 0.057 per metre times 30 m gives 1.71 in either system. It also
checks that 1,800 veh/h is 0.5 veh/s, and that 1,100 per hour and kilometre, over 1,000 m and
3,600 s, is 1,100 changes.

**Questions:**

1. Should the pack map `m⁻¹` to `1/m`, and export the Zgonnikov distance terms and the
   optimal-velocity tanh slope? The engine reads them as per metre of the distance their
   formulation names.
2. Should the pack export the two MOBIL fixtures, in `1/(h*km)`, and the scenario's inflows in
   `veh/h`? The inflows are per lane on the main road and in all on the ramp. If they are
   exported per lane, the scenario should say so, since `veh/h` alone does not.

The engine has no on-ramp scenario kind and no model that reads the go probability, so
neither would make a passing outcome fail or a failing one pass when it lands. The MOBIL
fixtures would be reported as two outcomes the engine cannot run, "no scenario kind" for
theirs, until the engine has one.
