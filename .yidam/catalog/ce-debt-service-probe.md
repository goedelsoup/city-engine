---
name: city-engine debt service probe
description: An example that prints Fort Worth's property tax rate split and the Charter's cap as read around civic-infrastructure's pack, builds the ring round the grid at once on a borrowing ledger, and gives each closed budget year's interest, principal and debt service as a share of the levy and a rate per $100 beside Fort Worth's, at three borrowing rates, and how long the ring would take at Fort Worth's share.
type: report
location:
  - kind: file
    value: crates/game/examples/debt-service-probe.rs
---

Run with `cargo run --release -p game --example debt-service-probe`, read at commit 60d4cc01. It
loads DebtServiceDefaults, whose rates binding::game_debt_service_rates reads from the pack's
one ad-valorem rate and the two gameplay defaults around it, and prints the levy, its split, the
debt service share of the rate and the cap with their nodes. The ledger opens on Game::budget's
lines with spending averaged over 100 years and borrows by BorrowingDefaults; the ring is
StarterCity::ring built by Game::build with no works time, after which the ledger books the lines
as the ring leaves them, and the levy is the carried takings of the two tax lines. Each rate's
case is a clone booked in steps of a hundredth of a budget year until it owes nothing, printing
DebtServiceDefaults::read at each budget-year close. The last line is an annuity's arithmetic,
not a run of the ledger: the years to pay the ring's cost at Fort Worth's share of the levy a
year. Its output:

    Fort Worth's fiscal 2025 rate, dollars per $100 of assessed value: 0.6725, split 0.5250 general operating and 0.1475 debt service, read around civic-infrastructure's pack at Verified from revenue-rate/fort-worth-property-tax-ad-valorem-2025.yml; debt service is 21.9% of the rate
      the City Charter caps the whole rate at 1.90, debt service included, from revenue-instrument/fort-worth-property-tax.yml
    the game levies the whole 0.6725 and repays what it owes with its whole surplus; thousands of 2025 dollars carried by CPI-U
    ring built: owed 14172.7; a year carried the city takes 3628.9, 2871.2 of it the property tax levy, and spends 531.5, so 3097.4 a year can go to the debt
    at 4% a year:
      budget year 1: interest 504.7, paid down 2592.7, debt service 3097.4, 107.9% of the levy, 0.7255 per $100 beside Fort Worth's 0.1475; spending and service 0.8500 per $100 beside the cap's 1.90; owed 11580.1
      budget year 2: interest 401.0, paid down 2696.4, debt service 3097.4, 107.9% of the levy, 0.7255 per $100 beside Fort Worth's 0.1475; spending and service 0.8500 per $100 beside the cap's 1.90; owed 8883.7
      budget year 3: interest 293.2, paid down 2804.2, debt service 3097.4, 107.9% of the levy, 0.7255 per $100 beside Fort Worth's 0.1475; spending and service 0.8500 per $100 beside the cap's 1.90; owed 6079.5
      budget year 4: interest 181.0, paid down 2916.4, debt service 3097.4, 107.9% of the levy, 0.7255 per $100 beside Fort Worth's 0.1475; spending and service 0.8500 per $100 beside the cap's 1.90; owed 3163.1
      budget year 5: interest 64.4, paid down 3033.1, debt service 3097.4, 107.9% of the levy, 0.7255 per $100 beside Fort Worth's 0.1475; spending and service 0.8500 per $100 beside the cap's 1.90; owed 130.0
      nothing owed after 5.05 budget years: interest 1444.4 and principal 14172.7, debt service 15617.2 over them, 107.7% of the levy a year, 0.7243 per $100
    at 0% a year:
      budget year 1: interest 0.0, paid down 3097.4, debt service 3097.4, 107.9% of the levy, 0.7255 per $100 beside Fort Worth's 0.1475; spending and service 0.8500 per $100 beside the cap's 1.90; owed 11075.3
      budget year 2: interest 0.0, paid down 3097.4, debt service 3097.4, 107.9% of the levy, 0.7255 per $100 beside Fort Worth's 0.1475; spending and service 0.8500 per $100 beside the cap's 1.90; owed 7977.9
      budget year 3: interest 0.0, paid down 3097.4, debt service 3097.4, 107.9% of the levy, 0.7255 per $100 beside Fort Worth's 0.1475; spending and service 0.8500 per $100 beside the cap's 1.90; owed 4880.5
      budget year 4: interest 0.0, paid down 3097.4, debt service 3097.4, 107.9% of the levy, 0.7255 per $100 beside Fort Worth's 0.1475; spending and service 0.8500 per $100 beside the cap's 1.90; owed 1783.1
      nothing owed after 4.58 budget years: interest 0.0 and principal 14172.7, debt service 14172.7 over them, 107.8% of the levy a year, 0.7248 per $100
    at 8% a year:
      budget year 1: interest 1010.3, paid down 2087.1, debt service 3097.4, 107.9% of the levy, 0.7255 per $100 beside Fort Worth's 0.1475; spending and service 0.8500 per $100 beside the cap's 1.90; owed 12085.6
      budget year 2: interest 843.3, paid down 2254.1, debt service 3097.4, 107.9% of the levy, 0.7255 per $100 beside Fort Worth's 0.1475; spending and service 0.8500 per $100 beside the cap's 1.90; owed 9831.5
      budget year 3: interest 663.0, paid down 2434.4, debt service 3097.4, 107.9% of the levy, 0.7255 per $100 beside Fort Worth's 0.1475; spending and service 0.8500 per $100 beside the cap's 1.90; owed 7397.0
      budget year 4: interest 468.2, paid down 2629.2, debt service 3097.4, 107.9% of the levy, 0.7255 per $100 beside Fort Worth's 0.1475; spending and service 0.8500 per $100 beside the cap's 1.90; owed 4767.8
      budget year 5: interest 257.9, paid down 2839.5, debt service 3097.4, 107.9% of the levy, 0.7255 per $100 beside Fort Worth's 0.1475; spending and service 0.8500 per $100 beside the cap's 1.90; owed 1928.3
      nothing owed after 5.64 budget years: interest 3289.6 and principal 14172.7, debt service 17462.3 over them, 107.8% of the levy a year, 0.7252 per $100
    serviced at Fort Worth's share of the levy instead, 629.7 a year, the ring's 14172.7 would take 58.77 budget years at 4% and 22.51 at no interest, against 5.05 with the whole surplus; the engine holds no such schedule, so this is arithmetic beside the ledger, not a run of it

