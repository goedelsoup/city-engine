//! What the heavy vehicle's truck factor does to the starter city, read against every factor
//! civic-infrastructure's pack exports: its outstanding item 5. The pack's design-ESAL model
//! carries nine sets of truck factors, by FHWA class or vehicle type or, in one of SUDAS's two, for a whole
//! urban truck mix, and prefers none; the game takes NHI-05-037's class 9 for its one heavy
//! vehicle and that set's light vehicle for a car (`pavement-esal-heavy-factor`). The probe
//! designs every link's pavement for its founding weekday ESALs under each pairing of a car's
//! and a heavy vehicle's factor the pack allows, and prints the city's weekday ESALs, the heavy
//! vehicles' share of them, the structural numbers over the links that carry any, the median
//! HERS floor Eq. 4.1 would raise them to, and, with the industrial parks' heavy share times 1.5,
//! a trial the level does not set, the mean serviceability after the design period and the
//! links worn out before it. It then weighs the class factors by QRFM's commercial trip
//! generation, the mix the game's heavy vehicle is made of, and sets the SUDAS composites'
//! assumptions beside the game's design. Nothing is fitted; the default is kept unless a decision
//! takes another. A probe; output is evidence about the engine, never about cities.
//!
//!     cargo run --release -p game --example truck-factor-probe

use game::{FleetDefaults, Game, HeavyEnds, MacroDefaults, MicroDefaults, PavementDefaults, ThicknessDefaults};
use pack::ParameterSet;

fn spread(mut v: Vec<f64>) -> (f64, f64, f64) {
    v.sort_by(f64::total_cmp);
    (v[0], v[(v.len() - 1) / 2], v[v.len() - 1])
}

