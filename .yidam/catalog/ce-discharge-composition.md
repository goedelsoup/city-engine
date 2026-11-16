---
name: city-engine discharge-composition example
description: An example that reads the signal-queue-discharge base run on the Lankershim set by position and by crossing speed, pools the harness's measures no further than the street's count reached, and shortens the queues by lengthening the arrival headway.
type: report
location:
  - kind: file
    value: crates/conformance/examples/discharge-composition.rs
---

Run with `cargo run --release -p conformance --example discharge-composition`, read at commit
4f5ee000. The base run gives 1.773 s from the fourth position over 901 headways in 35 queues
of 20 to 29 cars, 28.7 on average, and a median 12.378 m/s at the line. By position the mean
headway runs 2.197, 1.923, 1.801, 1.741, 1.716, 1.710 and 1.714 s for the second to eighth,
1.732 at the tenth, 1.773 at the fifteenth, 1.795 at the twentieth and 1.812 at the
twenty-ninth, and the front-crossing speed 9.776, 10.736, 11.363, 11.750 and 11.980 m/s for
the fourth to eighth, 12.200 at the tenth, 12.360 at the fifteenth and 12.618 at the
twenty-ninth. Pooled to the sixth position the mean is 1.753 s over 105 headways and the
median speed 10.736 m/s; to the eighth 1.737 s and 11.363 m/s; to the fifteenth 1.744 s and
12.158 m/s. Binned by crossing speed, with the set's steady headway
(s0 + vT)/sqrt(1 − (v/v0)⁴) + l over v at the bin's mean speed: 9–10 m/s, 35 headways, 1.801
against 1.973 s; 10–11, 35, 1.741 against 1.919; 11–12, 105, 1.714 against 1.885; 12–13, 726,
1.782 against 1.871. The steady headway is 1.990 s at the street's 9.53 m/s and 1.871 s at the
engine's median, and the street's 2.09 s sits 0.100 s above it. Arrivals 4 s apart give 11.2
cars a queue, 1.735 s and 11.980 m/s; 6 s, 7.2 cars, 1.741 s and 11.363 m/s; 8 s, 5.2 cars,
1.766 s and 10.736 m/s; 10 s, 4.1 cars, 1.795 s and 9.776 m/s; 12 s, 13 queues of four,
1.801 s and 9.776 m/s; 15 s, no queue counted. Positions 2 to 6 hold 2.20, 1.92, 1.80, 1.74
and 1.72 s at every arrival headway. The varied value is a probe, not a value the engine
adopts. Its output is evidence about the engine, never about cities.