The debt service each closed year is the whole surplus, 3097.4, however the rate moves the split
between interest and principal, so its share of the levy and its rate per $100 are the same at
every rate and every year until the last.

Re-read at 387c9d91, beside the street revenue probe. Its "ring built" line reads the budget
straight after Game::build with no works time and before any frame runs, which is the works'
state: each street the works meet keeps one through lane fewer each way and the ring is not yet
laid, so the city has 16.70 lane-miles against 20.68 as founded and 29.53 with the ring open, and
its spends of 531.5 is the works' figure where the ring open spends 541.4 and takes 3629.6. What
the ring charged, 14172.7, is the same in either state, and the lines are held fixed through the
years it books, so the share of the levy and the years to pay would move by well under a percent
if it read the ring open; it is left as it is, and the street revenue probe reads both states.

Re-read at 9c308378, where the probe calls Game::run_works after the build, so "ring built" is read
with the ring open. Its output:

    Fort Worth's fiscal 2025 rate, dollars per $100 of assessed value: 0.6725, split 0.5250 general operating and 0.1475 debt service, read around civic-infrastructure's pack at Verified from revenue-rate/fort-worth-property-tax-ad-valorem-2025.yml; debt service is 21.9% of the rate
      the City Charter caps the whole rate at 1.90, debt service included, from revenue-instrument/fort-worth-property-tax.yml
    the game levies the whole 0.6725 and repays what it owes with its whole surplus; thousands of 2025 dollars carried by CPI-U
    ring built: owed 14172.7; a year carried the city takes 3629.6, 2871.9 of it the property tax levy, and spends 541.4, so 3088.2 a year can go to the debt
    at 4% a year:
      budget year 1: interest 504.9, paid down 2583.3, debt service 3088.2, 107.5% of the levy, 0.7232 per $100 beside Fort Worth's 0.1475; spending and service 0.8499 per $100 beside the cap's 1.90; owed 11589.5
      budget year 2: interest 401.6, paid down 2686.6, debt service 3088.2, 107.5% of the levy, 0.7232 per $100 beside Fort Worth's 0.1475; spending and service 0.8499 per $100 beside the cap's 1.90; owed 8902.9
      budget year 3: interest 294.1, paid down 2794.1, debt service 3088.2, 107.5% of the levy, 0.7232 per $100 beside Fort Worth's 0.1475; spending and service 0.8499 per $100 beside the cap's 1.90; owed 6108.8
      budget year 4: interest 182.4, paid down 2905.8, debt service 3088.2, 107.5% of the levy, 0.7232 per $100 beside Fort Worth's 0.1475; spending and service 0.8499 per $100 beside the cap's 1.90; owed 3203.0
      budget year 5: interest 66.1, paid down 3022.1, debt service 3088.2, 107.5% of the levy, 0.7232 per $100 beside Fort Worth's 0.1475; spending and service 0.8499 per $100 beside the cap's 1.90; owed 181.0
      nothing owed after 5.06 budget years: interest 1449.4 and principal 14172.7, debt service 15622.1 over them, 107.5% of the levy a year, 0.7230 per $100
    at 0% a year:
      budget year 1: interest 0.0, paid down 3088.2, debt service 3088.2, 107.5% of the levy, 0.7232 per $100 beside Fort Worth's 0.1475; spending and service 0.8499 per $100 beside the cap's 1.90; owed 11084.6
      budget year 2: interest 0.0, paid down 3088.2, debt service 3088.2, 107.5% of the levy, 0.7232 per $100 beside Fort Worth's 0.1475; spending and service 0.8499 per $100 beside the cap's 1.90; owed 7996.4
      budget year 3: interest 0.0, paid down 3088.2, debt service 3088.2, 107.5% of the levy, 0.7232 per $100 beside Fort Worth's 0.1475; spending and service 0.8499 per $100 beside the cap's 1.90; owed 4908.2
      budget year 4: interest 0.0, paid down 3088.2, debt service 3088.2, 107.5% of the levy, 0.7232 per $100 beside Fort Worth's 0.1475; spending and service 0.8499 per $100 beside the cap's 1.90; owed 1820.0
      nothing owed after 4.59 budget years: interest 0.0 and principal 14172.7, debt service 14172.7 over them, 107.5% of the levy a year, 0.7231 per $100
    at 8% a year:
      budget year 1: interest 1010.6, paid down 2077.6, debt service 3088.2, 107.5% of the levy, 0.7232 per $100 beside Fort Worth's 0.1475; spending and service 0.8499 per $100 beside the cap's 1.90; owed 12095.2
      budget year 2: interest 844.4, paid down 2243.8, debt service 3088.2, 107.5% of the levy, 0.7232 per $100 beside Fort Worth's 0.1475; spending and service 0.8499 per $100 beside the cap's 1.90; owed 9851.4
      budget year 3: interest 664.9, paid down 2423.3, debt service 3088.2, 107.5% of the levy, 0.7232 per $100 beside Fort Worth's 0.1475; spending and service 0.8499 per $100 beside the cap's 1.90; owed 7428.2
      budget year 4: interest 471.1, paid down 2617.1, debt service 3088.2, 107.5% of the levy, 0.7232 per $100 beside Fort Worth's 0.1475; spending and service 0.8499 per $100 beside the cap's 1.90; owed 4811.1
      budget year 5: interest 261.7, paid down 2826.5, debt service 3088.2, 107.5% of the levy, 0.7232 per $100 beside Fort Worth's 0.1475; spending and service 0.8499 per $100 beside the cap's 1.90; owed 1984.6
      nothing owed after 5.66 budget years: interest 3302.8 and principal 14172.7, debt service 17475.5 over them, 107.5% of the levy a year, 0.7230 per $100
    serviced at Fort Worth's share of the levy instead, 629.9 a year, the ring's 14172.7 would take 58.71 budget years at 4% and 22.50 at no interest, against 5.06 with the whole surplus; the engine holds no such schedule, so this is arithmetic beside the ledger, not a run of it

