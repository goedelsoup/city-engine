//! Each street of the starter city designed for its own traffic, as the AASHTO 1993 flexible
//! equation designs a pavement: the ESALs each link carries in a weekday, from each hour's trips
//! assigned to equilibrium and its heavy trips on their cheapest routes as the game routes them,
//! at the game's ESALs per car and per heavy vehicle, times 365 and `years` (default 20), and the
//! structural number that carries them on the game's subgrade, reliability and fall in
//! serviceability. A link's ESALs all count against its one pavement, so no directional or lane
//! factor applies, and traffic does not grow. It prints the design ESALs and structural numbers
//! over the links that carry any, against the one pavement every street has now, and the years
//! that pavement would last on each at its day's ESALs.
//! A probe; output is evidence about the engine, never about cities.
//!
//!     cargo run --release -p game --example street-design-probe -- [years]

use game::{
    city_trips, heavy_shares, heavy_trips, meso_city, route, FleetDefaults, MacroDefaults, MesoDefaults, MicroDefaults, PavementDefaults,
    StarterCity,
};
use sim_core::assign;

fn spread(name: &str, mut v: Vec<f64>) {
    v.sort_by(f64::total_cmp);
    let at = |q: f64| v[((v.len() - 1) as f64 * q).round() as usize];
    println!("{name}: least {:.4}, quartiles {:.4} / {:.4} / {:.4}, most {:.4}", v[0], at(0.25), at(0.5), at(0.75), v[v.len() - 1]);
}

fn main() {
    let years: f64 = std::env::args().nth(1).map_or(20.0, |a| a.parse().expect("years"));
    let root = pack::repo_root().expect("repo root");
    let city = StarterCity::parse(&std::fs::read_to_string(root.join("starter-city.toml")).expect("starter city")).expect("starter city");
    let macro_ = MacroDefaults::load(&root).expect("macro defaults");
    let fleet = FleetDefaults::load(&root, &MicroDefaults::load(&root).expect("micro defaults")).expect("fleet defaults");
    let p = PavementDefaults::load(&root).expect("pavement defaults");
    let net = meso_city(&city, &MesoDefaults::load(&root).expect("meso defaults"), &macro_, 0);
    let links = net.graph().link_count();
    let bpr = macro_.bpr.1;

    let mut day = vec![0.0; links];
    let mut heavy_day = vec![0.0; links];
    for h in 0..24 {
        let trips = city_trips(&city, &macro_, h);
        let (a, _) = route(&net, &trips, bpr);
        let shares = heavy_shares(&net, &a, &heavy_trips(&city, &macro_, fleet.share_130, h, &trips), bpr);
        let mut flow = vec![0.0; links];
        for (arc, &f) in assign::arcs_at(&net, &a.flows).iter().zip(&a.flows) {
            flow[arc.link.0] += f;
        }
        for l in 0..links {
            let (all, heavy) = (3600.0 * flow[l], 3600.0 * flow[l] * shares[l]);
            day[l] += heavy * p.esal_heavy + (all - heavy) * p.esal_car;
            heavy_day[l] += heavy;
        }
    }

    let pave = &p.pavement.1;
    let (s, life) = (pave.structure, pave.life_esals());
    let used: Vec<usize> = (0..links).filter(|&l| day[l] > 0.0).collect();
    println!(
        "{} of {links} links carry ESALs in a day; {} carry heavy vehicles",
        used.len(),
        used.iter().filter(|&&l| heavy_day[l] > 0.0).count()
    );
    spread("ESALs a day", used.iter().map(|&l| day[l]).collect());
    spread(&format!("design ESALs over {years} years, millions"), used.iter().map(|&l| day[l] * 365.0 * years / 1e6).collect());
    let sns: Vec<f64> = used
        .iter()
        .map(|&l| pave.equation.structural_number(s.mr_psi, s.reliability, pave.initial - pave.terminal, day[l] * 365.0 * years))
        .collect();
    spread("structural number", sns.clone());
    println!(
        "the one pavement now: SN {:.2}, life {:.2} million ESALs; {} links would need more",
        s.sn,
        life / 1e6,
        sns.iter().filter(|&&x| x > s.sn).count()
    );
    spread("years SN now would last at the day's ESALs", used.iter().map(|&l| life / (day[l] * 365.0)).collect());
}
