---
name: city-engine street albedo probe
description: An example that ages the starter city's lane asphalt from new or from its last resurfacing and prints the surface's albedo weighted by area, and the share laid within a year, year by year.
type: report
location:
  - kind: file
    value: crates/game/examples/street-albedo-probe.rs
---

Run with `cargo run --release -p game --example street-albedo-probe -- [years...]`, read at
commit 8ebc9e8c. Its output:

    asphalt albedo set epa-2012: 5% laid, 20% at 7 years, a straight line between; 119808 m² of lanes over 80 links
      year    0: albedo 0.050, 100.0% of the surface laid within 7 years
      year    5: albedo 0.157, 100.0% of the surface laid within 7 years
      year    7: albedo 0.200,   0.0% of the surface laid within 7 years
      year   10: albedo 0.200,   0.0% of the surface laid within 7 years
      year   17: albedo 0.200,   0.0% of the surface laid within 7 years
      year   18: albedo 0.151,  32.6% of the surface laid within 7 years
      year   20: albedo 0.072,  94.6% of the surface laid within 7 years
      year   21: albedo 0.084, 100.0% of the surface laid within 7 years
      year   25: albedo 0.170,  67.4% of the surface laid within 7 years
      year   30: albedo 0.200,   0.0% of the surface laid within 7 years
      year   40: albedo 0.162,  35.8% of the surface laid within 7 years
      year   50: albedo 0.200,   0.0% of the surface laid within 7 years
      year   60: albedo 0.163,  35.8% of the surface laid within 7 years

The surface is the links' 33.28 lane-km at the level's 3.6 m lane width; junctions have no
width in the engine. The arterials are first resurfaced in year 18 and the collectors in years
20 and 21, so the surface is darkest just after, and the swings that follow keep the HERS
rule's rhythm. Its doc comment says no corpus carries an albedo to an air temperature, so
nothing printed is a heat anyone feels.

Re-run at a0b80ff1, the game at 0e42e235, its heavy trips followed on the assignment's own routes
rather than each put whole on its cheapest route. Its output:

    asphalt albedo set epa-2012: 5% laid, 20% at 7 years, a straight line between; 119808 m² of lanes over 80 links
      year    0: albedo 0.050, 100.0% of the surface laid within 7 years
      year    5: albedo 0.157, 100.0% of the surface laid within 7 years
      year    7: albedo 0.200,   0.0% of the surface laid within 7 years
      year   10: albedo 0.200,   0.0% of the surface laid within 7 years
      year   17: albedo 0.200,   0.0% of the surface laid within 7 years
      year   18: albedo 0.151,  32.6% of the surface laid within 7 years
      year   20: albedo 0.072,  94.6% of the surface laid within 7 years
      year   21: albedo 0.084, 100.0% of the surface laid within 7 years
      year   25: albedo 0.170,  67.4% of the surface laid within 7 years
      year   30: albedo 0.200,   0.0% of the surface laid within 7 years
      year   40: albedo 0.165,  34.7% of the surface laid within 7 years
      year   50: albedo 0.200,   0.0% of the surface laid within 7 years
      year   60: albedo 0.169,  34.7% of the surface laid within 7 years

The streets reflect 0.072 in year 20, 0.165 in year 40 and 0.169 in year 60.

At ef6c1c99 its doc says the surface ages over the pack's seven_year_age by the gameplay default
asphalt-albedo-course, no longer naming asphalt-albedo-aged-years. Its output is unchanged, 5%
laid and 20% at 7 years.

Read again at 6864e01c, with every street first resurfaced in year 14 or 15. The albedo is 0.100
in year 17, 0.094 in year 30 and 0.100 in year 60, between 0.094 and 0.200 at the years the
probe prints after year 7.

At 52587c9b the surface ages along roesler-sen-2016's course, through the gameplay default
asphalt-albedo-set, and the probe prints the share laid within a year. At a7aff897 its default
years become 0, half a year, 5, 10, 14, 15, 16, 20 and every ten to 60. Read then, the course is
12.1% laid and 22.7% at a year over 119,808 m² of lanes on 80 links; the albedo is 0.121 in year
0, 0.226 at half a year and 0.229 to 0.231 from year 5 on, except in year 14, 0.196 with 32.6% of
the surface laid within a year, and year 15, 0.156 with 67.4%, back to 0.227 in year 16.
