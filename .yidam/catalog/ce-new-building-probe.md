---
name: city-engine new building probe
description: An example that runs one round of development on the starter city, prices every block with dwellings under the quantitative city before and after, and sets the blocks within 250 m of the grown block beside those 250 to 600 m away, as urban-land-markets' pack compares listings for new buildings' effect on nearby rents.
type: report
location:
  - kind: file
    value: crates/game/examples/new-building-probe.rs
---

Run with `cargo run --release -p game --example new-building-probe`, read at commit 968e338d.
Its output:

    urban-land-markets' new building effect on nearby rent: Decrease, magnitude -6 Percent
    blocks with new dwellings: [(2, 3)]
      block   metres  price before  after   change
      (1, 1)     268        0.9547  0.9595   +0.50%
      (2, 1)     240        0.9819  0.9869   +0.51%
      (3, 1)     268        0.9436  0.9485   +0.51%
      (1, 2)     170        0.9909  0.9965   +0.57%
      (1, 3)     120        0.9529  0.9583   +0.57%
      (2, 3)       0        1.2346  1.2033   -2.53%
      (3, 3)     120        0.9415  0.9469   +0.58%
    within 250 m: 4 blocks besides the grown; 250 to 600 m: 2 blocks
    against 250 to 600 m: grown blocks -3.024%, other blocks within 250 m +0.050%, all within 250 m -0.565%

The prices are the price of a dwelling's floor against the city's mean, as game::block_values
gives them, and a block's distance is the straight line from its centre to the grown block's,
the grid's 120 m spacing apart. A band's change is the mean of its blocks' changes, each block
weighed alike, set against the far band's. The effect is the pack's
new-building-lowers-nearby-rent, from the node
finding/asquith-mast-reed-2023-new-buildings-nearby-rents.yml, its span "published abstract puts
the fall in nearby rents at about 6%. The working-paper version", its tier verified, and its
magnitude's basis rents of listings within 250 m of the new building against listings 250 to
600 m away or near later-built sites. Its doc comment says the engine's prices are only against
the city's mean, so the ratio of the bands, in which the mean cancels, is all it can show; that
nothing is fitted to the pack's magnitude; and that the output is evidence about the engine,
never about cities.

Read again at 9ab98070, which leaves a block's own density out of the quantitative city's
spillover sums (gameplay default arsw-own-block-spillover, out). Its output:

    urban-land-markets' new building effect on nearby rent: Decrease, magnitude -6 Percent
    blocks with new dwellings: [(2, 3)]
      block   metres  price before  after   change
      (1, 1)     268        0.9474  0.9575   +1.07%
      (2, 1)     240        0.9786  0.9890   +1.06%
      (3, 1)     268        0.9335  0.9436   +1.08%
      (1, 2)     170        0.9894  1.0006   +1.13%
      (1, 3)     120        0.9448  0.9555   +1.13%
      (2, 3)       0        1.2757  1.2448   -2.42%
      (3, 3)     120        0.9305  0.9412   +1.15%
    within 250 m: 4 blocks besides the grown; 250 to 600 m: 2 blocks
    against 250 to 600 m: grown blocks -3.456%, other blocks within 250 m +0.046%, all within 250 m -0.654%

The figures that move are those the quantitative city's prices or the development they drive
reach.

Read again at c7decf31, which re-pins urban-land-markets at adfc721: a round of development is a
year, a paying block grows by its price over break-even raised to 0.042, the workers grow 0.97% a
round, and a commute within a block takes 54.96 s (gameplay defaults development-round-years,
floor-supply-years and regional-growth). Its output:

    urban-land-markets' new building effect on nearby rent: Decrease, magnitude -6 Percent
    blocks with new dwellings: [(2, 3)]
      block   metres  price before  after   change
      (1, 1)     268        0.9489  0.9563   +0.79%
      (2, 1)     240        0.9801  0.9877   +0.78%
      (3, 1)     268        0.9349  0.9423   +0.79%
      (1, 2)     170        0.9908  0.9987   +0.79%
      (1, 3)     120        0.9462  0.9537   +0.79%
      (2, 3)       0        1.2673  1.2733   +0.47%
      (3, 3)     120        0.9318  0.9392   +0.79%
    within 250 m: 4 blocks besides the grown; 250 to 600 m: 2 blocks
    against 250 to 600 m: grown blocks -0.309%, other blocks within 250 m +0.002%, all within 250 m -0.060%

A round now grows the mixed block by one dwelling rather than a tenth, so the blocks around it
move by 0.79% where they moved by about 2.1%.
