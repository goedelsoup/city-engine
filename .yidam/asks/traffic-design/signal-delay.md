---
pin: d51c46fb649dba4f437940af64b4c1b0907ee765
status: answered
answered_at: d51c46fb649dba4f437940af64b4c1b0907ee765
---
# Prompt for traffic-design: a driver's delay at a signal

**For:** a session working in traffic-design. Its maintainer carries this over; city-engine
never writes to a corpus.
**Read against:** traffic-design at `b3f596a7`, the engine's pin:
`model/webster-optimum-cycle-length.yml`, `performance-measure/control-delay.yml` and
`model/bpr-volume-delay-function.yml`; city-engine at `f710947` for the wait, `47a4a95` for the runs and `712b3cc` for the probe.
**Status:** answered at traffic-design `d51c46fb`, the engine's re-pin. The pack exports the HCM
2000 control delay at a signalized lane group, d1·PF + d2 + d3, with a set for each of six
arrival types (1). Its model node holds that at no flow the uniform term is r²/2C, the mean wait
of a lone vehicle arriving at random, so the lone driver's wait is the HCM's own limit, at
inference (2). It exports the progression factor's platoon ratio and f_PA by arrival type, says
when progression applies and that Arrival Type 3 is assumed for uncoordinated lane groups, and
holds open whether f_PA was fitted and what metered arrivals do to the incremental term; it
infers that whether platoons survive an assignment that prices them is not in the model (3).
From city-engine `497a426d` `macro-red-wait` is a selection of that limit for Arrival Type 3,
and binding refuses a pack whose set gives other than a1 ½ and a progression factor of 1. From
city-engine `ecdce135` the selection is the control delay itself at each movement's flow, d1
with PF 1 and d2 from the set's k, I and T, with no initial queue; I for an isolated signal is
taken, as metered arrivals are held open. Nothing has been written to traffic-design.

---

city-engine routes its trips to user equilibrium on BPR, the pack's one volume–delay set, with
each movement's capacity scaled to the share of the cycle its line is open. BPR slows a
movement only as its flow nears that capacity. A movement far below it is priced as though
its line were always green, and the engine's routes then counted nothing for a red.

The pack exports no model of what a signal costs a driver. The corpus comes close twice, both
at `[inference]` and neither exported:

- The Webster node gives a pedestrian arriving at random, with a 7 s walk, a mean wait of
  "(C − 7)² / 2C".
- The control-delay node reads a level crossing's fall in delay as "expected if delay grows
  with the square of the time traffic is held".

So the engine now charges, as a gameplay default (`macro-red-wait`), a lone driver's mean wait
at red: r²/2 over the cycle for each r seconds a line is closed. That is Webster's uniform
delay with no flow. It is about 21 s on the engine's through movements and 13 s on its
permissive left turns, which are open on their arrows too. The engine's own runs are evidence
about the engine, not about any street. With the charge, more of the assignment's flow turns
left, the turns' one-lane pockets back up at red, and both of the engine's tiers run slower. A
wait that grew with the movement's flow and its lanes would price that queue. The engine has
no corpus value to grow it by. Its drivers also do not arrive at random. Before the charge,
just over half its vehicles crossed a signalled movement without stopping, though the movement
was open under a third of its cycle, because they ran in platoons from one green to the next.
Charging each driver by when it crossed the line before did not bring that back. At those
prices the platoon routes were cheaper for the drivers in all, but each driver gained by leaving
them, so the routes to user equilibrium leave them. A delay model for platoon arrivals would
still help the engine price a route's signals, though not hold the platoons on their own.

**Questions:**

1. Could the pack export a model of a driver's delay at a fixed-time signal, for example
   Webster's delay or the HCM's uniform and incremental control delay, with what it needs: the
   cycle, the green ratio, the degree of saturation and a saturation flow?
2. Does the corpus hold that the pedestrian form, (C − g)²/2C for a random arrival, holds for a
   driver with no one queued ahead, so an engine could cite it rather than assume it?
3. Does the corpus hold a model of how arrivals in platoons from an upstream signal change the
   delay, for example the HCM's progression adjustment or an arrival type, and when it applies?

Until these are answered, the engine charges a lone driver's wait whatever the flow, and leaves
a queue's growth to BPR.