fn main() -> Result<(), String> {
    let root = pack::repo_root()?;
    let p = PavementDefaults::load(&root)?;
    let t = ThicknessDefaults::load(&root)?;
    let macro_ = MacroDefaults::load(&root)?;
    let fleet = FleetDefaults::load(&root, &MicroDefaults::load(&root)?)?;
    let mut game = Game::load(&root)?;
    let ci = pack::load(&root.join("packs/civic-infrastructure.json")).map_err(|e| e.to_string())?;
    let lua = pack::load(&root.join("packs/land-use-activity.json")).map_err(|e| e.to_string())?;
    let model = ci.models.iter().find(|m| m.node == binding::DESIGN_ESAL_NODE).ok_or("pack has no design-ESAL model")?;
    let set = |id: &str| -> Result<&ParameterSet, String> {
        model.parameter_sets.iter().find(|s| s.id == id).ok_or_else(|| format!("no design-ESAL set {id}"))
    };
    let factor = |set_id: &str, name: &str| -> Result<f64, String> { binding::si(set(set_id)?, name) };
    let design = p.design.1;
    let years = design.years;

    // The city's vehicles a day, founded and with the heavy share times 1.5; the factors turn
    // these into ESALs, so each pairing is read without running the demand again.
    game.set_demand(game.city().demand.clone(), &macro_, Some(&fleet))?;
    let founded = game.vehicles_a_day();
    let k = 1.5;
    let ends = HeavyEnds { share_130: fleet.ends.share_130 * k, per_dwelling: fleet.ends.per_dwelling * k };
    game.set_demand(game.city().demand.clone(), &macro_, Some(&FleetDefaults { ends, ..fleet }))?;
    let heavier = game.vehicles_a_day();
    let carrying: Vec<usize> = (0..founded.len()).filter(|&i| founded[i].0 + founded[i].1 > 0.0).collect();
    println!(
        "{} of {} links carry vehicles in a weekday: {:.1} car and {:.1} heavy passes; pavements designed for {years} years at growth {} on {} psi, terminal {}",
        carrying.len(),
        founded.len(),
        founded.iter().map(|v| v.0).sum::<f64>(),
        founded.iter().map(|v| v.1).sum::<f64>(),
        design.growth,
        design.mr_psi,
        design.terminal
    );
    println!(
        "the game's default: pavement-esal-heavy-factor / nhi-05-037-main-highway-2006/tf_class_9, a car that set's tf_light_vehicles"
    );
    println!();

    // 1. Every pairing the pack allows: a car's factor from a set that gives one, a heavy
    //    vehicle's from any.
    let nhi = "nhi-05-037-main-highway-2006";
    let fwa = "fwa-ang-toh-and-goh-1993";
    let light = factor(nhi, "tf_light_vehicles")?;
    let car_fwa = factor(fwa, "tf_passenger_car")?;
    let rows: Vec<(&str, f64, &str, &str)> = vec![
        ("NHI class 9 (default)", light, nhi, "tf_class_9"),
        ("NHI class 5, two-axle six-tire single unit", light, nhi, "tf_class_5"),
        ("NHI class 6, three-axle single unit", light, nhi, "tf_class_6"),
        ("NHI class 7, four-or-more-axle single unit", light, nhi, "tf_class_7"),
        ("NHI class 8, four-or-fewer-axle single trailer", light, nhi, "tf_class_8"),
        ("NHI class 10, six-or-more-axle single trailer", light, nhi, "tf_class_10"),
        ("Pavement Interactive class 5", light, "pavement-interactive-table-2-fhwa-classes-2001", "tf_class_5"),
        ("Pavement Interactive class 6", light, "pavement-interactive-table-2-fhwa-classes-2001", "tf_class_6"),
        ("Pavement Interactive class 9", light, "pavement-interactive-table-2-fhwa-classes-2001", "tf_class_9"),
        ("Florida WIM class 9, SN 3", light, "florida-dot-1993-wim-flexible-sn-3", "tf_class_9"),
        ("Florida WIM class 9, SN 5", light, "florida-dot-1993-wim-flexible-sn-5", "tf_class_9"),
        ("TS&W 1998 loaded three-axle single unit", light, "ts-w-working-paper-3-pdf-1998-loaded-flexible", "tf_3_axle_single_unit"),
        ("TS&W 1998 loaded 3-S2", light, "ts-w-working-paper-3-pdf-1998-loaded-flexible", "tf_3_s2"),
        ("Fwa 1993 tractor-semitrailer, Fwa car", car_fwa, fwa, "tf_tractor_semitrailer"),
        ("Fwa 1993 bus, Fwa car", car_fwa, fwa, "tf_bus"),
        ("King County 1987 bus, 50% full", light, "king-county-metro-1987-50-full", "tf_bus"),
        ("SUDAS Type A mix, NHI car", light, "sudas-2019-iowa-urban-truck-mixes-flexible", "tf_type_a"),
        ("SUDAS Type B mix, NHI car", light, "sudas-2019-iowa-urban-truck-mixes-flexible", "tf_type_b"),
        ("SUDAS Type C mix, NHI car", light, "sudas-2019-iowa-urban-truck-mixes-flexible", "tf_type_c"),
        ("SUDAS Type A mix, Fwa car", car_fwa, "sudas-2019-iowa-urban-truck-mixes-flexible", "tf_type_a"),
        ("SUDAS class 5", light, "sudas-2019-iowa-urban-truck-classes-flexible", "tf_class_5"),
        ("SUDAS class 6", light, "sudas-2019-iowa-urban-truck-classes-flexible", "tf_class_6"),
        ("SUDAS class 8", light, "sudas-2019-iowa-urban-truck-classes-flexible", "tf_class_8"),
        ("SUDAS class 9", light, "sudas-2019-iowa-urban-truck-classes-flexible", "tf_class_9"),
    ];
    println!("pairing                                          car     heavy  weekday ESALs  heavy %  SN least / median / most  HERS floor  psi at {years} yr, heavy x{k}  worn");
    let read = |label: &str, car: f64, heavy: f64| {
        let q = PavementDefaults { esal_car: car, esal_heavy: heavy, ..p.clone() };
        let a_day: Vec<f64> = founded.iter().map(|&(c, h)| c * q.esal_car + h * q.esal_heavy).collect();
        let total: f64 = a_day.iter().sum();
        let heavy_share = founded.iter().map(|&(_, h)| h * q.esal_heavy).sum::<f64>() / total;
        let pavements: Vec<_> = a_day.iter().map(|&a| design.pavement(a)).collect();
        let (least, median, most) = spread(carrying.iter().map(|&i| pavements[i].structure.sn).collect());
        let (_, floor, _) = spread(carrying.iter().map(|&i| t.rule.sn_floor(design.esals(a_day[i]))).collect());
        let later: Vec<f64> = heavier.iter().map(|&(c, h)| c * q.esal_car + h * q.esal_heavy).collect();
        let psi = carrying.iter().map(|&i| pavements[i].serviceability(later[i] * 365.0 * years)).sum::<f64>() / carrying.len() as f64;
        let worn = carrying.iter().filter(|&&i| pavements[i].life_esals() < later[i] * 365.0 * years * (1.0 - 1e-9)).count();
        println!(
            "{label:<46}  {car:>6.4}  {heavy:>6.3}  {total:>13.1}  {:>6.1}%  {least:>6.3} / {median:>6.3} / {most:>6.3}  {floor:>10.3}  {psi:>24.4}  {worn:>3} of {}",
            heavy_share * 100.0,
            carrying.len()
        );
    };
    for (label, car, set_id, name) in &rows {
        read(label, *car, factor(set_id, name)?);
    }
    println!();

    // 2. The game's heavy vehicle is QRFM's single-unit and combination trucks at a dwelling,
    //    doubled, and ITE's land-use-130 share at an industrial park, which names no class. The
    //    dwelling's mix weighs the class factors; the park's cannot be weighed.
    let qrfm = lua
        .models
        .iter()
        .flat_map(|m| m.parameter_sets.iter())
        .find(|s| s.id == "fhwa-1996" && s.get("household_single_unit_daily").is_some())
        .ok_or("land-use-activity's pack has no QRFM fhwa-1996 set")?;
    let (su, comb, four) = (
        binding::si(qrfm, "household_single_unit_daily")?,
        binding::si(qrfm, "household_combination_daily")?,
        binding::si(qrfm, "household_four_tire_daily")?,
    );
    println!(
        "QRFM fhwa-1996 at a dwelling: {su} single-unit, {comb} combination trips a day, {four} four-tire left out; single-unit {:.1}% of the game's heavy ends at a dwelling",
        su / (su + comb) * 100.0
    );
    let weighed: Vec<(&str, &str, &str, &str, &str)> = vec![
        ("NHI class 5 single unit, class 9 combination", nhi, "tf_class_5", nhi, "tf_class_9"),
        ("NHI class 6 single unit, class 9 combination", nhi, "tf_class_6", nhi, "tf_class_9"),
        (
            "Pavement Interactive class 5 and 9",
            "pavement-interactive-table-2-fhwa-classes-2001",
            "tf_class_5",
            "pavement-interactive-table-2-fhwa-classes-2001",
            "tf_class_9",
        ),
        (
            "Pavement Interactive class 6 and 9",
            "pavement-interactive-table-2-fhwa-classes-2001",
            "tf_class_6",
            "pavement-interactive-table-2-fhwa-classes-2001",
            "tf_class_9",
        ),
        (
            "TS&W 1998 loaded three-axle single unit and 3-S2",
            "ts-w-working-paper-3-pdf-1998-loaded-flexible",
            "tf_3_axle_single_unit",
            "ts-w-working-paper-3-pdf-1998-loaded-flexible",
            "tf_3_s2",
        ),
        (
            "SUDAS class 5 and 9",
            "sudas-2019-iowa-urban-truck-classes-flexible",
            "tf_class_5",
            "sudas-2019-iowa-urban-truck-classes-flexible",
            "tf_class_9",
        ),
        (
            "SUDAS class 6 and 9",
            "sudas-2019-iowa-urban-truck-classes-flexible",
            "tf_class_6",
            "sudas-2019-iowa-urban-truck-classes-flexible",
            "tf_class_9",
        ),
    ];
    for (label, s1, n1, s2, n2) in &weighed {
        let tf = (su * factor(s1, n1)? + comb * factor(s2, n2)?) / (su + comb);
        read(&format!("QRFM-weighed {label}"), light, tf);
    }
    println!();

    // 3. SUDAS's composites are computed at one structure and terminal serviceability; the game
    //    designs each street at its own, and the factors move with both.
    let sudas = set("sudas-2019-iowa-urban-truck-mixes-flexible")?;
    let a_day: Vec<f64> = founded.iter().map(|&(c, h)| c * p.esal_car + h * p.esal_heavy).collect();
    let (least, median, most) = spread(carrying.iter().map(|&i| design.pavement(a_day[i]).structure.sn).collect());
    println!(
        "SUDAS's composites ({}) are computed at SN 3.25 and terminal serviceability 2.25; the game's streets are designed at SN {least:.3} / {median:.3} / {most:.3} to terminal {}; the pack's set carries no light vehicle's factor, its parameters: {}",
        sudas.id,
        design.terminal,
        sudas.parameters.iter().map(|q| format!("{} {}", q.name, q.value.map_or("-".to_string(), |v| v.to_string()))).collect::<Vec<_>>().join(", ")
    );

    // 4. From civic-infrastructure's 6024615 the same table's class factors and each mix's class
    //    shares are carried too; the shares weigh the class factors back into the composites.
    let classes = set("sudas-2019-iowa-urban-truck-classes-flexible")?;
    let share = |name: &str| -> Result<f64, String> {
        let q = classes.get(name).ok_or_else(|| format!("{} carries no {name}", classes.id))?;
        (q.unit == pack::Unit::Percent).then_some(()).ok_or_else(|| format!("{name} is not in %"))?;
        q.value.map(|v| v / 100.0).ok_or_else(|| format!("{name} has no value"))
    };
    for (mix, composite) in [("a", "tf_type_a"), ("b", "tf_type_b"), ("c", "tf_type_c")] {
        let (mut weighed, mut shares) = (0.0, 0.0);
        for class in [4, 5, 6, 8, 9] {
            let s = share(&format!("share_class_{class}_type_{mix}"))?;
            let specific = format!("tf_class_{class}_type_{mix}");
            let tf = if classes.get(&specific).is_some() {
                factor(classes.id.as_str(), &specific)?
            } else {
                factor(classes.id.as_str(), &format!("tf_class_{class}"))?
            };
            weighed += s * tf;
            shares += s;
        }
        println!(
            "SUDAS Type {}: class shares sum to {:.0}%, weighing the class factors to {weighed:.3} beside the composite {:.3}",
            mix.to_uppercase(),
            shares * 100.0,
            factor("sudas-2019-iowa-urban-truck-mixes-flexible", composite)?
        );
    }
    Ok(())
}
