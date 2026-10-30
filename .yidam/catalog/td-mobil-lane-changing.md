---
name: traffic-design model node on MOBIL lane changing
description: traffic-design's node on Kesting, Treiber and Helbing's MOBIL, read in the sibling corpus at the engine's pin for what it holds on lane changes made to follow a route.
type: document
location:
  - kind: file
    value: ../traffic-design/.yidam/corpus/model/mobil-lane-changing.yml
---

Read at traffic-design d247ce8c, the engine's pin, with `git show` and nothing written. It says,
tagged verified, that MOBIL "only decides 'whether to immediately perform a lane change or not';
route-driven and preparatory behaviour are outside it", and gives the keep-right bias Δa_bias of
0.3 m/s² as a value used with the IDM. It holds no rule for a lane change made to reach a turn.
Its figures are traffic-design's claims; this corpus cites them only to say what the sibling
holds.

Read again at b06775a9 for the asymmetric rules. Its formulation, tagged verified, gives them
as Eq. 6, "Left to right: ã_c^eur − a_c + p (ã_o − a_o) > Δa_th − Δa_bias", and Eq. 7, "Right
to left: ã_c − a_c^eur + p (ã_n − a_n) > Δa_th + Δa_bias", with eur meaning "min(a_c, ã_c)
when v_c > ṽ_lead > v_crit, and a_c otherwise", and v_crit only as "e.g., vcrit = 60 km/h".

Read again at b3f596a7, the engine's pin, with `yidam pack` from an archive of that commit, for
any gap a change must leave. Tagged verified, "Its distinctive term is the politeness factor p,
which weighs the braking a change forces on the followers against the changer's own gain", and
"The change itself is instantaneous: 'the transition from the present lane to the target lane
is neglected'". Neither the node nor its four parameter nodes (b_safe 4 m/s², Δa_bias, Δa_th,
p) names a smallest gap a change must leave.