Against the works' state (3628.9 taken, 531.5 spent, 3097.4 to the debt, 5.05 budget years,
107.9% of the levy, 0.7255 per $100, 58.77 at Fort Worth's share), the open ring moves every
figure by under half a percent, as the re-read at 387c9d91 said it would; the debt service each
closed year is again the whole surplus, now 3088.2, however the rate splits it.

Re-read at 23b9022e. With the ring built and open the city takes 2793.6 carried, 2035.9 of it
the levy, and spends 541.4, so 2252.2 a year goes to the debt: 110.6% of the levy, 0.7440 per
$100, spending and service 0.9228 under the cap's 1.90. At 4% the first year's split is 521.7
and 1730.5 and nothing is owed after 7.23 budget years. Serviced at Fort Worth's share, 446.5 a
year, the ring is never paid down at 4%, its interest alone, 566.9 in the first year, being
more, and at no interest takes 31.74 budget years.

Re-read at 5c9e0149 and c435ac1d, civic-infrastructure at 6024615. The ad-valorem line's GO
coupons, 2% to 5% and the 2025 series at 5% at verified, and a 20-year term at inference, are
printed beside the ledger's 4%, and the ledger is run at each: the ring is paid down in 7.22
budget years at 4%, 6.29 at 0%, 8.59 at 8%, 6.72 at 2% and 7.51 at 5%, its debt service about
110.7% of the levy each year. The level payment clearing the ring's 14,172.7 in the bonds' 20
years is 866.8 at 2% (42.6% of the levy) and 1,137.3 at 5% (55.9%) beside Fort Worth's 21.9%. From
c435ac1d it reads go_outstanding and debt_limit the day the line carries them in a stock unit,
and prints that the pack carries neither.
